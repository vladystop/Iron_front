mod geo_shapes;
mod decisions;
mod focus_lore;
mod focuses;
mod research;
mod sim;
mod world_1910;

use crate::geo_shapes::*;
use crate::decisions::*;
use crate::focuses::*;
use crate::research::*;
use crate::sim::*;
use macroquad::prelude::*;
use std::collections::HashMap;


#[derive(Clone, Copy, PartialEq, Eq)]
enum DesignerBrush {
    Bat(BattalionKind),
    Sup(SupportKind),
    Erase,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppScreen {
    MainMenu,
    CountrySelect,
    InGame,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuModal {
    None,
    Credits,
    Settings,
    LoadSave { can_save: bool },
    PauseMenu,
}

#[derive(Clone, Copy)]
struct ProvDivStack {
    owner: usize,
    count: u32,
    org_sum: f32,
    hp_sum: f32,
    vk: BattalionKind,
    army_color: Option<[u8; 3]>,
}

fn template_visual_kind(tpl: &DivisionTemplate) -> BattalionKind {
    let mut inf = 0u32;
    let mut cav = 0u32;
    let mut art = 0u32;
    let mut arm = 0u32;
    for slot in &tpl.grid {
        match slot {
            Some(BattalionKind::Infantry) => inf += 1,
            Some(BattalionKind::Cavalry) => cav += 1,
            Some(BattalionKind::Artillery) => art += 1,
            Some(BattalionKind::ArmoredCar) => arm += 1,
            None => {}
        }
    }
    if arm >= 2 && arm >= cav {
        BattalionKind::ArmoredCar
    } else if cav > inf && cav >= art {
        BattalionKind::Cavalry
    } else if art >= inf && art > 0 {
        BattalionKind::Artillery
    } else {
        BattalionKind::Infantry
    }
}

// ===== БЫСТРЫЙ БАТЧЕР 3D-ЗДАНИЙ (1-2 draw_mesh вместо сотен draw_cube/draw_cylinder!) =====
// Лимиты ниже буфера macroquad QuadGl (10 000 вершин / 5 000 индексов) — чёрных полос не бывает.
const BATCH_MAX_VERTS: usize = 8600;
const BATCH_MAX_INDICES: usize = 4300;

struct MeshBatch3D {
    mesh: Mesh,
}

impl MeshBatch3D {
    fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(4096),
                indices: Vec::with_capacity(4500),
                texture: None,
            },
        }
    }

    #[inline]
    fn ensure(&mut self, add_v: usize, add_i: usize) {
        if self.mesh.vertices.len() + add_v > BATCH_MAX_VERTS
            || self.mesh.indices.len() + add_i > BATCH_MAX_INDICES
        {
            self.flush();
        }
    }

    #[inline]
    fn flush(&mut self) {
        if !self.mesh.indices.is_empty() {
            draw_mesh(&self.mesh);
            self.mesh.vertices.clear();
            self.mesh.indices.clear();
        }
    }

    #[inline]
    fn push_quad(&mut self, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, col: Color) {
        let base = self.mesh.vertices.len() as u16;
        self.mesh.vertices.push(Vertex::new(p0.x, p0.y, p0.z, 0.0, 0.0, col));
        self.mesh.vertices.push(Vertex::new(p1.x, p1.y, p1.z, 0.0, 0.0, col));
        self.mesh.vertices.push(Vertex::new(p2.x, p2.y, p2.z, 0.0, 0.0, col));
        self.mesh.vertices.push(Vertex::new(p3.x, p3.y, p3.z, 0.0, 0.0, col));
        self.mesh.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Коробка с направленным затенением граней (верх светлее, задняя и боковые темнее — лучше объём без шейдера).
    fn push_box(&mut self, cx: f32, cy: f32, cz: f32, sx: f32, sy: f32, sz: f32, rgb: [u8; 3], alpha: u8) {
        self.ensure(24, 36);
        let hx = sx * 0.5;
        let hy = sy * 0.5;
        let hz = sz * 0.5;
        let x0 = cx - hx;
        let x1 = cx + hx;
        let y0 = cy - hy;
        let y1 = cy + hy;
        let z0 = cz - hz;
        let z1 = cz + hz;

        let c_top = shade_rgb(rgb, alpha, 1.08);
        let c_front = shade_rgb(rgb, alpha, 0.96);
        let c_right = shade_rgb(rgb, alpha, 0.85);
        let c_left = shade_rgb(rgb, alpha, 0.78);
        let c_back = shade_rgb(rgb, alpha, 0.68);
        let c_bot = shade_rgb(rgb, alpha, 0.58);

        // +Y (верх)
        self.push_quad(vec3(x0, y1, z1), vec3(x1, y1, z1), vec3(x1, y1, z0), vec3(x0, y1, z0), c_top);
        // +Z (перед, к камере)
        self.push_quad(vec3(x0, y0, z1), vec3(x1, y0, z1), vec3(x1, y1, z1), vec3(x0, y1, z1), c_front);
        // -Z (зад)
        self.push_quad(vec3(x1, y0, z0), vec3(x0, y0, z0), vec3(x0, y1, z0), vec3(x1, y1, z0), c_back);
        // +X (право)
        self.push_quad(vec3(x1, y0, z1), vec3(x1, y0, z0), vec3(x1, y1, z0), vec3(x1, y1, z1), c_right);
        // -X (лево)
        self.push_quad(vec3(x0, y0, z0), vec3(x0, y0, z1), vec3(x0, y1, z1), vec3(x0, y1, z0), c_left);
        // -Y (низ — для дыма/высоких форм)
        self.push_quad(vec3(x0, y0, z0), vec3(x1, y0, z0), vec3(x1, y0, z1), vec3(x0, y0, z1), c_bot);
    }

    /// Лёгкая усечённая пирамида / призма на 4..8 граней (в 4-6 раз легче 20-гранного draw_cylinder).
    fn push_prism(&mut self, cx: f32, y0: f32, cz: f32, r_top: f32, r_bot: f32, h: f32, sides: usize, rgb: [u8; 3]) {
        let s = sides.clamp(4, 10);
        let has_cap = r_top > 0.025;
        let need_v = s * 4 + if has_cap { s + 1 } else { 0 };
        let need_i = s * 6 + if has_cap { s * 3 } else { 0 };
        self.ensure(need_v, need_i);

        let y1 = y0 + h;
        let step = std::f32::consts::TAU / s as f32;
        let ang_off = if s == 4 { std::f32::consts::FRAC_PI_4 } else { 0.0 };

        for i in 0..s {
            let a0 = ang_off + i as f32 * step;
            let a1 = ang_off + (i + 1) as f32 * step;
            let (s0, c0) = a0.sin_cos();
            let (s1, c1) = a1.sin_cos();
            let p0 = vec3(cx + c0 * r_bot, y0, cz + s0 * r_bot);
            let p1 = vec3(cx + c1 * r_bot, y0, cz + s1 * r_bot);
            let p2 = vec3(cx + c1 * r_top, y1, cz + s1 * r_top);
            let p3 = vec3(cx + c0 * r_top, y1, cz + s0 * r_top);
            let amid = a0 + step * 0.5;
            let light = 0.84 + 0.22 * (amid.sin() * 0.78 - amid.cos() * 0.42);
            self.push_quad(p0, p1, p2, p3, shade_rgb(rgb, 255, light));
        }

        if has_cap {
            let c_top = shade_rgb(rgb, 255, 1.09);
            let center_idx = self.mesh.vertices.len() as u16;
            self.mesh.vertices.push(Vertex::new(cx, y1, cz, 0.0, 0.0, c_top));
            for i in 0..s {
                let a = ang_off + i as f32 * step;
                let (sa, ca) = a.sin_cos();
                self.mesh.vertices.push(Vertex::new(cx + ca * r_top, y1, cz + sa * r_top, 0.0, 0.0, c_top));
            }
            for i in 0..s {
                let v1 = center_idx + 1 + i as u16;
                let v2 = center_idx + 1 + ((i + 1) % s) as u16;
                self.mesh.indices.extend_from_slice(&[center_idx, v2, v1]);
            }
        }
    }

    /// Прямоугольный 3D-стержень (опоры Эйфелевой башни, стрела крана, ствол, мачта) — чётче 1px линий и в том же батче.
    fn push_beam(&mut self, p0: Vec3, p1: Vec3, half_w: f32, rgb: [u8; 3]) {
        let dir = p1 - p0;
        let len_sq = dir.length_squared();
        if len_sq < 1e-6 {
            return;
        }
        let d = dir / len_sq.sqrt();
        let ref_up = if d.y.abs() > 0.92 { Vec3::X } else { Vec3::Y };
        let u = d.cross(ref_up).normalize() * half_w;
        let v = d.cross(u).normalize() * half_w;

        self.ensure(16, 24);
        let c1 = shade_rgb(rgb, 255, 1.04);
        let c2 = shade_rgb(rgb, 255, 0.88);
        let c3 = shade_rgb(rgb, 255, 0.72);
        let c4 = shade_rgb(rgb, 255, 0.92);

        self.push_quad(p0 - u - v, p0 + u - v, p1 + u - v, p1 - u - v, c1);
        self.push_quad(p0 + u - v, p0 + u + v, p1 + u + v, p1 + u - v, c2);
        self.push_quad(p0 + u + v, p0 - u + v, p1 - u + v, p1 + u + v, c3);
        self.push_quad(p0 - u + v, p0 - u - v, p1 - u - v, p1 - u + v, c4);
    }
}

#[inline]
fn shade_rgb(rgb: [u8; 3], alpha: u8, mult: f32) -> Color {
    Color::from_rgba(
        (rgb[0] as f32 * mult).clamp(0.0, 255.0) as u8,
        (rgb[1] as f32 * mult).clamp(0.0, 255.0) as u8,
        (rgb[2] as f32 * mult).clamp(0.0, 255.0) as u8,
        alpha,
    )
}

#[derive(Clone, Copy)]
struct ProvGeom {
    px: f32,
    py: f32,
    h_center: f32,
    h_lm: f32,
    h_fac: f32,
    h_air: f32,
    h_dock: f32,
    h_fort: f32,
    h_ship_dock: f32,
    h_ship_plain: f32,
    city_w10: f32,
    city_tier: u8,
}

fn province_city_tier(pid: usize, factories: u32) -> u8 {
    // 2 = Столицы великих и ключевых держав + главные города 1910 года (видны всегда на среднем зуме)
    const MAJOR_CAPITALS: &[usize] = &[
        // Россия и Финляндия
        218, 231, 222, 215, 243, 247, 248, 241, 246, 331, 332, 354, 455, 637,
        // Австро-Венгрия
        185, 193, 183, 184, 188, 189, 190, 191,
        // Италия
        179, 176, 175, 177, 180, 181, 182, 570,
        // Германия
        170, 166, 161, 162, 167, 169, 172, 174, 526,
        // Британия, Франция, Бенилюкс
        130, 134, 136, 563, 565, 148, 155, 153, 558, 156, 158,
        // Иберия, Скандинавия, Балканы
        138, 140, 578, 584, 196, 200, 202, 204, 206, 207, 209, 211, 213,
        // Ближний Восток, Африка
        307, 308, 313, 315, 316, 323, 328, 259, 262, 1081, 264, 286, 303,
        // Азия и Океания
        362, 363, 367, 370, 376, 383, 388, 389, 395, 399, 404, 406, 408, 412, 430, 431, 743, 771, 813,
        // Америка
        9, 10, 876, 16, 17, 38, 40, 51, 52, 53, 54, 63, 70, 75, 80, 91, 94, 100, 103, 105, 111, 127, 973,
    ];
    if MAJOR_CAPITALS.contains(&pid) {
        2
    } else if factories >= 5 {
        1
    } else {
        0
    }
}

fn build_label_order(provinces: &[Province], geom: &[ProvGeom]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..provinces.len()).collect();
    order.sort_by_key(|&pid| {
        let p = &provinces[pid];
        let fac = p.civ_factories + p.mil_factories;
        std::cmp::Reverse((geom[pid].city_tier, fac))
    });
    order
}

fn build_prov_geom(provinces: &[Province], atlas: &MapAtlas, font: Option<&Font>) -> Vec<ProvGeom> {
    let mut out = Vec::with_capacity(provinces.len());
    for (pid, p) in provinces.iter().enumerate() {
        let (px, py) = lonlat_to_pixel(p.lon, p.lat);
        let lbl = short_city_label(p.name);
        let city_w10 = measure_text(lbl, font, 20, 1.0).width * 0.5;
        let city_tier = province_city_tier(pid, p.civ_factories + p.mil_factories);
        out.push(ProvGeom {
            px,
            py,
            h_center: atlas.sample_height(px, py),
            h_lm: atlas.sample_height(px + 0.2, py - 2.9),
            h_fac: atlas.sample_height(px + 2.4, py - 1.4),
            h_air: atlas.sample_height(px - 2.6, py - 1.7),
            h_dock: atlas.sample_height(px + 2.8, py + 2.1),
            h_fort: atlas.sample_height(px - 2.6, py + 1.9),
            h_ship_dock: atlas.sample_height(px + 4.1, py + 2.8),
            h_ship_plain: atlas.sample_height(px + 2.6, py + 2.2),
            city_w10,
            city_tier,
        });
    }
    out
}

// Заземлённые 3D-здания и знаковые монументы 1910 года, рисуемые через общий MeshBatch3D.
fn emit_factory_building_3d(
    batch: &mut MeshBatch3D,
    smoke: &mut Vec<(f32, f32, f32, f32, u8)>,
    x: f32,
    base_y: f32,
    z: f32,
    sc: f32,
    is_mil: bool,
    big: bool,
    hi_detail: bool,
    anim_t: f32,
) {
    let w = (if big { 1.95 } else { 1.48 }) * sc;
    let h = 0.88 * sc;
    let d = (if big { 1.26 } else { 1.02 }) * sc;
    let plinth = 0.28 * sc;

    let wall = if is_mil { [98u8, 108, 92] } else { [148u8, 98, 76] };
    let roof = if is_mil { [62u8, 68, 72] } else { [84u8, 72, 68] };
    let stack_c = [82u8, 74, 70];
    let rim_c = [44u8, 42, 42];

    batch.push_box(x, base_y + (h - plinth) * 0.5, z, w, h + plinth, d, wall, 255);
    batch.push_box(x - w * 0.20, base_y + h + 0.14 * sc, z, w * 0.54, 0.28 * sc, d * 0.90, roof, 255);
    batch.push_box(x + w * 0.18, base_y + h + 0.08 * sc, z + d * 0.06, w * 0.42, 0.16 * sc, d * 0.78, roof, 255);

    let ch_x = x + w * 0.30;
    let ch_z = z - d * 0.20;
    let ch_h = (if big { 2.05 } else { 1.72 }) * sc;
    batch.push_prism(ch_x, base_y - 0.15 * sc, ch_z, 0.10 * sc, 0.19 * sc, ch_h + 0.15 * sc, 6, stack_c);
    batch.push_prism(ch_x, base_y + ch_h - 0.08 * sc, ch_z, 0.13 * sc, 0.13 * sc, 0.14 * sc, 6, rim_c);

    if big && hi_detail {
        let ch2_x = x - w * 0.06;
        let ch2_z = z - d * 0.28;
        batch.push_prism(ch2_x, base_y - 0.15 * sc, ch2_z, 0.09 * sc, 0.16 * sc, 1.80 * sc, 6, stack_c);
    }

    if hi_detail {
        let win_c = if is_mil { [244u8, 154, 58] } else { [226u8, 206, 138] };
        batch.push_box(x - w * 0.18, base_y + h * 0.56, z + d * 0.53, w * 0.28, 0.24 * sc, 0.08 * sc, win_c, 255);
    }

    let n_puffs = if hi_detail { 2 } else { 1 };
    for k in 0..n_puffs {
        let phase = (anim_t * 0.65 + x * 0.27 + k as f32 * 0.5).fract();
        let sy = base_y + ch_h + 0.18 * sc + phase * 1.15 * sc;
        let sx = ch_x + phase * 0.58 * sc;
        let alpha = ((1.0 - phase) * 140.0) as u8;
        let puff = (0.18 + phase * 0.26) * sc;
        smoke.push((sx, sy, ch_z, puff, alpha));
    }
}

fn emit_airbase_3d(batch: &mut MeshBatch3D, x: f32, base_y: f32, z: f32, sc: f32, hi_detail: bool) {
    let strip_c = [62u8, 68, 76];
    let mark_c = [224u8, 224, 214];
    let hangar_w = [138u8, 144, 148];
    let hangar_r = [74u8, 96, 114];

    batch.push_box(x, base_y + 0.02 * sc, z + 0.26 * sc, 2.25 * sc, 0.26 * sc, 0.62 * sc, strip_c, 255);
    if hi_detail {
        batch.push_box(x - 0.55 * sc, base_y + 0.18 * sc, z + 0.26 * sc, 0.42 * sc, 0.08 * sc, 0.10 * sc, mark_c, 255);
        batch.push_box(x + 0.55 * sc, base_y + 0.18 * sc, z + 0.26 * sc, 0.42 * sc, 0.08 * sc, 0.10 * sc, mark_c, 255);
    }

    let hx = x - 0.42 * sc;
    let hz = z - 0.46 * sc;
    batch.push_box(hx, base_y + 0.24 * sc, hz, 1.12 * sc, 0.72 * sc, 0.76 * sc, hangar_w, 255);
    batch.push_box(hx, base_y + 0.68 * sc, hz, 1.16 * sc, 0.22 * sc, 0.62 * sc, hangar_r, 255);

    let tx = x + 0.78 * sc;
    batch.push_beam(vec3(tx, base_y - 0.10 * sc, hz), vec3(tx, base_y + 1.25 * sc, hz), 0.045 * sc, [196, 200, 204]);
    if hi_detail {
        batch.push_box(tx + 0.18 * sc, base_y + 1.16 * sc, hz, 0.32 * sc, 0.14 * sc, 0.12 * sc, [232, 108, 62], 255);
    }
}

fn emit_dockyard_3d(batch: &mut MeshBatch3D, x: f32, base_y: f32, z: f32, sc: f32, hi_detail: bool) {
    let pier_c = [128u8, 128, 126];
    let shed_c = [156u8, 146, 128];
    let roof_c = [68u8, 92, 108];
    let crane_c = [194u8, 152, 68];

    batch.push_box(x, base_y + 0.04 * sc, z, 1.85 * sc, 0.48 * sc, 0.88 * sc, pier_c, 255);
    batch.push_box(x - 0.46 * sc, base_y + 0.48 * sc, z - 0.04 * sc, 0.84 * sc, 0.56 * sc, 0.62 * sc, shed_c, 255);
    batch.push_box(x - 0.46 * sc, base_y + 0.82 * sc, z - 0.04 * sc, 0.92 * sc, 0.16 * sc, 0.70 * sc, roof_c, 255);

    let kx = x + 0.54 * sc;
    batch.push_box(kx, base_y + 0.72 * sc, z, 0.22 * sc, 0.98 * sc, 0.22 * sc, crane_c, 255);
    if hi_detail {
        batch.push_beam(
            vec3(kx, base_y + 1.18 * sc, z),
            vec3(kx + 0.76 * sc, base_y + 1.38 * sc, z + 0.10 * sc),
            0.045 * sc,
            crane_c,
        );
        batch.push_beam(
            vec3(kx + 0.76 * sc, base_y + 1.38 * sc, z + 0.10 * sc),
            vec3(kx + 0.76 * sc, base_y + 0.65 * sc, z + 0.10 * sc),
            0.025 * sc,
            [220, 224, 228],
        );
    }
}

fn emit_fort_bunker_3d(batch: &mut MeshBatch3D, x: f32, base_y: f32, z: f32, sc: f32, hi_detail: bool) {
    batch.push_box(x, base_y + 0.14 * sc, z, 1.38 * sc, 0.78 * sc, 1.38 * sc, [122, 128, 134], 255);
    batch.push_box(x, base_y + 0.56 * sc, z, 1.08 * sc, 0.18 * sc, 1.08 * sc, [162, 168, 174], 255);
    batch.push_prism(x, base_y + 0.62 * sc, z, 0.28 * sc, 0.36 * sc, 0.26 * sc, 6, [72, 78, 84]);
    if hi_detail {
        batch.push_beam(
            vec3(x, base_y + 0.76 * sc, z),
            vec3(x + 0.68 * sc, base_y + 0.80 * sc, z - 0.12 * sc),
            0.055 * sc,
            [52, 56, 62],
        );
    }
}

fn emit_urban_block_3d(batch: &mut MeshBatch3D, x: f32, base_y: f32, z: f32, sc: f32) {
    batch.push_box(x - 0.44 * sc, base_y + 0.28 * sc, z, 0.76 * sc, 0.92 * sc, 0.68 * sc, [214, 200, 178], 255);
    batch.push_box(x - 0.44 * sc, base_y + 0.82 * sc, z, 0.84 * sc, 0.20 * sc, 0.74 * sc, [146, 62, 48], 255);
    batch.push_box(x + 0.42 * sc, base_y + 0.40 * sc, z + 0.18 * sc, 0.72 * sc, 1.18 * sc, 0.66 * sc, [196, 186, 170], 255);
    batch.push_box(x + 0.42 * sc, base_y + 1.06 * sc, z + 0.18 * sc, 0.80 * sc, 0.20 * sc, 0.72 * sc, [78, 88, 100], 255);
}

fn emit_landmark_3d(batch: &mut MeshBatch3D, pid: usize, x: f32, base_y: f32, z: f32, sc: f32) {
    match pid {
        148 => {
            // Париж — Эйфелева башня (1889)
            let iron = [98u8, 92, 84];
            let hi = [146u8, 134, 118];
            let b = 0.78 * sc;
            for (lx, lz) in [(-b, -b), (b, -b), (-b, b), (b, b)] {
                batch.push_beam(
                    vec3(x + lx, base_y - 0.22 * sc, z + lz),
                    vec3(x + lx * 0.14, base_y + 3.05 * sc, z + lz * 0.14),
                    0.065 * sc,
                    iron,
                );
                batch.push_beam(
                    vec3(x + lx * 0.86, base_y + 0.10 * sc, z + lz * 0.86),
                    vec3(x + lx * 0.48, base_y + 1.38 * sc, z + lz * 0.48),
                    0.05 * sc,
                    hi,
                );
            }
            batch.push_box(x, base_y + 1.32 * sc, z, 0.92 * sc, 0.16 * sc, 0.92 * sc, hi, 255);
            batch.push_box(x, base_y + 2.48 * sc, z, 0.54 * sc, 0.14 * sc, 0.54 * sc, iron, 255);
            batch.push_beam(vec3(x, base_y + 3.02 * sc, z), vec3(x, base_y + 4.30 * sc, z), 0.045 * sc, hi);
        }
        130 => {
            // Лондон — Биг-Бен
            let dial = [244u8, 224, 146];
            batch.push_box(x, base_y + 1.25 * sc, z, 0.76 * sc, 2.90 * sc, 0.76 * sc, [196, 174, 138], 255);
            batch.push_box(x, base_y + 2.28 * sc, z + 0.42 * sc, 0.46 * sc, 0.46 * sc, 0.10 * sc, dial, 255);
            batch.push_box(x, base_y + 2.28 * sc, z - 0.42 * sc, 0.46 * sc, 0.46 * sc, 0.10 * sc, dial, 255);
            batch.push_prism(x, base_y + 2.68 * sc, z, 0.02 * sc, 0.52 * sc, 1.05 * sc, 4, [52, 74, 70]);
        }
        231 => {
            // Москва — Спасская башня Кремля
            batch.push_box(x, base_y + 0.92 * sc, z, 0.92 * sc, 2.25 * sc, 0.92 * sc, [166, 56, 48], 255);
            batch.push_box(x, base_y + 2.12 * sc, z, 1.04 * sc, 0.22 * sc, 1.04 * sc, [232, 226, 214], 255);
            batch.push_box(x, base_y + 1.48 * sc, z + 0.50 * sc, 0.44 * sc, 0.44 * sc, 0.10 * sc, [26, 28, 32], 255);
            batch.push_prism(x, base_y + 2.22 * sc, z, 0.02 * sc, 0.56 * sc, 1.28 * sc, 4, [44, 112, 68]);
            batch.push_box(x, base_y + 3.56 * sc, z, 0.18 * sc, 0.22 * sc, 0.18 * sc, [238, 202, 86], 255);
        }
        170 => {
            // Берлин — Колонна Победы
            batch.push_box(x, base_y + 0.36 * sc, z, 1.10 * sc, 1.12 * sc, 1.10 * sc, [202, 186, 152], 255);
            batch.push_prism(x, base_y + 0.90 * sc, z, 0.24 * sc, 0.30 * sc, 2.10 * sc, 8, [148, 134, 108]);
            batch.push_box(x, base_y + 3.16 * sc, z, 0.32 * sc, 0.50 * sc, 0.32 * sc, [236, 198, 78], 255);
        }
        179 => {
            // Рим — Собор Святого Петра
            let stone = [222u8, 210, 186];
            batch.push_box(x, base_y + 0.32 * sc, z, 1.65 * sc, 1.00 * sc, 1.35 * sc, stone, 255);
            batch.push_prism(x, base_y + 0.80 * sc, z, 0.56 * sc, 0.62 * sc, 0.62 * sc, 8, stone);
            batch.push_prism(x, base_y + 1.40 * sc, z, 0.24 * sc, 0.60 * sc, 0.72 * sc, 8, [156, 162, 168]);
            batch.push_prism(x, base_y + 2.10 * sc, z, 0.02 * sc, 0.14 * sc, 0.48 * sc, 6, [236, 200, 88]);
        }
        207 => {
            // Константинополь — Святая София
            let dome = [132u8, 138, 146];
            let min_c = [236u8, 228, 214];
            batch.push_box(x, base_y + 0.38 * sc, z, 1.50 * sc, 1.10 * sc, 1.38 * sc, [216, 178, 134], 255);
            batch.push_prism(x, base_y + 0.90 * sc, z, 0.24 * sc, 0.66 * sc, 0.58 * sc, 8, dome);
            for (mx, mz) in [(-0.82 * sc, -0.74 * sc), (0.82 * sc, -0.74 * sc), (-0.82 * sc, 0.74 * sc), (0.82 * sc, 0.74 * sc)] {
                batch.push_prism(x + mx, base_y - 0.18 * sc, z + mz, 0.06 * sc, 0.10 * sc, 2.35 * sc, 6, min_c);
                batch.push_prism(x + mx, base_y + 2.15 * sc, z + mz, 0.01 * sc, 0.08 * sc, 0.36 * sc, 4, dome);
            }
        }
        53 => {
            // Нью-Йорк — Статуя Свободы
            let copper = [92u8, 168, 144];
            batch.push_box(x, base_y + 0.45 * sc, z, 0.92 * sc, 1.30 * sc, 0.92 * sc, [166, 158, 142], 255);
            batch.push_prism(x, base_y + 1.10 * sc, z, 0.18 * sc, 0.30 * sc, 1.55 * sc, 6, copper);
            batch.push_beam(vec3(x + 0.14 * sc, base_y + 2.25 * sc, z), vec3(x + 0.38 * sc, base_y + 3.05 * sc, z), 0.055 * sc, copper);
            batch.push_box(x + 0.40 * sc, base_y + 3.16 * sc, z, 0.18 * sc, 0.24 * sc, 0.18 * sc, [252, 204, 88], 255);
        }
        262 => {
            // Нижний Египет / Гиза — 4-гранные пирамиды
            batch.push_prism(x - 0.55 * sc, base_y - 0.20 * sc, z + 0.20 * sc, 0.02 * sc, 0.98 * sc, 1.65 * sc, 4, [218, 186, 128]);
            batch.push_prism(x + 0.68 * sc, base_y - 0.20 * sc, z - 0.26 * sc, 0.02 * sc, 0.72 * sc, 1.25 * sc, 4, [196, 164, 108]);
        }
        _ => {}
    }
}

fn emit_ship_3d(batch: &mut MeshBatch3D, x: f32, base_y: f32, z: f32, sc: f32, color: [u8; 3]) {
    batch.push_box(x, base_y + 0.22 * sc, z, 2.2 * sc, 0.42 * sc, 0.72 * sc, [74, 84, 96], 255);
    batch.push_box(x, base_y + 0.56 * sc, z, 0.95 * sc, 0.44 * sc, 0.48 * sc, [118, 128, 142], 255);
    batch.push_box(x + 0.05 * sc, base_y + 0.96 * sc, z, 0.32 * sc, 0.22 * sc, 0.08 * sc, color, 255);
}

fn draw_unit_3d(
    batch: &mut MeshBatch3D,
    smoke: &mut Vec<(f32, f32, f32, f32, u8)>,
    cx: f32,
    base_y: f32,
    cz: f32,
    yaw: f32,
    sc: f32,
    kind: BattalionKind,
    color: [u8; 3],
    moving: bool,
    fighting: bool,
    anim_t: f32,
    phase: f32,
) {
    let (sy, cy) = yaw.sin_cos();
    let pt = |lx: f32, ly: f32, lz: f32| -> Vec3 {
        vec3(cx + lx * cy + lz * sy, base_y + ly, cz - lx * sy + lz * cy)
    };
    let dark = |c: [u8; 3], m: f32| -> [u8; 3] {
        [
            (c[0] as f32 * m).clamp(0.0, 255.0) as u8,
            (c[1] as f32 * m).clamp(0.0, 255.0) as u8,
            (c[2] as f32 * m).clamp(0.0, 255.0) as u8,
        ]
    };

    let uniform = color;
    let uniform_dark = dark(color, 0.62);
    let uniform_hi = dark(color, 1.18);
    let boot = [36u8, 30, 26];
    let leather = [94u8, 62, 36];
    let skin = [232u8, 194, 158];
    let steel = [188u8, 198, 210];
    let brass = [224u8, 188, 86];
    let wood = [142u8, 94, 48];
    let pack_c = [118u8, 108, 82];

    let stride = if moving { (anim_t * 9.5 + phase).sin() } else { 0.0 };
    let bob = if moving {
        stride.abs() * 0.14 * sc
    } else {
        (anim_t * 2.2 + phase).sin() * 0.03 * sc
    };

    match kind {
        BattalionKind::Infantry => {
            // Заземлённая тень-подставка под бойцом
            batch.push_prism(cx, base_y - 0.02 * sc, cz, 0.68 * sc, 0.72 * sc, 0.05 * sc, 6, [28, 32, 26]);

            let leg_l = stride * 0.28 * sc;
            let leg_r = -stride * 0.28 * sc;
            // Сапоги и голенища
            batch.push_box(pt(-0.18 * sc, 0.28 * sc, leg_l).x, base_y + 0.28 * sc, pt(-0.18 * sc, 0.28 * sc, leg_l).z, 0.22 * sc, 0.56 * sc, 0.26 * sc, boot, 255);
            batch.push_box(pt(0.18 * sc, 0.28 * sc, leg_r).x, base_y + 0.28 * sc, pt(0.18 * sc, 0.28 * sc, leg_r).z, 0.22 * sc, 0.56 * sc, 0.26 * sc, boot, 255);
            // Полы шинели
            let skirt_p = pt(0.0, 0.76 * sc + bob, 0.0);
            batch.push_prism(skirt_p.x, skirt_p.y - 0.24 * sc, skirt_p.z, 0.36 * sc, 0.44 * sc, 0.48 * sc, 6, uniform_dark);
            // Торс / мундир
            let torso_p = pt(0.0, 1.32 * sc + bob, 0.0);
            batch.push_box(torso_p.x, torso_p.y, torso_p.z, 0.74 * sc, 0.86 * sc, 0.46 * sc, uniform, 255);
            // Ремень с пряжкой и портупея
            let belt_p = pt(0.0, 1.02 * sc + bob, 0.0);
            batch.push_box(belt_p.x, belt_p.y, belt_p.z, 0.78 * sc, 0.14 * sc, 0.50 * sc, leather, 255);
            let bkl_p = pt(0.0, 1.02 * sc + bob, 0.26 * sc);
            batch.push_box(bkl_p.x, bkl_p.y, bkl_p.z, 0.18 * sc, 0.14 * sc, 0.06 * sc, brass, 255);
            // Плечи / погоны
            let sh_l = pt(-0.42 * sc, 1.62 * sc + bob, 0.0);
            let sh_r = pt(0.42 * sc, 1.62 * sc + bob, 0.0);
            batch.push_box(sh_l.x, sh_l.y, sh_l.z, 0.20 * sc, 0.24 * sc, 0.34 * sc, uniform_hi, 255);
            batch.push_box(sh_r.x, sh_r.y, sh_r.z, 0.20 * sc, 0.24 * sc, 0.34 * sc, uniform_hi, 255);
            // Ранец за спиной с шинельной скаткой
            let pk_p = pt(0.0, 1.34 * sc + bob, -0.34 * sc);
            batch.push_box(pk_p.x, pk_p.y, pk_p.z, 0.52 * sc, 0.62 * sc, 0.26 * sc, pack_c, 255);
            let rl_p = pt(0.0, 1.72 * sc + bob, -0.34 * sc);
            batch.push_box(rl_p.x, rl_p.y, rl_p.z, 0.60 * sc, 0.18 * sc, 0.20 * sc, uniform_dark, 255);
            // Голова и каска 1910 года с козырьком и навершием
            let hd_p = pt(0.0, 2.02 * sc + bob, 0.02 * sc);
            batch.push_prism(hd_p.x, hd_p.y - 0.22 * sc, hd_p.z, 0.23 * sc, 0.22 * sc, 0.44 * sc, 6, skin);
            let hm_p = pt(0.0, 2.26 * sc + bob, 0.0);
            batch.push_prism(hm_p.x, hm_p.y - 0.06 * sc, hm_p.z, 0.24 * sc, 0.33 * sc, 0.30 * sc, 6, uniform_dark);
            let spk_p = pt(0.0, 2.52 * sc + bob, 0.0);
            batch.push_prism(spk_p.x, spk_p.y, spk_p.z, 0.02 * sc, 0.07 * sc, 0.24 * sc, 4, brass);

            // Винтовка со штыком (объёмный брус вместо тонкой линии)
            let (gun_start, gun_end) = if fighting {
                (pt(0.34 * sc, 1.50 * sc + bob, -0.02 * sc), pt(0.24 * sc, 1.60 * sc + bob, 1.78 * sc))
            } else if moving {
                (pt(0.38 * sc, 1.24 * sc + bob, -0.14 * sc), pt(0.30 * sc, 2.18 * sc + bob, 0.96 * sc))
            } else {
                (pt(0.46 * sc, 0.72 * sc + bob, 0.16 * sc), pt(0.46 * sc, 2.48 * sc + bob, 0.24 * sc))
            };
            let gun_mid = gun_start.lerp(gun_end, 0.52);
            batch.push_beam(gun_start, gun_mid, 0.055 * sc, wood);
            batch.push_beam(gun_mid, gun_end, 0.036 * sc, [68, 72, 76]);
            let bayo_end = gun_end + (gun_end - gun_start).normalize_or_zero() * (0.48 * sc);
            batch.push_beam(gun_end, bayo_end, 0.025 * sc, steel);

            if fighting {
                let fire_cycle = (anim_t * 5.2 + phase).fract();
                if fire_cycle < 0.24 {
                    batch.push_box(bayo_end.x, bayo_end.y, bayo_end.z, 0.40 * sc, 0.40 * sc, 0.40 * sc, [255, 224, 96], 255);
                    batch.push_beam(bayo_end, pt(0.22 * sc, 1.58 * sc, 3.6 * sc), 0.04 * sc, [255, 185, 65]);
                }
                if fire_cycle > 0.15 && fire_cycle < 0.82 {
                    let sp = (fire_cycle - 0.15) / 0.67;
                    let sz = (0.28 + sp * 0.34) * sc;
                    let sm_p = pt(0.22 * sc, (1.65 + sp * 1.1) * sc, (1.8 + sp * 0.7) * sc);
                    smoke.push((sm_p.x, sm_p.y, sm_p.z, sz, ((1.0 - sp) * 155.0) as u8));
                }
            }
        }
        BattalionKind::Cavalry => {
            let horse = [124u8, 76, 44];
            let horse_dark = [76u8, 46, 26];
            let leg_f = stride * 0.36 * sc;

            batch.push_prism(cx, base_y - 0.02 * sc, cz, 0.82 * sc, 0.86 * sc, 0.05 * sc, 6, [28, 32, 26]);
            // Четыре ноги с копытами
            for (lx, lz, off) in [
                (-0.24 * sc, 0.56 * sc, leg_f),
                (0.24 * sc, 0.56 * sc, -leg_f),
                (-0.24 * sc, -0.56 * sc, -leg_f),
                (0.24 * sc, -0.56 * sc, leg_f),
            ] {
                let p_leg = pt(lx, 0.44 * sc, lz + off);
                batch.push_box(p_leg.x, p_leg.y, p_leg.z, 0.15 * sc, 0.78 * sc, 0.16 * sc, horse, 255);
                let p_hf = pt(lx, 0.09 * sc, lz + off);
                batch.push_box(p_hf.x, p_hf.y, p_hf.z, 0.18 * sc, 0.18 * sc, 0.20 * sc, boot, 255);
            }
            // Корпус лошади + чепрак в цвете страны
            let body_p = pt(0.0, 1.04 * sc + bob, 0.0);
            batch.push_box(body_p.x, body_p.y, body_p.z, 0.66 * sc, 0.62 * sc, 1.56 * sc, horse, 255);
            let bl_p = pt(0.0, 1.12 * sc + bob, -0.04 * sc);
            batch.push_box(bl_p.x, bl_p.y, bl_p.z, 0.74 * sc, 0.46 * sc, 0.72 * sc, uniform_dark, 255);
            // Хвост
            batch.push_beam(pt(0.0, 1.18 * sc + bob, -0.78 * sc), pt(0.0, 0.66 * sc + bob, -1.04 * sc), 0.09 * sc, horse_dark);
            // Шея и голова лошади
            batch.push_beam(pt(0.0, 1.24 * sc + bob, 0.56 * sc), pt(0.0, 1.88 * sc + bob, 0.92 * sc), 0.20 * sc, horse);
            batch.push_beam(pt(0.0, 1.88 * sc + bob, 0.92 * sc), pt(0.0, 1.68 * sc + bob, 1.28 * sc), 0.14 * sc, horse_dark);
            // Всадник
            let rt_p = pt(0.0, 1.76 * sc + bob, -0.04 * sc);
            batch.push_box(rt_p.x, rt_p.y, rt_p.z, 0.56 * sc, 0.78 * sc, 0.42 * sc, uniform, 255);
            let rh_p = pt(0.0, 2.34 * sc + bob, -0.04 * sc);
            batch.push_prism(rh_p.x, rh_p.y - 0.18 * sc, rh_p.z, 0.20 * sc, 0.19 * sc, 0.36 * sc, 6, skin);
            let rhm_p = pt(0.0, 2.54 * sc + bob, -0.04 * sc);
            batch.push_prism(rhm_p.x, rhm_p.y - 0.04 * sc, rhm_p.z, 0.20 * sc, 0.28 * sc, 0.24 * sc, 6, uniform_dark);
            // Сабля
            batch.push_beam(pt(0.36 * sc, 1.78 * sc + bob, 0.08 * sc), pt(0.56 * sc, 2.74 * sc + bob, 0.74 * sc), 0.04 * sc, steel);
        }
        BattalionKind::Artillery => {
            let gun_col = [88u8, 102, 78];
            let gun_dark = [58u8, 68, 52];
            let wheel_col = [132u8, 92, 48];

            batch.push_prism(cx, base_y - 0.02 * sc, cz, 0.96 * sc, 1.00 * sc, 0.05 * sc, 6, [28, 32, 26]);
            // Два больших колеса с ободами
            for sx_off in [-0.56 * sc, 0.56 * sc] {
                let wp = pt(sx_off, 0.46 * sc, 0.04 * sc);
                batch.push_box(wp.x, wp.y, wp.z, 0.16 * sc, 0.86 * sc, 0.86 * sc, wheel_col, 255);
                let hb = pt(sx_off * 1.12, 0.46 * sc, 0.04 * sc);
                batch.push_box(hb.x, hb.y, hb.z, 0.12 * sc, 0.26 * sc, 0.26 * sc, steel, 255);
            }
            // Станина и щит орудия
            let cr_p = pt(0.0, 0.42 * sc, -0.36 * sc);
            batch.push_box(cr_p.x, cr_p.y, cr_p.z, 0.56 * sc, 0.28 * sc, 1.12 * sc, gun_col, 255);
            let sh_p = pt(0.0, 0.86 * sc, 0.20 * sc);
            batch.push_box(sh_p.x, sh_p.y, sh_p.z, 1.08 * sc, 0.72 * sc, 0.16 * sc, gun_dark, 255);
            // Ствол
            let muzzle = pt(0.0, 0.98 * sc, 1.54 * sc);
            batch.push_beam(pt(0.0, 0.76 * sc, -0.18 * sc), muzzle, 0.095 * sc, steel);
            // Ящик снарядов
            let am_p = pt(0.76 * sc, 0.28 * sc, -0.44 * sc);
            batch.push_box(am_p.x, am_p.y, am_p.z, 0.52 * sc, 0.44 * sc, 0.42 * sc, wood, 255);
            // Артиллерист
            let ld_p = pt(-0.84 * sc, 0.78 * sc, -0.26 * sc);
            batch.push_box(ld_p.x, ld_p.y, ld_p.z, 0.50 * sc, 1.02 * sc, 0.40 * sc, uniform, 255);
            let lh_p = pt(-0.84 * sc, 1.48 * sc, -0.26 * sc);
            batch.push_prism(lh_p.x, lh_p.y - 0.16 * sc, lh_p.z, 0.18 * sc, 0.17 * sc, 0.34 * sc, 6, skin);
            let lhm_p = pt(-0.84 * sc, 1.68 * sc, -0.26 * sc);
            batch.push_prism(lhm_p.x, lhm_p.y - 0.04 * sc, lhm_p.z, 0.18 * sc, 0.25 * sc, 0.20 * sc, 6, uniform_dark);

            if fighting {
                let fire_cycle = (anim_t * 3.1 + phase).fract();
                if fire_cycle < 0.24 {
                    batch.push_box(muzzle.x, muzzle.y, muzzle.z, 0.56 * sc, 0.56 * sc, 0.56 * sc, [255, 200, 72], 255);
                }
                if fire_cycle > 0.12 && fire_cycle < 0.86 {
                    let sp = (fire_cycle - 0.12) / 0.74;
                    let sz = (0.34 + sp * 0.46) * sc;
                    let sm_p = pt(0.0, (1.0 + sp * 1.4) * sc, (1.45 + sp * 0.9) * sc);
                    smoke.push((sm_p.x, sm_p.y, sm_p.z, sz, ((1.0 - sp) * 175.0) as u8));
                }
            }
        }
        BattalionKind::ArmoredCar => {
            let hull = [
                ((color[0] as u16 + 110) / 2) as u8,
                ((color[1] as u16 + 118) / 2) as u8,
                ((color[2] as u16 + 126) / 2) as u8,
            ];
            batch.push_prism(cx, base_y - 0.02 * sc, cz, 1.00 * sc, 1.04 * sc, 0.05 * sc, 6, [28, 32, 26]);
            for (wx, wz) in [(-0.56 * sc, 0.56 * sc), (0.56 * sc, 0.56 * sc), (-0.56 * sc, -0.56 * sc), (0.56 * sc, -0.56 * sc)] {
                let wp = pt(wx, 0.30 * sc, wz);
                batch.push_box(wp.x, wp.y, wp.z, 0.22 * sc, 0.56 * sc, 0.56 * sc, boot, 255);
            }
            let h_p = pt(0.0, 0.68 * sc + bob * 0.4, 0.0);
            batch.push_box(h_p.x, h_p.y, h_p.z, 0.98 * sc, 0.58 * sc, 1.72 * sc, hull, 255);
            let hood_p = pt(0.0, 0.64 * sc + bob * 0.4, 0.72 * sc);
            batch.push_box(hood_p.x, hood_p.y, hood_p.z, 0.76 * sc, 0.48 * sc, 0.52 * sc, uniform_dark, 255);
            let tur_p = pt(0.0, 0.96 * sc + bob * 0.4, -0.10 * sc);
            batch.push_prism(tur_p.x, tur_p.y, tur_p.z, 0.30 * sc, 0.40 * sc, 0.42 * sc, 8, uniform_dark);
            let gun_tip = pt(0.0, 1.22 * sc + bob * 0.4, 1.38 * sc);
            batch.push_beam(pt(0.0, 1.20 * sc + bob * 0.4, 0.14 * sc), gun_tip, 0.06 * sc, steel);
            if fighting && (anim_t * 7.0 + phase).fract() < 0.3 {
                batch.push_box(gun_tip.x, gun_tip.y, gun_tip.z, 0.38 * sc, 0.38 * sc, 0.38 * sc, [255, 224, 96], 255);
            }
        }
    }
}

struct GameState {
    screen: AppScreen,
    menu_modal: MenuModal,
    modal_return_to_pause: bool,
    settings: GameSettings,
    save_slots: Vec<SaveSlotInfo>,
    save_dir_label: String,
    toast: Option<(String, f32)>,
    started: bool,
    country_select_modal: bool,
    minor_flag_scroll: usize,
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
    selected_army: Option<u32>,
    selected_marshal: Option<u32>,
    frontline_mode: bool,
    active_tab: u8, // 0 = нет, 1 = Стройка, 2 = Заводы, 3 = Армия, 4 = Флот и Авиация, 5 = Страна, 6 = Дипломатия, 7 = Наука
    build_brush: Option<BuildKind>,
    queue_scroll: usize,
    selected_tpl: usize,
    editing_tpl: bool,
    army_subtab: u8, // 0 = Дивизии/Шаблоны, 1 = Оккупация и гарнизоны
    designer_brush: DesignerBrush,
    rebase_wing_idx: Option<usize>,
    rebase_fleet_idx: Option<usize>,
    selected_fleet_idx: usize,
    nav_air_mode: u8, // 0 = Флот (HoI4), 1 = Конструктор кораблей, 2 = Авиабазы, 3 = Конструктор самолётов
    selected_ship_tpl: usize,
    selected_air_tpl: usize,
    research_branch: TechBranch,
    research_subtab: u8,
    research_scroll: Vec2,
    research_dragging: bool,
    decision_cat: DecisionCategory,
    focus_scroll: Vec2,
    selected_focus: Option<usize>,
    country_subtab: u8, // 0 = Законы, 1 = Советники и офицеры
    prod_picker_cat: u8, // 0=all, 1=rifles, 2=art, 3=support, 4=air, 5=navy/anchor
    prod_show_outdated: bool,
    prod_selected_model: [u8; 4], // chosen tier label index per line (0..3)
    prod_scroll: f32,
    research_selected: Option<TechId>,
    diplomacy_target: Option<usize>,
    show_log_drawer: bool,
    show_alliances_drawer: bool,
    last_alliances_mode: bool,
    last_daynight_hour: i32,
    was_peace_conf: bool,

    used_touch: bool,
    is_fullscreen: bool,
    drag_start: Vec2,
    drag_last: Vec2,
    drag_started_on_ui: bool,
    is_panning: bool,
    mouse_down: bool,
    pan_touch_id: Option<u64>,
    pinch_ids: Option<(u64, u64)>,
    pinch_dist: Option<f32>,
    pinch_mid: Option<Vec2>,
    tap_pos: Option<Vec2>,
    right_click_pos: Option<Vec2>,

    // Карта (3D-рельеф без мерцания), буфер дивизий и кэш штриховки стройки
    anim_time: f32,
    prov_grid: Vec<Option<usize>>,
    shared_borders: std::collections::HashMap<(usize, usize), Vec<(f32, f32, f32, f32)>>,
    prov_geom: Vec<ProvGeom>,
    prov_stacks: Vec<Option<ProvDivStack>>,
    atlas: MapAtlas,
    last_build_sig: Vec<(usize, BuildKind)>,
    bld_batch: MeshBatch3D,
    smoke_buf: Vec<(f32, f32, f32, f32, u8)>,
    placed_labels: Vec<(f32, f32, f32, f32)>,
    label_order: Vec<usize>,
    // Пространственная сетка для быстрого поиска пересечений подписей городов.
    // Индексы в ячейках ссылаются на placed_labels.
    label_grid: Vec<Vec<usize>>,
    label_grid_w: usize,
    label_grid_h: usize,
    border_flags_buf: Vec<bool>,
    shown_enemy_buf: Vec<bool>,
    owner_div_buf: Vec<u32>,
    portraits: PortraitStore,
    last_use_prov: bool,
    last_show_bld: bool,
    last_show_unit: bool,
}

fn ui_scale() -> f32 {
    let sw = screen_width();
    let sh = screen_height();
    #[cfg(target_os = "android")]
    {
        (sh / 460.0).min(sw / 840.0).clamp(0.75, 3.0)
    }
    #[cfg(not(target_os = "android"))]
    {
        // Компактный масштаб интерфейса на ПК (как в HoI4), не меняет мобильную версию
        (sh / 690.0).min(sw / 1240.0).clamp(0.75, 1.45)
    }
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

fn short_name(name: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if i >= max_chars {
            out.push_str("..");
            break;
        }
        out.push(ch);
    }
    out
}

fn wrap_short_lines(text: &str, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        let clen = cur.chars().count();
        if clen == 0 {
            cur.push_str(word);
        } else if clen + 1 + wlen <= max_chars {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(cur);
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > max_lines {
        let mut last = lines[max_lines - 1].clone();
        for extra in &lines[max_lines..] {
            last.push(' ');
            last.push_str(extra);
        }
        lines.truncate(max_lines - 1);
        lines.push(short_name(&last, max_chars));
    }
    lines
}

fn diplo_notice_color(kind: DiploNoticeKind) -> Color {
    match kind {
        DiploNoticeKind::War | DiploNoticeKind::CallToWar => Color::from_rgba(225, 74, 68, 255),
        DiploNoticeKind::WarGoal => Color::from_rgba(244, 134, 48, 255),
        DiploNoticeKind::WhitePeace | DiploNoticeKind::PeaceConference => GOLD,
        DiploNoticeKind::Nap | DiploNoticeKind::Guarantee => Color::from_rgba(78, 196, 240, 255),
        DiploNoticeKind::Alliance => Color::from_rgba(88, 214, 114, 255),
        DiploNoticeKind::NapBroken | DiploNoticeKind::AllianceLeave | DiploNoticeKind::GuaranteeRevoked => {
            Color::from_rgba(232, 146, 86, 255)
        }
    }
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

fn draw_txt_centered(text: &str, cx: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let fsz = size.round().max(8.0) as u16;
    let m = measure_text(text, font, fsz, 1.0);
    draw_text_ex(
        text,
        cx - m.width * 0.5,
        y,
        TextParams {
            font,
            font_size: fsz,
            color,
            ..Default::default()
        },
    );
}

fn draw_hoi4_frame(x: f32, y: f32, w: f32, h: f32, s: f32) {
    draw_rectangle(x + 4.0 * s, y + 5.0 * s, w, h, Color::from_rgba(0, 0, 0, 125));
    draw_rectangle(x, y, w, h, Color::from_rgba(10, 13, 10, 240));
    draw_rectangle(x + 4.0 * s, y + 4.0 * s, w - 8.0 * s, h - 8.0 * s, Color::from_rgba(17, 21, 17, 232));
    draw_rectangle_lines(x, y, w, h, 2.0 * s, Color::from_rgba(138, 124, 86, 238));
    draw_rectangle_lines(x + 3.0 * s, y + 3.0 * s, w - 6.0 * s, h - 6.0 * s, 1.0 * s, Color::from_rgba(62, 68, 56, 220));
    let rc = Color::from_rgba(162, 140, 88, 235);
    let rd = Color::from_rgba(52, 44, 28, 240);
    for (rx, ry) in [
        (x + 7.5 * s, y + 7.5 * s),
        (x + w - 7.5 * s, y + 7.5 * s),
        (x + 7.5 * s, y + h - 7.5 * s),
        (x + w - 7.5 * s, y + h - 7.5 * s),
    ] {
        draw_circle(rx, ry, 2.3 * s, rd);
        draw_circle(rx - 0.3 * s, ry - 0.3 * s, 1.5 * s, rc);
    }
}

fn hoi4_menu_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    highlight: bool,
    disabled: bool,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> bool {
    let clicked = !disabled
        && tap
            .map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h)
            .unwrap_or(false);
    let (top_c, bot_c, border_c, txt_c) = if disabled {
        (
            Color::from_rgba(28, 32, 28, 210),
            Color::from_rgba(18, 21, 18, 215),
            Color::from_rgba(62, 66, 58, 180),
            Color::from_rgba(116, 120, 112, 200),
        )
    } else if highlight {
        (
            Color::from_rgba(66, 80, 56, 248),
            Color::from_rgba(36, 46, 32, 248),
            Color::from_rgba(196, 168, 92, 250),
            Color::from_rgba(248, 232, 180, 255),
        )
    } else {
        (
            Color::from_rgba(52, 60, 50, 246),
            Color::from_rgba(28, 34, 28, 248),
            Color::from_rgba(118, 112, 86, 232),
            Color::from_rgba(228, 224, 210, 255),
        )
    };
    draw_rectangle(x, y, w, h, bot_c);
    draw_rectangle(x + 1.0 * s, y + 1.0 * s, w - 2.0 * s, h * 0.48, top_c);
    draw_line(
        x + 2.0 * s,
        y + 1.5 * s,
        x + w - 2.0 * s,
        y + 1.5 * s,
        1.0 * s,
        Color::from_rgba(255, 255, 240, if disabled { 16 } else { 42 }),
    );
    draw_rectangle_lines(x, y, w, h, 1.3 * s, border_c);
    draw_txt_centered(label, x + w * 0.5, y + h * 0.65, 13.0 * s, txt_c, font);
    clicked
}

fn draw_hoi4_round_icon(
    cx: f32,
    cy: f32,
    r: f32,
    kind: u8,
    s: f32,
    tap: Option<Vec2>,
) -> bool {
    let clicked = tap
        .map(|p| (p.x - cx).powi(2) + (p.y - cy).powi(2) <= (r + 3.0 * s).powi(2))
        .unwrap_or(false);
    draw_circle(cx, cy + 1.5 * s, r + 1.0 * s, Color::from_rgba(0, 0, 0, 120));
    draw_circle(cx, cy, r, Color::from_rgba(148, 120, 64, 242));
    draw_circle(cx, cy, r - 2.2 * s, Color::from_rgba(46, 40, 26, 248));
    draw_circle_lines(cx, cy, r - 2.2 * s, 1.0 * s, Color::from_rgba(202, 168, 92, 210));
    let ic = Color::from_rgba(232, 206, 136, 255);
    match kind {
        0 => {
            draw_rectangle(cx - 5.5 * s, cy - 5.5 * s, 11.0 * s, 11.0 * s, ic);
            draw_rectangle(cx - 3.2 * s, cy - 5.5 * s, 6.4 * s, 4.0 * s, Color::from_rgba(46, 40, 26, 255));
            draw_rectangle(cx - 3.6 * s, cy + 0.5 * s, 7.2 * s, 4.0 * s, Color::from_rgba(72, 58, 34, 255));
        }
        1 => {
            for k in 0..6 {
                let ang = k as f32 * std::f32::consts::TAU / 6.0;
                draw_circle(cx + ang.cos() * 5.2 * s, cy + ang.sin() * 5.2 * s, 2.0 * s, ic);
            }
            draw_circle(cx, cy, 4.6 * s, ic);
            draw_circle(cx, cy, 2.1 * s, Color::from_rgba(46, 40, 26, 255));
        }
        2 => {
            draw_triangle(
                vec2(cx, cy - 6.6 * s),
                vec2(cx - 5.2 * s, cy + 4.4 * s),
                vec2(cx + 5.2 * s, cy + 4.4 * s),
                ic,
            );
            draw_triangle(
                vec2(cx, cy + 6.4 * s),
                vec2(cx - 5.8 * s, cy - 2.0 * s),
                vec2(cx + 5.8 * s, cy - 2.0 * s),
                ic,
            );
        }
        _ => {
            draw_circle_lines(cx, cy, 6.0 * s, 1.4 * s, ic);
            draw_line(cx - 6.0 * s, cy, cx + 6.0 * s, cy, 1.1 * s, ic);
            draw_line(cx, cy - 6.0 * s, cx, cy + 6.0 * s, 1.1 * s, ic);
            draw_circle_lines(cx, cy, 3.0 * s, 1.0 * s, ic);
        }
    }
    clicked
}

fn draw_iron_front_logo(x: f32, y: f32, s: f32, font: Option<&Font>) {
    let sh_col = Color::from_rgba(6, 8, 8, 225);
    let rim_col = Color::from_rgba(198, 200, 194, 248);
    let main_col = Color::from_rgba(116, 120, 114, 248);

    draw_rectangle(x + 2.0 * s, y + 36.0 * s, 194.0 * s, 6.0 * s, sh_col);
    draw_rectangle(x + 2.0 * s, y + 35.0 * s, 192.0 * s, 4.0 * s, Color::from_rgba(92, 96, 90, 240));
    draw_line(x + 2.0 * s, y + 35.0 * s, x + 194.0 * s, y + 35.0 * s, 1.2 * s, rim_col);
    draw_rectangle(x + 2.0 * s, y + 54.0 * s, 194.0 * s, 5.0 * s, sh_col);
    draw_rectangle(x + 2.0 * s, y + 53.0 * s, 192.0 * s, 3.5 * s, Color::from_rgba(92, 96, 90, 240));
    draw_line(x + 2.0 * s, y + 53.0 * s, x + 194.0 * s, y + 53.0 * s, 1.1 * s, rim_col);

    let sz_big = 42.0 * s;
    for (ox, oy, col) in [(3.0, 3.0, sh_col), (-1.2, -1.2, rim_col), (0.0, 0.0, main_col)] {
        draw_txt_centered("IRON", x + 98.0 * s + ox * s, y + 31.0 * s + oy * s, sz_big, col, font);
    }
    draw_rectangle(x + 68.0 * s, y + 33.0 * s, 60.0 * s, 24.0 * s, Color::from_rgba(18, 22, 18, 245));
    draw_rectangle_lines(x + 68.0 * s, y + 33.0 * s, 60.0 * s, 24.0 * s, 1.5 * s, Color::from_rgba(186, 158, 92, 245));
    draw_txt_centered("1910", x + 98.0 * s, y + 50.5 * s, 16.5 * s, GOLD, font);

    for (ox, oy, col) in [(3.0, 3.0, sh_col), (-1.2, -1.2, rim_col), (0.0, 0.0, main_col)] {
        draw_txt_centered("FRONT", x + 98.0 * s + ox * s, y + 92.0 * s + oy * s, sz_big, col, font);
    }
}

fn draw_studio_shield(x: f32, y: f32, s: f32, font: Option<&Font>) {
    let w = 98.0 * s;
    let h = 112.0 * s;
    let cx = x + w * 0.5;
    let top_y = y + 34.0 * s;
    let bot_y = y + h;

    draw_rectangle(x + 2.0 * s, y + 2.0 * s, w, 34.0 * s, Color::from_rgba(8, 10, 8, 205));
    draw_rectangle(x, y, w, 33.0 * s, Color::from_rgba(218, 220, 214, 242));
    draw_rectangle_lines(x, y, w, 33.0 * s, 1.6 * s, Color::from_rgba(32, 42, 34, 245));
    draw_txt_centered("IRON", cx, y + 15.5 * s, 15.0 * s, Color::from_rgba(22, 32, 26, 255), font);
    draw_txt_centered("STUDIO 1910", cx, y + 28.0 * s, 9.6 * s, Color::from_rgba(38, 62, 46, 255), font);

    let sh_h = 44.0 * s;
    draw_rectangle(x + 6.0 * s, top_y, w - 12.0 * s, sh_h, Color::from_rgba(16, 20, 18, 245));
    draw_triangle(
        vec2(x + 6.0 * s, top_y + sh_h),
        vec2(x + w - 6.0 * s, top_y + sh_h),
        vec2(cx, bot_y + 2.0 * s),
        Color::from_rgba(16, 20, 18, 245),
    );
    draw_rectangle(x + 9.0 * s, top_y + 2.0 * s, w - 18.0 * s, sh_h - 1.0 * s, Color::from_rgba(206, 212, 206, 245));
    draw_triangle(
        vec2(x + 9.0 * s, top_y + sh_h),
        vec2(x + w - 9.0 * s, top_y + sh_h),
        vec2(cx, bot_y - 2.0 * s),
        Color::from_rgba(206, 212, 206, 245),
    );
    draw_rectangle(x + 13.0 * s, top_y + 5.0 * s, w - 26.0 * s, sh_h - 4.0 * s, Color::from_rgba(44, 98, 64, 250));
    draw_triangle(
        vec2(x + 13.0 * s, top_y + sh_h),
        vec2(x + w - 13.0 * s, top_y + sh_h),
        vec2(cx, bot_y - 8.0 * s),
        Color::from_rgba(44, 98, 64, 250),
    );
    let ec_y = top_y + 34.0 * s;
    draw_circle(cx, ec_y, 18.0 * s, Color::from_rgba(24, 62, 40, 240));
    draw_circle_lines(cx, ec_y, 16.0 * s, 2.0 * s, Color::from_rgba(220, 224, 216, 245));
    for k in 0..8 {
        let ang = k as f32 * std::f32::consts::TAU / 8.0;
        draw_circle(cx + ang.cos() * 17.5 * s, ec_y + ang.sin() * 17.5 * s, 2.4 * s, Color::from_rgba(220, 224, 216, 245));
    }
    draw_triangle(
        vec2(cx, ec_y - 11.5 * s),
        vec2(cx - 9.5 * s, ec_y + 7.5 * s),
        vec2(cx + 9.5 * s, ec_y + 7.5 * s),
        Color::from_rgba(232, 214, 152, 250),
    );
    draw_triangle(
        vec2(cx, ec_y + 11.0 * s),
        vec2(cx - 10.5 * s, ec_y - 3.5 * s),
        vec2(cx + 10.5 * s, ec_y - 3.5 * s),
        Color::from_rgba(232, 214, 152, 250),
    );
    draw_circle(cx, ec_y, 4.2 * s, Color::from_rgba(44, 98, 64, 255));
}

fn build_kind_color(kind: BuildKind) -> Color {
    match kind {
        BuildKind::CivFactory => Color::from_rgba(244, 152, 38, 255),     // Оранжевый
        BuildKind::MilFactory => Color::from_rgba(82, 198, 92, 255),      // Зелёный
        BuildKind::Infrastructure => Color::from_rgba(78, 172, 248, 255), // Голубой
        BuildKind::Fort => Color::from_rgba(184, 194, 210, 255),          // Стальной серый
        BuildKind::Dockyard => Color::from_rgba(46, 214, 198, 255),       // Бирюзовый
        BuildKind::Airbase => Color::from_rgba(186, 138, 248, 255),       // Сиреневый
    }
}

fn draw_build_icon(kind: BuildKind, cx: f32, cy: f32, sz: f32) {
    let dark = Color::from_rgba(20, 24, 30, 255);
    match kind {
        BuildKind::CivFactory => {
            let col = build_kind_color(kind);
            let shade = Color::from_rgba(186, 108, 22, 255);
            draw_rectangle(cx - sz * 0.44, cy - sz * 0.02, sz * 0.88, sz * 0.44, col);
            draw_triangle(
                vec2(cx - sz * 0.44, cy - sz * 0.02),
                vec2(cx - sz * 0.44, cy - sz * 0.28),
                vec2(cx - sz * 0.14, cy - sz * 0.02),
                col,
            );
            draw_triangle(
                vec2(cx - sz * 0.14, cy - sz * 0.02),
                vec2(cx - sz * 0.14, cy - sz * 0.28),
                vec2(cx + sz * 0.16, cy - sz * 0.02),
                col,
            );
            draw_rectangle(cx + sz * 0.22, cy - sz * 0.44, sz * 0.16, sz * 0.44, shade);
            draw_rectangle(cx + sz * 0.20, cy - sz * 0.46, sz * 0.20, sz * 0.07, col);
            for i in 0..3 {
                let wx = cx - sz * 0.34 + i as f32 * sz * 0.24;
                draw_rectangle(wx, cy + sz * 0.10, sz * 0.14, sz * 0.16, dark);
            }
        }
        BuildKind::MilFactory => {
            let col = build_kind_color(kind);
            let shade = Color::from_rgba(48, 134, 58, 255);
            let accent = Color::from_rgba(235, 220, 120, 255);
            draw_rectangle(cx - sz * 0.44, cy - sz * 0.04, sz * 0.88, sz * 0.46, col);
            draw_rectangle(cx - sz * 0.38, cy - sz * 0.42, sz * 0.12, sz * 0.38, shade);
            draw_rectangle(cx - sz * 0.20, cy - sz * 0.36, sz * 0.12, sz * 0.32, shade);
            draw_rectangle(cx - sz * 0.04, cy - sz * 0.16, sz * 0.46, sz * 0.12, shade);
            draw_circle(cx + sz * 0.06, cy + sz * 0.22, sz * 0.12, dark);
            draw_circle(cx + sz * 0.06, cy + sz * 0.22, sz * 0.06, accent);
            draw_line(cx + sz * 0.06, cy + sz * 0.20, cx + sz * 0.34, cy + sz * 0.06, (sz * 0.09).max(1.5), accent);
        }
        BuildKind::Infrastructure => {
            let col = build_kind_color(kind);
            let tie = Color::from_rgba(180, 224, 255, 255);
            for i in 0..4 {
                let t = i as f32 / 3.0;
                let y = cy - sz * 0.30 + t * sz * 0.64;
                let hw = sz * (0.18 + t * 0.24);
                draw_line(cx - hw, y, cx + hw, y, (sz * 0.09).max(1.5), tie);
            }
            draw_line(cx - sz * 0.34, cy + sz * 0.40, cx - sz * 0.12, cy - sz * 0.40, (sz * 0.11).max(2.0), col);
            draw_line(cx + sz * 0.34, cy + sz * 0.40, cx + sz * 0.12, cy - sz * 0.40, (sz * 0.11).max(2.0), col);
        }
        BuildKind::Fort => {
            let col = build_kind_color(kind);
            let shade = Color::from_rgba(116, 126, 140, 255);
            draw_rectangle(cx - sz * 0.46, cy + sz * 0.24, sz * 0.92, sz * 0.18, shade);
            draw_rectangle(cx - sz * 0.40, cy - sz * 0.10, sz * 0.80, sz * 0.36, col);
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.30, sz * 0.60, sz * 0.20, col);
            draw_triangle(
                vec2(cx - sz * 0.42, cy - sz * 0.08),
                vec2(cx - sz * 0.30, cy - sz * 0.30),
                vec2(cx - sz * 0.30, cy - sz * 0.08),
                shade,
            );
            draw_triangle(
                vec2(cx + sz * 0.42, cy - sz * 0.08),
                vec2(cx + sz * 0.30, cy - sz * 0.30),
                vec2(cx + sz * 0.30, cy - sz * 0.08),
                shade,
            );
            draw_rectangle(cx - sz * 0.26, cy - sz * 0.02, sz * 0.52, sz * 0.14, dark);
        }
        BuildKind::Dockyard => {
            let col = build_kind_color(kind);
            let water = Color::from_rgba(40, 120, 165, 255);
            draw_rectangle(cx - sz * 0.46, cy + sz * 0.24, sz * 0.92, sz * 0.18, water);
            draw_rectangle(cx - sz * 0.36, cy - sz * 0.36, sz * 0.12, sz * 0.60, col);
            draw_line(cx - sz * 0.36, cy - sz * 0.34, cx + sz * 0.38, cy - sz * 0.20, (sz * 0.10).max(1.8), col);
            draw_line(cx + sz * 0.24, cy - sz * 0.22, cx + sz * 0.24, cy + sz * 0.06, (sz * 0.07).max(1.2), WHITE);
            draw_rectangle(cx - sz * 0.16, cy + sz * 0.08, sz * 0.52, sz * 0.16, col);
        }
        BuildKind::Airbase => {
            let col = build_kind_color(kind);
            draw_rectangle(cx - sz * 0.44, cy - sz * 0.14, sz * 0.88, sz * 0.14, col);
            draw_rectangle(cx - sz * 0.08, cy - sz * 0.36, sz * 0.16, sz * 0.72, col);
            draw_rectangle(cx - sz * 0.24, cy + sz * 0.26, sz * 0.48, sz * 0.10, col);
            draw_circle(cx, cy - sz * 0.36, sz * 0.08, WHITE);
        }
    }
}

fn draw_equip_icon(line_id: u8, cx: f32, cy: f32, sz: f32) {
    match line_id {
        0 => {
            // Детальная винтовка (приклад, затвор, ствол, штык — не «отвёртка»!)
            let wood = Color::from_rgba(168, 106, 52, 255);
            let wood_hi = Color::from_rgba(202, 138, 76, 255);
            let steel = Color::from_rgba(156, 168, 182, 255);
            let dark = Color::from_rgba(48, 54, 62, 255);
            // Приклад
            draw_triangle(
                vec2(cx - sz * 0.48, cy + sz * 0.14),
                vec2(cx - sz * 0.44, cy - sz * 0.04),
                vec2(cx - sz * 0.14, cy + sz * 0.00),
                wood,
            );
            draw_triangle(
                vec2(cx - sz * 0.48, cy + sz * 0.14),
                vec2(cx - sz * 0.14, cy + sz * 0.00),
                vec2(cx - sz * 0.14, cy + sz * 0.08),
                wood,
            );
            // Цевьё и ствольная коробка
            draw_rectangle(cx - sz * 0.14, cy - sz * 0.03, sz * 0.34, sz * 0.09, wood_hi);
            draw_rectangle(cx - sz * 0.14, cy - sz * 0.07, sz * 0.14, sz * 0.05, dark);
            // Спусковая скоба и рукоять затвора
            draw_circle_lines(cx - sz * 0.12, cy + sz * 0.07, sz * 0.045, (sz * 0.03).max(0.8), dark);
            draw_line(cx - sz * 0.06, cy - sz * 0.06, cx - sz * 0.04, cy - sz * 0.13, (sz * 0.04).max(1.0), steel);
            // Длинный стальной ствол и мушка
            draw_rectangle(cx + sz * 0.18, cy - sz * 0.05, sz * 0.24, sz * 0.045, steel);
            draw_line(cx + sz * 0.39, cy - sz * 0.05, cx + sz * 0.39, cy - sz * 0.11, (sz * 0.03).max(0.9), WHITE);
            // Штык
            draw_line(cx + sz * 0.42, cy - sz * 0.03, cx + sz * 0.52, cy - sz * 0.03, (sz * 0.035).max(1.0), Color::from_rgba(224, 232, 240, 255));
        }
        1 => {
            // Детальная полевая пушка/гаубица со щитом и спицами
            let gun = Color::from_rgba(148, 168, 132, 255);
            let steel = Color::from_rgba(92, 106, 118, 255);
            let wood = Color::from_rgba(156, 108, 56, 255);
            // Лафет и сошник
            draw_line(cx - sz * 0.44, cy + sz * 0.24, cx + sz * 0.04, cy + sz * 0.08, (sz * 0.11).max(2.0), wood);
            // Толстый ствол и накатник
            draw_line(cx - sz * 0.08, cy - sz * 0.02, cx + sz * 0.44, cy - sz * 0.22, (sz * 0.13).max(2.2), gun);
            draw_line(cx - sz * 0.02, cy + sz * 0.05, cx + sz * 0.28, cy - sz * 0.07, (sz * 0.08).max(1.4), steel);
            // Бронещит
            draw_line(cx + sz * 0.06, cy - sz * 0.20, cx + sz * 0.14, cy + sz * 0.14, (sz * 0.09).max(1.6), gun);
            // Колесо со спицами
            let wx = cx + sz * 0.04;
            let wy = cy + sz * 0.16;
            let wr = sz * 0.19;
            draw_circle_lines(wx, wy, wr, (sz * 0.07).max(1.4), wood);
            for si in 0..4 {
                let ang = si as f32 * 0.785;
                draw_line(wx - ang.cos() * wr, wy - ang.sin() * wr, wx + ang.cos() * wr, wy + ang.sin() * wr, (sz * 0.035).max(0.8), wood);
            }
            draw_circle(wx, wy, sz * 0.055, GOLD);
        }
        2 => {
            // Доп. оснащение: мед. ящик с крестом + полевая рация с антенной
            let crate_c = Color::from_rgba(88, 118, 76, 255);
            let trim = Color::from_rgba(52, 68, 44, 255);
            let cross = Color::from_rgba(244, 248, 252, 255);
            let radio = Color::from_rgba(72, 82, 92, 255);
            // Аптечка / ящик слева
            draw_rectangle(cx - sz * 0.42, cy - sz * 0.16, sz * 0.54, sz * 0.42, crate_c);
            draw_rectangle_lines(cx - sz * 0.42, cy - sz * 0.16, sz * 0.54, sz * 0.42, (sz * 0.05).max(1.0), trim);
            draw_rectangle(cx - sz * 0.20, cy - sz * 0.08, sz * 0.10, sz * 0.26, cross);
            draw_rectangle(cx - sz * 0.28, cy + sz * 0.00, sz * 0.26, sz * 0.10, cross);
            // Полевая рация справа
            draw_rectangle(cx + sz * 0.16, cy - sz * 0.06, sz * 0.26, sz * 0.32, radio);
            draw_rectangle_lines(cx + sz * 0.16, cy - sz * 0.06, sz * 0.26, sz * 0.32, (sz * 0.04).max(0.9), LIGHTGRAY);
            draw_circle(cx + sz * 0.29, cy + sz * 0.08, sz * 0.06, Color::from_rgba(224, 186, 86, 255));
            draw_line(cx + sz * 0.36, cy - sz * 0.06, cx + sz * 0.42, cy - sz * 0.36, (sz * 0.04).max(0.9), WHITE);
        }
        _ => {
            // Истребитель / биплан (вид сверху — широкие крылья, хвост, винт!)
            let body = Color::from_rgba(148, 162, 126, 255);
            let wing = Color::from_rgba(176, 188, 148, 255);
            let dark = Color::from_rgba(44, 52, 42, 255);
            let roundel = Color::from_rgba(218, 68, 62, 255);
            // Переднее крыло (длинное)
            draw_rectangle(cx - sz * 0.46, cy - sz * 0.14, sz * 0.92, sz * 0.18, wing);
            draw_rectangle_lines(cx - sz * 0.46, cy - sz * 0.14, sz * 0.92, sz * 0.18, (sz * 0.03).max(0.8), dark);
            // Опознавательные знаки на крыльях
            draw_circle(cx - sz * 0.30, cy - sz * 0.05, sz * 0.055, roundel);
            draw_circle(cx + sz * 0.30, cy - sz * 0.05, sz * 0.055, roundel);
            // Хвостовое оперение
            draw_rectangle(cx - sz * 0.20, cy + sz * 0.24, sz * 0.40, sz * 0.10, wing);
            // Заострённый фюзеляж
            draw_triangle(
                vec2(cx - sz * 0.09, cy + sz * 0.30),
                vec2(cx + sz * 0.09, cy + sz * 0.30),
                vec2(cx, cy - sz * 0.38),
                body,
            );
            draw_circle(cx, cy + sz * 0.04, sz * 0.055, dark);
            // Диск винта спереди
            draw_line(cx - sz * 0.14, cy - sz * 0.38, cx + sz * 0.14, cy - sz * 0.38, (sz * 0.05).max(1.2), Color::from_rgba(235, 240, 248, 220));
        }
    }
}

fn draw_bat_icon(kind: BattalionKind, cx: f32, cy: f32, sz: f32) {
    match kind {
        BattalionKind::Infantry => {
            // Стальная каска (пехота)
            let helmet = Color::from_rgba(118, 168, 108, 255);
            let rim = Color::from_rgba(168, 214, 152, 255);
            draw_circle(cx, cy - sz * 0.02, sz * 0.34, helmet);
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.02, sz * 0.68, sz * 0.20, helmet);
            draw_rectangle(cx - sz * 0.44, cy + sz * 0.14, sz * 0.88, sz * 0.09, rim);
            draw_line(cx - sz * 0.22, cy + sz * 0.22, cx, cy + sz * 0.36, (sz * 0.06).max(1.2), rim);
            draw_line(cx + sz * 0.22, cy + sz * 0.22, cx, cy + sz * 0.36, (sz * 0.06).max(1.2), rim);
        }
        BattalionKind::Cavalry => {
            // Кавалерийская сабля и подкова
            let gold_c = Color::from_rgba(235, 192, 82, 255);
            let blade = Color::from_rgba(210, 224, 240, 255);
            draw_line(cx - sz * 0.34, cy + sz * 0.28, cx + sz * 0.34, cy - sz * 0.30, (sz * 0.11).max(1.8), blade);
            draw_line(cx - sz * 0.32, cy + sz * 0.12, cx - sz * 0.12, cy + sz * 0.32, (sz * 0.10).max(1.6), gold_c);
            draw_circle_lines(cx + sz * 0.14, cy + sz * 0.16, sz * 0.18, (sz * 0.08).max(1.4), gold_c);
        }
        BattalionKind::Artillery => {
            draw_equip_icon(1, cx, cy, sz);
        }
        BattalionKind::ArmoredCar => {
            let hull = Color::from_rgba(155, 178, 198, 255);
            let dark = Color::from_rgba(28, 34, 42, 255);
            draw_rectangle(cx - sz * 0.40, cy - sz * 0.04, sz * 0.80, sz * 0.24, hull);
            draw_rectangle(cx - sz * 0.20, cy - sz * 0.24, sz * 0.38, sz * 0.20, hull);
            draw_line(cx + sz * 0.18, cy - sz * 0.14, cx + sz * 0.44, cy - sz * 0.14, (sz * 0.09).max(1.5), WHITE);
            draw_circle(cx - sz * 0.24, cy + sz * 0.24, sz * 0.12, dark);
            draw_circle(cx + sz * 0.24, cy + sz * 0.24, sz * 0.12, dark);
            draw_circle_lines(cx - sz * 0.24, cy + sz * 0.24, sz * 0.12, 1.5, hull);
            draw_circle_lines(cx + sz * 0.24, cy + sz * 0.24, sz * 0.12, 1.5, hull);
        }
    }
}

fn draw_sup_icon(kind: SupportKind, cx: f32, cy: f32, sz: f32) {
    match kind {
        SupportKind::Engineers => {
            let wood = Color::from_rgba(198, 134, 68, 255);
            let steel = Color::from_rgba(195, 206, 220, 255);
            draw_line(cx - sz * 0.32, cy + sz * 0.32, cx + sz * 0.10, cy - sz * 0.10, (sz * 0.10).max(1.6), wood);
            draw_rectangle(cx + sz * 0.04, cy - sz * 0.32, sz * 0.28, sz * 0.28, steel);
        }
        SupportKind::Recon => {
            let col = Color::from_rgba(120, 210, 245, 255);
            draw_circle_lines(cx - sz * 0.18, cy + sz * 0.04, sz * 0.18, (sz * 0.09).max(1.5), col);
            draw_circle_lines(cx + sz * 0.18, cy + sz * 0.04, sz * 0.18, (sz * 0.09).max(1.5), col);
            draw_line(cx - sz * 0.06, cy, cx + sz * 0.06, cy, (sz * 0.09).max(1.5), col);
        }
        SupportKind::FieldHospital => {
            let bg = Color::from_rgba(235, 240, 245, 255);
            let red_c = Color::from_rgba(225, 65, 65, 255);
            draw_rectangle(cx - sz * 0.32, cy - sz * 0.32, sz * 0.64, sz * 0.64, bg);
            draw_rectangle(cx - sz * 0.08, cy - sz * 0.22, sz * 0.16, sz * 0.44, red_c);
            draw_rectangle(cx - sz * 0.22, cy - sz * 0.08, sz * 0.44, sz * 0.16, red_c);
        }
        SupportKind::Logistics => {
            draw_equip_icon(2, cx, cy, sz);
        }
    }
}

const CMD_PORT_W: usize = 84;
const CMD_PORT_H: usize = 56;
const CMD_PORT_ASPECT: f32 = CMD_PORT_H as f32 / CMD_PORT_W as f32;

#[inline]
fn cmd_smooth(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn cmd_mul3(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

#[inline]
fn cmd_mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
fn cmd_hash(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32).wrapping_mul(374_761_393)
        ^ (iy as u32).wrapping_mul(668_265_263)
        ^ seed.wrapping_mul(1_442_695_041);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0x00ff_ffff) as f32 / 16_777_215.0
}

fn cmd_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = cmd_hash(ix, iy, seed);
    let b = cmd_hash(ix + 1, iy, seed);
    let c = cmd_hash(ix, iy + 1, seed);
    let d = cmd_hash(ix + 1, iy + 1, seed);
    a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy
}

fn cmd_head_hw(gy: f32, head_w: f32, jaw_w: f32) -> f32 {
    if gy < -0.14 {
        let t = ((gy + 0.62) / 0.48).clamp(0.0, 1.0);
        head_w * (0.72 + 0.28 * t.sqrt())
    } else {
        let t = ((gy + 0.14) / 0.44).clamp(0.0, 1.0);
        head_w * (1.0 - t * t * (1.0 - jaw_w))
    }
}

fn render_commander_portrait_texture(id: u32, is_marshal: bool, accent: [u8; 3]) -> Texture2D {
    let seed = id.wrapping_mul(2_654_435_761) ^ if is_marshal { 0x9e37_79b9 } else { 0x517c_c1b7 };
    let pick = |s: u32, n: usize| -> usize { ((seed.wrapping_add(s.wrapping_mul(7919)) >> 5) as usize) % n };

    let skins: [[f32; 3]; 4] = [
        [224.0, 186.0, 152.0],
        [214.0, 174.0, 138.0],
        [232.0, 196.0, 166.0],
        [204.0, 162.0, 126.0],
    ];
    let hairs: [[f32; 3]; 5] = [
        [52.0, 38.0, 28.0],
        [84.0, 58.0, 36.0],
        [106.0, 88.0, 72.0],
        [146.0, 144.0, 140.0],
        [182.0, 180.0, 174.0],
    ];
    let coats_gen: [[f32; 3]; 4] = [
        [56.0, 68.0, 56.0],
        [52.0, 62.0, 74.0],
        [68.0, 66.0, 50.0],
        [60.0, 58.0, 54.0],
    ];
    let coats_fm: [[f32; 3]; 3] = [
        [72.0, 60.0, 44.0],
        [56.0, 54.0, 62.0],
        [64.0, 64.0, 48.0],
    ];

    let skin = skins[pick(1, skins.len())];
    let hair = if is_marshal {
        hairs[2 + pick(2, 3)]
    } else {
        hairs[pick(2, hairs.len())]
    };
    let coat = if is_marshal {
        coats_fm[pick(3, coats_fm.len())]
    } else {
        coats_gen[pick(3, coats_gen.len())]
    };
    // 0: чисто выбрит, 1: тонкие усики, 2: пышные усы, 3: усы + эспаньолка, 4: полная борода, 5: бакенбарды
    let facial = if is_marshal { 2 + pick(4, 4) } else { pick(4, 5) };
    let head_w = 0.255 + (pick(5, 3) as f32) * 0.015;
    let jaw_w = 0.34 + (pick(6, 4) as f32) * 0.06;
    let monocle = is_marshal && pick(7, 3) == 0;

    let acc_f = [accent[0] as f32, accent[1] as f32, accent[2] as f32];
    let gold = [228.0, 188.0, 78.0];
    let gold_hi = [250.0, 224.0, 134.0];
    let silver = [212.0, 220.0, 228.0];
    let ep_col = if is_marshal { gold } else { cmd_mix3(silver, acc_f, 0.38) };
    let band_col = if is_marshal {
        [156.0, 38.0, 36.0]
    } else {
        cmd_mix3([44.0, 48.0, 52.0], acc_f, 0.55)
    };
    let bg_tint = if is_marshal {
        [62.0 + acc_f[0] * 0.08, 48.0 + acc_f[1] * 0.07, 30.0 + acc_f[2] * 0.05]
    } else {
        [30.0 + acc_f[0] * 0.14, 38.0 + acc_f[1] * 0.14, 46.0 + acc_f[2] * 0.14]
    };

    let mut img = Image::gen_image_color(CMD_PORT_W as u16, CMD_PORT_H as u16, Color::from_rgba(16, 18, 22, 255));
    let hair_dark = cmd_mul3(hair, 0.68);
    let cap_top_col = cmd_mul3(coat, 1.18);

    for py in 0..CMD_PORT_H {
        let ny = (py as f32 + 0.5) / CMD_PORT_H as f32 * 2.0 - 1.0;
        let gy = ny * CMD_PORT_ASPECT;
        for px in 0..CMD_PORT_W {
            let nx = (px as f32 + 0.5) / CMD_PORT_W as f32 * 2.0 - 1.0;
            let gx = nx;

            // 1. Студийный фон с мягкой подсветкой Рембрандта
            let fold = 0.5 + 0.5 * (gx * 6.5 + cmd_noise(gx * 2.8, gy * 1.6, seed) * 0.8).sin();
            let glow = (-((gx + 0.06).powi(2) / 0.58 + (gy + 0.16).powi(2) / 0.64)).exp();
            let rad = (gx * 0.88).hypot(gy * 0.95);
            let vig = 1.0 - 0.52 * cmd_smooth(0.45, 1.32, rad);
            let tex_n = (cmd_noise(px as f32 * 0.55, py as f32 * 0.42, seed + 11) - 0.5) * 0.07;
            let mut col = cmd_mul3(bg_tint, (0.72 + 0.24 * fold + 0.95 * glow + tex_n) * vig);

            // 2. Торс и плечи мундира
            let sh_top = 0.30 + 0.24 * gx.abs().powf(1.55);
            let a_torso = cmd_smooth(sh_top - 0.025, sh_top + 0.025, gy)
                * (1.0 - cmd_smooth(0.84, 0.94, gx.abs() - (gy - 0.36) * 0.42));
            if a_torso > 0.0 {
                let fabric = (cmd_noise(px as f32 * 0.52, py as f32 * 0.52, seed + 17) - 0.5) * 0.06;
                let tl = (0.76 + 0.30 * (0.26 - gx * 0.52) - 0.22 * cmd_smooth(0.48, 0.96, gx.abs()) + fabric)
                    .clamp(0.44, 1.22);
                let mut tc = cmd_mul3(coat, tl);

                // Портупея (диагональный ремень)
                let belt_d = ((gx + 0.08) + (gy - 0.48) * 0.72).abs();
                let a_belt = (1.0 - cmd_smooth(0.032, 0.048, belt_d)) * cmd_smooth(0.32, 0.38, gy);
                tc = cmd_mix3(tc, [74.0, 46.0, 26.0], a_belt * 0.92);

                // Центральный борт и латунные пуговицы
                if gx.abs() < 0.018 && gy > 0.34 {
                    tc = cmd_mul3(tc, 0.62);
                }
                for by in [0.43_f32, 0.56] {
                    let bd = gx.hypot(gy - by);
                    let a_bt = 1.0 - cmd_smooth(0.024, 0.036, bd);
                    if a_bt > 0.0 {
                        tc = cmd_mix3(tc, gold, a_bt);
                    }
                }

                // Эполеты / погоны
                for side in [-1.0_f32, 1.0] {
                    let dx = gx - side * 0.51;
                    let dy = gy - (0.37 + side * dx * 0.26);
                    let ep_w = if is_marshal { 0.21 } else { 0.17 };
                    let ep_h = if is_marshal { 0.072 } else { 0.056 };
                    let ed = (dx / ep_w).hypot(dy / ep_h);
                    let a_ep = 1.0 - cmd_smooth(0.80, 1.04, ed);
                    if a_ep > 0.0 {
                        let fringe = if is_marshal {
                            0.84 + 0.24 * (dx * 62.0).sin()
                        } else {
                            0.94 - dy * 2.0
                        };
                        tc = cmd_mix3(tc, cmd_mul3(ep_col, fringe), a_ep);
                        let inner_ep = 1.0 - cmd_smooth(0.55, 0.72, ed);
                        if !is_marshal {
                            tc = cmd_mix3(tc, cmd_mul3(band_col, 0.95), inner_ep * 0.48);
                        }
                    }
                }

                // Аксельбант фельдмаршала
                if is_marshal && gx < -0.05 && gx > -0.44 && gy > 0.38 && gy < 0.68 {
                    let loop_d = ((gx + 0.24) * 2.5).hypot((gy - 0.50) * 1.9) - 0.28;
                    let a_ag = 1.0 - cmd_smooth(0.012, 0.026, loop_d.abs());
                    let braid = 0.85 + 0.20 * ((gx + gy) * 70.0).sin();
                    tc = cmd_mix3(tc, cmd_mul3(gold_hi, braid), a_ag * 0.90);
                }

                // Орденская планка и медали на груди
                if (0.14..=0.40).contains(&gx) && (0.45..=0.52).contains(&gy) {
                    let rcols = [
                        [188.0, 48.0, 44.0],
                        [236.0, 232.0, 224.0],
                        [46.0, 96.0, 174.0],
                        [218.0, 176.0, 56.0],
                    ];
                    let ridx = (((gx - 0.14) * 30.0).floor() as i32).rem_euclid(4) as usize;
                    tc = cmd_mix3(tc, rcols[ridx], 0.94);
                }
                if is_marshal {
                    for mi in 0..2 {
                        let mx = if mi == 0 { 0.22 } else { 0.36 };
                        let my = 0.59;
                        let md = (gx - mx).hypot(gy - my);
                        let mang = (gy - my).atan2(gx - mx);
                        let sr = 0.044 + 0.014 * (mang * 8.0).cos();
                        let a_st = 1.0 - cmd_smooth(sr - 0.010, sr + 0.010, md);
                        if a_st > 0.0 {
                            tc = cmd_mix3(tc, silver, a_st * 0.95);
                            let mid_c = if mi == 0 { [190.0, 48.0, 44.0] } else { gold };
                            tc = cmd_mix3(tc, mid_c, 1.0 - cmd_smooth(0.016, 0.024, md));
                        }
                    }
                }

                col = cmd_mix3(col, tc, a_torso);
            }

            // 3. Шея и высокий стоячий воротник с петлицами
            let a_neck = (1.0 - cmd_smooth(0.11, 0.14, gx.abs()))
                * cmd_smooth(0.14, 0.18, gy)
                * (1.0 - cmd_smooth(0.32, 0.37, gy));
            if a_neck > 0.0 {
                let nl = 0.72 + 0.18 * (-gx * 2.2).clamp(-0.6, 0.6) - 0.22 * (1.0 - cmd_smooth(0.14, 0.26, gy));
                col = cmd_mix3(col, cmd_mul3(skin, nl), a_neck);
            }
            if (0.24..=0.39).contains(&gy) && gx.abs() < 0.22 {
                let a_col = (1.0 - cmd_smooth(0.16, 0.20, gx.abs()))
                    * cmd_smooth(0.24, 0.265, gy)
                    * (1.0 - cmd_smooth(0.36, 0.395, gy));
                let mut cc = cmd_mul3(coat, 0.90);
                // Цветные петлицы
                if gx.abs() > 0.055 && gx.abs() < 0.15 && (0.28..=0.34).contains(&gy) {
                    cc = cmd_mix3(cc, band_col, 0.92);
                    if is_marshal {
                        cc = cmd_mix3(cc, gold_hi, 0.45 * ((gx * 45.0).sin() * 0.5 + 0.5));
                    }
                }
                if (gy - 0.255).abs() < 0.015 {
                    cc = cmd_mix3(cc, if is_marshal { gold } else { band_col }, 0.90);
                }
                col = cmd_mix3(col, cc, a_col);
            }

            // 4. Уши
            for side in [-1.0_f32, 1.0] {
                let ear_x = cmd_head_hw(-0.08, head_w, jaw_w) * 0.96 * side;
                let de = ((gx - ear_x) / 0.055).hypot((gy + 0.06) / 0.095);
                let a_e = 1.0 - cmd_smooth(0.80, 1.06, de);
                if a_e > 0.0 {
                    col = cmd_mix3(col, cmd_mul3(skin, 0.72 - 0.10 * side), a_e);
                }
            }

            // 5. Голова и скульптурные черты лица
            let hw = cmd_head_hw(gy, head_w, jaw_w);
            let d_head = if (-0.48..=0.25).contains(&gy) { gx.abs() - hw } else { 1.0 };
            let a_head = 1.0 - cmd_smooth(-0.018, 0.018, d_head);
            if a_head > 0.0 {
                let nx_s = (gx / hw.max(0.05)).clamp(-1.0, 1.0);
                let ny_s = ((gy + 0.08) / 0.36).clamp(-1.0, 1.0);
                let nz_s = (1.0 - 0.68 * nx_s * nx_s - 0.52 * ny_s * ny_s).max(0.02).sqrt();
                let ndotl = (-0.40 * nx_s - 0.30 * ny_s + 0.86 * nz_s).clamp(0.16, 1.15);
                let mut sc = cmd_mul3(skin, 0.56 + 0.48 * ndotl);

                // Тень от козырька фуражки на лбу
                let brim_sh = 1.0 - 0.34 * (1.0 - cmd_smooth(-0.22, -0.09, gy));
                sc = cmd_mul3(sc, brim_sh);

                // Скулы и лёгкий румянец
                let ch_d = (gx + 0.13).hypot(gy - 0.02).min((gx - 0.13).hypot(gy - 0.02));
                sc = cmd_mix3(sc, [214.0, 118.0, 102.0], (-ch_d * ch_d / 0.018).exp() * 0.12);

                // Нос
                if (-0.12..=0.05).contains(&gy) {
                    let nr = (-((gx + 0.012) / 0.026).powi(2)).exp() * (-((gy + 0.04) / 0.085).powi(2)).exp();
                    let nsh = (-((gx - 0.032) / 0.032).powi(2)).exp() * (-((gy + 0.02) / 0.08).powi(2)).exp();
                    sc = cmd_mix3(sc, cmd_mul3(skin, 1.14), nr * 0.42);
                    sc = cmd_mul3(sc, 1.0 - nsh * 0.24);
                }
                let un_d = (gx / 0.058).hypot((gy - 0.045) / 0.022);
                sc = cmd_mul3(sc, 1.0 - 0.28 * (-un_d * un_d * 2.0).exp());

                // Глаза с бликом и веками
                for side in [-1.0_f32, 1.0] {
                    let ex = gx - side * 0.112;
                    let ey = gy + 0.092;
                    let almond = ex.abs() / 0.062;
                    if almond < 1.12 {
                        let lid_h = 0.027 * (1.0 - almond.min(1.0).powi(2)).max(0.0).sqrt();
                        if lid_h > 0.002 && ey.abs() < lid_h + 0.018 {
                            let a_scl = (1.0 - cmd_smooth(lid_h * 0.72, lid_h * 1.06, ey.abs()))
                                * (1.0 - cmd_smooth(0.84, 1.05, almond));
                            let mut ec = [234.0, 228.0, 220.0];
                            let di = (ex / 0.024).hypot(ey / 0.024);
                            ec = cmd_mix3(ec, [68.0, 88.0, 108.0], 1.0 - cmd_smooth(0.75, 1.05, di));
                            ec = cmd_mix3(ec, [18.0, 18.0, 22.0], 1.0 - cmd_smooth(0.32, 0.50, di));
                            let gl = ((ex + 0.009) / 0.008).hypot((ey + 0.009) / 0.008);
                            ec = cmd_mix3(ec, [255.0, 252.0, 240.0], 1.0 - cmd_smooth(0.45, 1.05, gl));
                            sc = cmd_mix3(sc, ec, a_scl);
                            let ul_d = (ey + lid_h * 0.88).abs();
                            let a_ul = (1.0 - cmd_smooth(0.004, 0.012, ul_d))
                                * (1.0 - cmd_smooth(0.82, 1.08, almond));
                            sc = cmd_mix3(sc, [40.0, 28.0, 22.0], a_ul * 0.86);
                        }
                    }
                    // Брови
                    let bx = (gx - side * 0.112) * side;
                    if (-0.072..=0.076).contains(&bx) {
                        let arc_y = -0.155 + 0.016 * (bx * 12.0).powi(2) + 0.008 * bx;
                        let a_br = 1.0 - cmd_smooth(0.010, 0.024, (gy - arc_y).abs());
                        sc = cmd_mix3(sc, hair_dark, a_br * 0.86);
                    }
                }

                // Губы
                let mx_r = gx.abs() / 0.082;
                if mx_r < 1.08 && (0.08..=0.19).contains(&gy) {
                    let pt_d = (gy - (0.125 + 0.008 * mx_r * mx_r)).abs();
                    let a_lip = (1.0 - cmd_smooth(0.014, 0.032, pt_d)) * (1.0 - cmd_smooth(0.75, 1.02, mx_r));
                    sc = cmd_mix3(sc, [154.0, 92.0, 84.0], a_lip * 0.56);
                    let a_pt = (1.0 - cmd_smooth(0.004, 0.011, pt_d)) * (1.0 - cmd_smooth(0.78, 1.02, mx_r));
                    sc = cmd_mix3(sc, [66.0, 36.0, 32.0], a_pt * 0.78);
                }

                // Усы и бороды
                if facial != 0 {
                    let sn = cmd_noise(gx * 34.0, gy * 20.0, seed + 33);
                    let fc = cmd_mul3(hair, 0.72 + 0.44 * sn);
                    if facial == 4 && gy >= 0.06 {
                        let jaw_e = cmd_smooth(0.07, 0.16, gy)
                            * (1.0 - cmd_smooth(hw * 0.68, hw * 1.02, gx.abs() - 0.02));
                        sc = cmd_mix3(sc, fc, jaw_e * (0.78 + 0.22 * sn));
                    } else if facial == 3 {
                        let gd = (gx / 0.085).hypot((gy - 0.195) / 0.068);
                        sc = cmd_mix3(sc, fc, (1.0 - cmd_smooth(0.50, 1.04, gd)) * 0.90);
                    } else if facial == 5 {
                        for side in [-1.0_f32, 1.0] {
                            let md = ((gx - side * 0.195) / 0.105).hypot((gy - 0.09) / 0.13);
                            sc = cmd_mix3(sc, fc, (1.0 - cmd_smooth(0.52, 1.06, md)) * 0.92);
                        }
                    }
                    let mx_n = gx.abs();
                    let (my_c, mt_t, lim) = match facial {
                        1 => (0.092 + 0.016 * (mx_n / 0.13).powf(1.4), 0.018, 0.12),
                        2 => (0.088 + 0.036 * (mx_n / 0.16).powf(1.6), 0.034, 0.18),
                        _ => (0.086 + 0.028 * (mx_n / 0.15).powf(1.5), 0.028, 0.16),
                    };
                    if mx_n < lim + 0.02 {
                        let a_m = (1.0 - cmd_smooth(mt_t * 0.42, mt_t * 1.24, (gy - my_c).abs()))
                            * (1.0 - cmd_smooth(lim - 0.04, lim, mx_n));
                        sc = cmd_mix3(sc, fc, a_m * 0.94);
                    }
                }

                // Монокль для части фельдмаршалов
                if monocle {
                    let md = ((gx - 0.112) / 0.068).hypot((gy + 0.092) / 0.056);
                    let a_r = 1.0 - cmd_smooth(0.06, 0.16, (md - 1.0).abs());
                    sc = cmd_mix3(sc, gold_hi, a_r * 0.90);
                    let a_g = 1.0 - cmd_smooth(0.84, 1.0, md);
                    sc = cmd_mix3(sc, [210.0, 232.0, 245.0], a_g * 0.22);
                }

                // Виски / волосы по бокам под фуражкой
                if (-0.22..=-0.03).contains(&gy) && gx.abs() > hw * 0.72 {
                    let a_hr = 1.0 - cmd_smooth(hw * 0.74, hw * 0.88, -gx.abs());
                    sc = cmd_mix3(sc, hair_dark, a_hr * 0.72);
                }

                col = cmd_mix3(col, sc, a_head);
            }

            // 6. Офицерская фуражка с объёмной тульей, околышем, кокардой и дубовым шитьём
            let crown_hw = 0.36 + 0.06 * cmd_smooth(-0.56, -0.34, -gy);
            if (-0.64..=-0.28).contains(&gy) {
                let d_cr = (gx / crown_hw).hypot((gy + 0.44) / 0.18);
                let a_cr = 1.0 - cmd_smooth(0.86, 1.03, d_cr);
                if a_cr > 0.0 {
                    let cl = 0.74 + 0.34 * (0.28 - gx * 0.72) - 0.18 * cmd_smooth(-0.56, -0.36, -gy);
                    col = cmd_mix3(col, cmd_mul3(cap_top_col, cl), a_cr);
                }
            }
            // Цветной околыш фуражки
            if (-0.34..=-0.22).contains(&gy) && gx.abs() < 0.31 {
                let a_bd = (1.0 - cmd_smooth(0.255, 0.295, gx.abs()))
                    * cmd_smooth(-0.34, -0.32, gy)
                    * (1.0 - cmd_smooth(-0.245, -0.22, gy));
                if a_bd > 0.0 {
                    let bl = 0.78 + 0.28 * (0.24 - gx * 0.85);
                    col = cmd_mix3(col, cmd_mul3(band_col, bl), a_bd);
                    if (gy + 0.248).abs() < 0.015 {
                        let str_c = if is_marshal { gold_hi } else { [34.0, 32.0, 30.0] };
                        col = cmd_mix3(col, str_c, 0.92);
                    }
                    let cd = (gx / 0.042).hypot((gy + 0.305) / 0.052);
                    if cd < 1.15 {
                        col = cmd_mix3(col, gold_hi, 1.0 - cmd_smooth(0.70, 1.05, cd));
                        let dot_c = if is_marshal { [186.0, 46.0, 44.0] } else { [38.0, 62.0, 96.0] };
                        col = cmd_mix3(col, dot_c, 1.0 - cmd_smooth(0.32, 0.50, cd));
                    }
                }
            }
            // Глянцевый козырёк с дубовыми листьями для фельдмаршала
            let vis_y = -0.215 + 0.068 * (gx / 0.30).powi(2);
            let vis_h = 0.046 * (1.0 - (gx / 0.31).powi(2)).max(0.0);
            if gx.abs() < 0.32 && (gy - vis_y).abs() < vis_h + 0.016 {
                let a_v = (1.0 - cmd_smooth(vis_h - 0.008, vis_h + 0.014, (gy - vis_y).abs()))
                    * (1.0 - cmd_smooth(0.26, 0.315, gx.abs()));
                if a_v > 0.0 {
                    let gloss = 0.65 + 0.55 * (-((gx + 0.08) / 0.14).powi(2)).exp();
                    let mut vc = cmd_mul3([28.0, 30.0, 34.0], gloss);
                    if is_marshal && gx.abs() > 0.06 {
                        let leaf = ((gx * 42.0).sin() * 0.5 + 0.5) * cmd_smooth(0.06, 0.16, gx.abs());
                        vc = cmd_mix3(vc, gold_hi, leaf * 0.68);
                    }
                    col = cmd_mix3(col, vc, a_v);
                }
            }

            let edge_v = (1.0 - 0.22 * cmd_smooth(0.80, 1.24, nx.abs().max(ny.abs()))).clamp(0.68, 1.0);
            img.set_pixel(
                px as u32,
                py as u32,
                Color::from_rgba(
                    (col[0] * edge_v).clamp(0.0, 255.0) as u8,
                    (col[1] * edge_v).clamp(0.0, 255.0) as u8,
                    (col[2] * edge_v).clamp(0.0, 255.0) as u8,
                    255,
                ),
            );
        }
    }

    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

fn draw_star5(cx: f32, cy: f32, r_out: f32, col: Color) {
    let r_in = r_out * 0.42;
    let center = vec2(cx, cy);
    for i in 0..5 {
        let a0 = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / 5.0;
        let a_l = a0 - std::f32::consts::PI / 5.0;
        let a_r = a0 + std::f32::consts::PI / 5.0;
        let p_tip = vec2(cx + a0.cos() * r_out, cy + a0.sin() * r_out);
        let p_l = vec2(cx + a_l.cos() * r_in, cy + a_l.sin() * r_in);
        let p_r = vec2(cx + a_r.cos() * r_in, cy + a_r.sin() * r_in);
        draw_triangle(center, p_l, p_tip, col);
        draw_triangle(center, p_tip, p_r, col);
    }
}

fn draw_commander_portrait(
    portraits: &mut PortraitStore,
    id: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    accent: [u8; 3],
    is_marshal: bool,
    skill: u8,
) {
    let tex = portraits.get_or_render_commander(id, is_marshal, accent);
    draw_rectangle(x, y, w, h, Color::from_rgba(16, 18, 22, 255));
    draw_texture_ex(
        tex,
        x,
        y,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        },
    );
    // Мягкая внутренняя тень внизу под полосу счётчика
    draw_rectangle(x, y + h - 4.0, w, 4.0, Color::from_rgba(0, 0, 0, 95));
    // Настоящие пятиконечные звёзды навыка (масштабируются от ширины карточки)
    let stars = (skill as usize).min(5);
    let r = w * 0.062;
    let step = r * 2.02;
    for i in 0..stars {
        let sx = x + r * 1.35 + i as f32 * step;
        let sy = y + r * 1.35;
        draw_star5(sx + r * 0.16, sy + r * 0.18, r, Color::from_rgba(0, 0, 0, 180));
        draw_star5(sx, sy, r, if is_marshal { GOLD } else { Color::from_rgba(246, 212, 92, 255) });
    }
}

fn format_manpower_hoi4(mp_k: f32) -> String {
    if mp_k >= 1000.0 {
        format!("{:.2}M", mp_k / 1000.0)
    } else {
        format!("{:.0}K", mp_k)
    }
}

fn draw_topbar_icon(kind: u8, cx: f32, cy: f32, sz: f32) {
    match kind {
        0 => {
            // Полит. власть (колонна / капитолий)
            let col = Color::from_rgba(222, 186, 98, 255);
            draw_triangle(
                vec2(cx, cy - sz * 0.44),
                vec2(cx - sz * 0.44, cy - sz * 0.14),
                vec2(cx + sz * 0.44, cy - sz * 0.14),
                col,
            );
            for i in -1..=1 {
                draw_rectangle(cx + i as f32 * sz * 0.24 - sz * 0.06, cy - sz * 0.10, sz * 0.12, sz * 0.40, col);
            }
            draw_rectangle(cx - sz * 0.44, cy + sz * 0.30, sz * 0.88, sz * 0.12, col);
        }
        1 => {
            // Стабильность (весы)
            let col = Color::from_rgba(148, 198, 232, 255);
            draw_line(cx, cy - sz * 0.38, cx, cy + sz * 0.36, (sz * 0.10).max(1.5), col);
            draw_line(cx - sz * 0.40, cy - sz * 0.18, cx + sz * 0.40, cy - sz * 0.18, (sz * 0.10).max(1.5), col);
            draw_rectangle(cx - sz * 0.44, cy + sz * 0.02, sz * 0.24, sz * 0.12, col);
            draw_rectangle(cx + sz * 0.20, cy + sz * 0.02, sz * 0.24, sz * 0.12, col);
            draw_rectangle(cx - sz * 0.26, cy + sz * 0.32, sz * 0.52, sz * 0.10, col);
        }
        2 => {
            // Поддержка войны (щит + пламя/меч)
            let col = Color::from_rgba(235, 162, 72, 255);
            let red = Color::from_rgba(218, 86, 68, 255);
            draw_triangle(
                vec2(cx, cy - sz * 0.44),
                vec2(cx - sz * 0.34, cy + sz * 0.16),
                vec2(cx + sz * 0.34, cy + sz * 0.16),
                red,
            );
            draw_circle(cx, cy + sz * 0.14, sz * 0.28, col);
            draw_circle(cx, cy + sz * 0.18, sz * 0.14, Color::from_rgba(255, 224, 128, 255));
        }
        3 => {
            // Людские ресурсы (солдаты)
            let col = Color::from_rgba(218, 206, 178, 255);
            draw_circle(cx - sz * 0.14, cy - sz * 0.22, sz * 0.15, col);
            draw_rectangle(cx - sz * 0.32, cy - sz * 0.04, sz * 0.36, sz * 0.42, col);
            draw_circle(cx + sz * 0.20, cy - sz * 0.16, sz * 0.12, Color::from_rgba(165, 155, 134, 255));
            draw_rectangle(cx + sz * 0.06, cy + sz * 0.02, sz * 0.28, sz * 0.36, Color::from_rgba(165, 155, 134, 255));
        }
        4 => {
            // Фабрики
            draw_build_icon(BuildKind::CivFactory, cx, cy, sz);
        }
        5 => {
            // Флот / корабли
            let col = Color::from_rgba(92, 214, 222, 255);
            draw_rectangle(cx - sz * 0.40, cy + sz * 0.06, sz * 0.80, sz * 0.22, col);
            draw_rectangle(cx - sz * 0.18, cy - sz * 0.22, sz * 0.36, sz * 0.28, Color::from_rgba(164, 232, 238, 255));
            draw_line(cx - sz * 0.44, cy + sz * 0.34, cx + sz * 0.44, cy + sz * 0.34, 1.5, Color::from_rgba(68, 152, 214, 220));
        }
        _ => {
            // Опыт армии (золотая звезда)
            let col = Color::from_rgba(132, 234, 138, 255);
            draw_triangle(
                vec2(cx, cy - sz * 0.44),
                vec2(cx - sz * 0.32, cy + sz * 0.34),
                vec2(cx + sz * 0.32, cy + sz * 0.34),
                col,
            );
            draw_triangle(
                vec2(cx, cy + sz * 0.42),
                vec2(cx - sz * 0.38, cy - sz * 0.12),
                vec2(cx + sz * 0.38, cy - sz * 0.12),
                col,
            );
        }
    }
}

fn draw_hoi4_pill(x: f32, y: f32, w: f32, h: f32, icon_kind: u8, val: &str, val_col: Color, s: f32, font: Option<&Font>) {
    draw_rectangle(x, y, w, h, Color::from_rgba(14, 17, 22, 245));
    draw_rectangle(x, y, w, 2.0 * s, Color::from_rgba(32, 38, 46, 255));
    draw_rectangle_lines(x, y, w, h, 1.0 * s, Color::from_rgba(78, 86, 98, 230));
    draw_topbar_icon(icon_kind, x + 11.0 * s, y + h * 0.5, 14.0 * s);
    draw_txt(val, x + 22.0 * s, y + h * 0.72, 12.0 * s, val_col, font);
}

// ===== ПРОЦЕДУРНЫЕ ЖИВОПИСНЫЕ ПОРТРЕТЫ ЛИДЕРОВ 1910 (БЕЗ ВНЕШНИХ PNG) =====
// Каждый портрет один раз рендерится в Image 128×156 (мягкие SDF-градиенты, светотень
// Рембрандта, живая причёска по контуру черепа без «шлема», фактура холста) и кэшируется
// в PortraitStore — 1 draw_texture_ex на карточку и нулевой риск потери файлов в сборке.
const PORT_W: usize = 128;
const PORT_H: usize = 156;
const PORT_ASPECT: f32 = 1.21875; // 156.0 / 128.0

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeaderOutfit {
    Military,
    Republican,
    QingRobe,
    RoyalGown,
    AbyssinianCloak,
    OmaniBisht,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LeaderHeadgear {
    None,
    Fez,
    KarakulCap,
    NepaliCrown,
    Headwrap,
    MassarTurban,
    QingQueue,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FacialHair {
    None,
    ThinMustache,
    ClassicMustache,
    DroopingMustache,
    HandlebarUp,
    Walrus,
    MustacheGoatee,
    RoyalBeard,
    MuttonChops,
}

#[derive(Clone, Copy)]
struct LeaderStyle {
    outfit: LeaderOutfit,
    headgear: LeaderHeadgear,
    facial: FacialHair,
    skin: [f32; 3],
    hair: [f32; 3],
    iris: [f32; 3],
    coat: [f32; 3],
    collar_trim: [f32; 3],
    sash: Option<[f32; 3]>,
    sash2: Option<[f32; 3]>,
    sash3: Option<[f32; 3]>,
    receding: f32,
    head_w: f32,
    jaw_w: f32,
    age: f32,
    brow_thick: f32,
    part_x: f32,
    glasses: bool,
    female: bool,
    lapel_pin: Option<[f32; 3]>,
    aiguillette: bool,
    ribbons: bool,
    medal_stars: u8,
    seed: i32,
}

fn leader_style_for(tag: &str, country_col: [u8; 3]) -> LeaderStyle {
    let muted_coat = [
        country_col[0] as f32 * 0.36 + 22.0,
        country_col[1] as f32 * 0.36 + 22.0,
        country_col[2] as f32 * 0.36 + 26.0,
    ];
    let c_sash = [
        country_col[0] as f32 * 0.86 + 14.0,
        country_col[1] as f32 * 0.86 + 10.0,
        country_col[2] as f32 * 0.86 + 10.0,
    ];
    let gold = [218.0, 180.0, 74.0];
    let white_skin = [226.0, 186.0, 152.0];
    let olive_skin = [214.0, 174.0, 138.0];
    let tanned_skin = [204.0, 160.0, 122.0];
    let afro_brz = [168.0, 122.0, 88.0];
    let dark_skin = [132.0, 90.0, 62.0];
    let east_asian = [224.0, 186.0, 146.0];
    let black_coat = [30.0, 32.0, 38.0];
    let navy = [32.0, 42.0, 66.0];

    let mut st = LeaderStyle {
        outfit: LeaderOutfit::Military,
        headgear: LeaderHeadgear::None,
        facial: FacialHair::ClassicMustache,
        skin: white_skin,
        hair: [78.0, 56.0, 40.0],
        iris: [76.0, 94.0, 114.0],
        coat: muted_coat,
        collar_trim: gold,
        sash: Some(c_sash),
        sash2: None,
        sash3: None,
        receding: 0.15,
        head_w: 0.41,
        jaw_w: 0.84,
        age: 0.35,
        brow_thick: 1.0,
        part_x: -0.11,
        glasses: false,
        female: false,
        lapel_pin: None,
        aiguillette: false,
        ribbons: true,
        medal_stars: 1,
        seed: 7,
    };

    match tag {
        "РУС" | "RUS" => {
            // Николай II
            st.facial = FacialHair::RoyalBeard;
            st.skin = [226.0, 188.0, 156.0];
            st.hair = [96.0, 66.0, 44.0];
            st.iris = [86.0, 112.0, 124.0];
            st.coat = [56.0, 70.0, 50.0];
            st.collar_trim = [208.0, 174.0, 82.0];
            st.sash = None;
            st.receding = 0.08;
            st.head_w = 0.39;
            st.jaw_w = 0.78;
            st.age = 0.25;
            st.part_x = -0.14;
            st.medal_stars = 1;
            st.seed = 11;
        }
        "ГЕР" | "GER" => {
            // Вильгельм II
            st.facial = FacialHair::HandlebarUp;
            st.skin = [222.0, 182.0, 148.0];
            st.hair = [118.0, 102.0, 84.0];
            st.iris = [84.0, 110.0, 134.0];
            st.coat = [92.0, 100.0, 96.0];
            st.collar_trim = [184.0, 48.0, 44.0];
            st.sash = None;
            st.receding = 0.18;
            st.head_w = 0.405;
            st.jaw_w = 0.84;
            st.age = 0.45;
            st.part_x = 0.12;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 19;
        }
        "АВВ" | "АВГ" | "AUH" => {
            // Франц Иосиф I
            st.facial = FacialHair::MuttonChops;
            st.skin = [222.0, 182.0, 148.0];
            st.hair = [224.0, 222.0, 214.0];
            st.iris = [92.0, 116.0, 134.0];
            st.coat = [218.0, 216.0, 206.0];
            st.collar_trim = [196.0, 158.0, 62.0];
            st.sash = Some([178.0, 44.0, 42.0]);
            st.receding = 0.88;
            st.head_w = 0.40;
            st.jaw_w = 0.86;
            st.age = 0.92;
            st.brow_thick = 1.25;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 23;
        }
        "ФРА" | "FRA" => {
            // Арман Фальер
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::MustacheGoatee;
            st.skin = [224.0, 182.0, 148.0];
            st.hair = [174.0, 170.0, 162.0];
            st.iris = [86.0, 74.0, 58.0];
            st.coat = black_coat;
            st.sash = None;
            st.lapel_pin = Some([192.0, 38.0, 36.0]);
            st.receding = 0.16;
            st.head_w = 0.44;
            st.jaw_w = 0.90;
            st.age = 0.68;
            st.part_x = 0.15;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 29;
        }
        "БРИ" | "ВБР" | "GBR" => {
            // Георг V
            st.facial = FacialHair::RoyalBeard;
            st.skin = [222.0, 184.0, 152.0];
            st.hair = [94.0, 72.0, 52.0];
            st.iris = [88.0, 114.0, 132.0];
            st.coat = [24.0, 34.0, 58.0];
            st.collar_trim = gold;
            st.sash = Some([48.0, 96.0, 166.0]);
            st.receding = 0.12;
            st.head_w = 0.395;
            st.jaw_w = 0.80;
            st.age = 0.35;
            st.part_x = 0.04;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 31;
        }
        "ОСМ" | "OTT" => {
            // Мехмед V
            st.headgear = LeaderHeadgear::Fez;
            st.facial = FacialHair::RoyalBeard;
            st.skin = olive_skin;
            st.hair = [184.0, 180.0, 172.0];
            st.iris = [78.0, 62.0, 44.0];
            st.coat = [30.0, 42.0, 66.0];
            st.sash = Some([178.0, 46.0, 50.0]);
            st.head_w = 0.44;
            st.jaw_w = 0.92;
            st.age = 0.72;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 37;
        }
        "ИТА" | "ITA" => {
            // Виктор Эммануил III
            st.facial = FacialHair::DroopingMustache;
            st.skin = [218.0, 176.0, 140.0];
            st.hair = [58.0, 44.0, 34.0];
            st.iris = [76.0, 66.0, 50.0];
            st.coat = [62.0, 76.0, 86.0];
            st.sash = Some([46.0, 132.0, 68.0]);
            st.sash2 = Some([232.0, 232.0, 224.0]);
            st.sash3 = Some([182.0, 44.0, 40.0]);
            st.receding = 0.25;
            st.head_w = 0.39;
            st.jaw_w = 0.80;
            st.age = 0.38;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 41;
        }
        "США" | "USA" => {
            // Уильям Говард Тафт
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = [232.0, 190.0, 158.0];
            st.hair = [122.0, 102.0, 84.0];
            st.iris = [86.0, 112.0, 128.0];
            st.coat = [26.0, 28.0, 34.0];
            st.sash = None;
            st.receding = 0.22;
            st.head_w = 0.46;
            st.jaw_w = 0.94;
            st.age = 0.55;
            st.part_x = 0.0;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 43;
        }
        "ЯПО" | "JAP" => {
            // Император Мэйдзи
            st.facial = FacialHair::RoyalBeard;
            st.skin = east_asian;
            st.hair = [38.0, 36.0, 36.0];
            st.iris = [44.0, 34.0, 26.0];
            st.coat = [26.0, 34.0, 52.0];
            st.sash = Some([188.0, 46.0, 42.0]);
            st.sash2 = Some([232.0, 228.0, 218.0]);
            st.receding = 0.08;
            st.head_w = 0.425;
            st.jaw_w = 0.88;
            st.age = 0.58;
            st.brow_thick = 1.25;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 47;
        }
        "ЦИН" | "КИТ" | "CHI" => {
            // Принц-регент Цзайфэн (Империя Цин)
            st.outfit = LeaderOutfit::QingRobe;
            st.headgear = LeaderHeadgear::QingQueue;
            st.facial = FacialHair::ThinMustache;
            st.skin = [228.0, 192.0, 152.0];
            st.hair = [26.0, 24.0, 24.0];
            st.iris = [40.0, 30.0, 24.0];
            st.coat = [28.0, 40.0, 74.0];
            st.collar_trim = [214.0, 174.0, 68.0];
            st.sash = None;
            st.head_w = 0.385;
            st.jaw_w = 0.74;
            st.age = 0.05;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 53;
        }
        "ИСП" | "SPA" => {
            // Альфонсо XIII
            st.facial = FacialHair::ThinMustache;
            st.skin = [224.0, 182.0, 148.0];
            st.hair = [62.0, 42.0, 28.0];
            st.iris = [80.0, 58.0, 40.0];
            st.coat = [28.0, 42.0, 68.0];
            st.collar_trim = [194.0, 46.0, 44.0];
            st.sash = Some([86.0, 146.0, 206.0]);
            st.sash2 = Some([232.0, 232.0, 226.0]);
            st.head_w = 0.375;
            st.jaw_w = 0.74;
            st.age = 0.08;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 59;
        }
        "ПОР" | "POR" => {
            // Мануэл II
            st.facial = FacialHair::ThinMustache;
            st.skin = [228.0, 188.0, 156.0];
            st.hair = [66.0, 48.0, 34.0];
            st.iris = [72.0, 52.0, 36.0];
            st.coat = navy;
            st.sash = Some([174.0, 44.0, 44.0]);
            st.sash2 = Some([216.0, 180.0, 74.0]);
            st.head_w = 0.385;
            st.jaw_w = 0.78;
            st.age = 0.0;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 61;
        }
        "БЕЛ" | "BEL" => {
            // Альберт I
            st.facial = FacialHair::None;
            st.skin = [228.0, 188.0, 154.0];
            st.hair = [126.0, 96.0, 64.0];
            st.iris = [92.0, 122.0, 140.0];
            st.coat = [28.0, 40.0, 64.0];
            st.sash = Some([176.0, 42.0, 44.0]);
            st.head_w = 0.39;
            st.jaw_w = 0.79;
            st.age = 0.16;
            st.aiguillette = true;
            st.medal_stars = 1;
            st.seed = 67;
        }
        "НИД" | "HOL" => {
            // Королева Вильгельмина
            st.outfit = LeaderOutfit::RoyalGown;
            st.facial = FacialHair::None;
            st.female = true;
            st.skin = [234.0, 198.0, 172.0];
            st.hair = [104.0, 70.0, 44.0];
            st.iris = [94.0, 122.0, 134.0];
            st.coat = [232.0, 224.0, 206.0];
            st.sash = Some([222.0, 126.0, 38.0]);
            st.sash2 = Some([48.0, 92.0, 168.0]);
            st.head_w = 0.38;
            st.jaw_w = 0.72;
            st.age = 0.10;
            st.brow_thick = 0.72;
            st.ribbons = false;
            st.medal_stars = 1;
            st.seed = 71;
        }
        "ШВЕ" | "SWE" => {
            // Густав V
            st.facial = FacialHair::ClassicMustache;
            st.glasses = true;
            st.skin = [224.0, 188.0, 156.0];
            st.hair = [94.0, 88.0, 80.0];
            st.iris = [90.0, 114.0, 128.0];
            st.coat = navy;
            st.sash = Some([138.0, 182.0, 214.0]);
            st.head_w = 0.375;
            st.jaw_w = 0.76;
            st.age = 0.48;
            st.part_x = 0.12;
            st.aiguillette = true;
            st.medal_stars = 1;
            st.seed = 73;
        }
        "НОР" => {
            // Хокон VII
            st.facial = FacialHair::ClassicMustache;
            st.skin = [226.0, 188.0, 156.0];
            st.hair = [110.0, 86.0, 62.0];
            st.iris = [92.0, 122.0, 140.0];
            st.coat = [26.0, 38.0, 60.0];
            st.sash = Some([178.0, 48.0, 52.0]);
            st.sash2 = Some([228.0, 228.0, 224.0]);
            st.head_w = 0.38;
            st.jaw_w = 0.76;
            st.age = 0.28;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 79;
        }
        "ДАН" => {
            // Фредерик VIII
            st.facial = FacialHair::Walrus;
            st.skin = [224.0, 184.0, 152.0];
            st.hair = [196.0, 192.0, 184.0];
            st.iris = [92.0, 118.0, 134.0];
            st.coat = [26.0, 38.0, 62.0];
            st.sash = Some([224.0, 226.0, 228.0]);
            st.sash2 = Some([64.0, 116.0, 178.0]);
            st.receding = 0.65;
            st.age = 0.78;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 83;
        }
        "СЕР" | "SER" => {
            // Пётр I Карагеоргиевич
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [192.0, 190.0, 184.0];
            st.iris = [86.0, 74.0, 58.0];
            st.coat = [68.0, 76.0, 60.0];
            st.collar_trim = [184.0, 52.0, 48.0];
            st.sash = None;
            st.receding = 0.50;
            st.age = 0.74;
            st.medal_stars = 1;
            st.seed = 89;
        }
        "БЛГ" | "BUL" => {
            // Фердинанд I
            st.facial = FacialHair::MustacheGoatee;
            st.skin = [224.0, 184.0, 150.0];
            st.hair = [126.0, 102.0, 78.0];
            st.iris = [88.0, 112.0, 128.0];
            st.coat = [34.0, 62.0, 46.0];
            st.collar_trim = [178.0, 46.0, 44.0];
            st.sash = Some([178.0, 46.0, 46.0]);
            st.receding = 0.48;
            st.age = 0.52;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 97;
        }
        "РУМ" | "ROM" => {
            // Кароль I
            st.facial = FacialHair::RoyalBeard;
            st.skin = [222.0, 182.0, 148.0];
            st.hair = [212.0, 210.0, 204.0];
            st.iris = [84.0, 102.0, 114.0];
            st.coat = navy;
            st.sash = Some([48.0, 96.0, 166.0]);
            st.receding = 0.30;
            st.age = 0.78;
            st.aiguillette = true;
            st.medal_stars = 1;
            st.seed = 101;
        }
        "ГРЕ" | "GRE" => {
            // Георг I
            st.facial = FacialHair::Walrus;
            st.skin = [222.0, 182.0, 148.0];
            st.hair = [182.0, 178.0, 170.0];
            st.iris = [88.0, 114.0, 132.0];
            st.coat = navy;
            st.sash = Some([108.0, 162.0, 212.0]);
            st.receding = 0.62;
            st.age = 0.70;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 103;
        }
        "ЧРН" => {
            // Никола I (Черногория)
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [208.0, 204.0, 198.0];
            st.iris = [76.0, 62.0, 48.0];
            st.coat = [148.0, 38.0, 40.0];
            st.collar_trim = gold;
            st.sash = Some([228.0, 226.0, 218.0]);
            st.receding = 0.14;
            st.age = 0.74;
            st.brow_thick = 1.3;
            st.medal_stars = 2;
            st.seed = 107;
        }
        "ПЕР" => {
            // Али Реза-хан Азад аль-Мольк (Персия)
            st.headgear = LeaderHeadgear::KarakulCap;
            st.facial = FacialHair::RoyalBeard;
            st.skin = tanned_skin;
            st.hair = [212.0, 208.0, 200.0];
            st.iris = [62.0, 46.0, 32.0];
            st.coat = [28.0, 40.0, 66.0];
            st.sash = Some([172.0, 46.0, 52.0]);
            st.age = 0.78;
            st.medal_stars = 2;
            st.seed = 109;
        }
        "АФГ" => {
            // Эмир Хабибулла-хан
            st.headgear = LeaderHeadgear::KarakulCap;
            st.facial = FacialHair::RoyalBeard;
            st.skin = tanned_skin;
            st.hair = [34.0, 28.0, 26.0];
            st.iris = [58.0, 42.0, 28.0];
            st.coat = [36.0, 48.0, 52.0];
            st.sash = None;
            st.age = 0.30;
            st.brow_thick = 1.25;
            st.aiguillette = true;
            st.medal_stars = 1;
            st.seed = 113;
        }
        "ЭФИ" => {
            // Император Менелик II
            st.outfit = LeaderOutfit::AbyssinianCloak;
            st.headgear = LeaderHeadgear::Headwrap;
            st.facial = FacialHair::RoyalBeard;
            st.skin = dark_skin;
            st.hair = [152.0, 148.0, 140.0];
            st.iris = [42.0, 28.0, 18.0];
            st.coat = [34.0, 28.0, 54.0];
            st.collar_trim = gold;
            st.sash = None;
            st.age = 0.72;
            st.ribbons = false;
            st.medal_stars = 1;
            st.seed = 127;
        }
        "СИА" => {
            // Король Чулалонгкорн (Рама V)
            st.facial = FacialHair::ClassicMustache;
            st.skin = [208.0, 166.0, 126.0];
            st.hair = [58.0, 56.0, 54.0];
            st.iris = [46.0, 34.0, 24.0];
            st.coat = [224.0, 222.0, 214.0];
            st.collar_trim = [32.0, 42.0, 68.0];
            st.sash = Some([228.0, 184.0, 52.0]);
            st.age = 0.56;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 131;
        }
        "ОМА" => {
            // Султан Фейсал бин Турки
            st.outfit = LeaderOutfit::OmaniBisht;
            st.headgear = LeaderHeadgear::MassarTurban;
            st.facial = FacialHair::RoyalBeard;
            st.skin = [194.0, 148.0, 108.0];
            st.hair = [34.0, 28.0, 24.0];
            st.iris = [48.0, 34.0, 22.0];
            st.coat = [26.0, 26.0, 30.0];
            st.collar_trim = gold;
            st.sash = None;
            st.age = 0.36;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 137;
        }
        "НЕП" => {
            // Король Притхви Бир Бикрам Шах
            st.headgear = LeaderHeadgear::NepaliCrown;
            st.facial = FacialHair::ClassicMustache;
            st.skin = [198.0, 154.0, 114.0];
            st.hair = [32.0, 26.0, 24.0];
            st.iris = [44.0, 30.0, 20.0];
            st.coat = [30.0, 74.0, 56.0];
            st.sash = None;
            st.age = 0.20;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 139;
        }
        "МЕК" | "MEX" => {
            // Порфирио Диас
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [216.0, 214.0, 208.0];
            st.iris = [56.0, 42.0, 28.0];
            st.coat = navy;
            st.sash = Some([44.0, 128.0, 68.0]);
            st.sash2 = Some([232.0, 232.0, 224.0]);
            st.sash3 = Some([186.0, 44.0, 42.0]);
            st.age = 0.80;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 149;
        }
        "БРА" | "BRA" => {
            // Нилу Песанья
            st.outfit = LeaderOutfit::Republican;
            st.skin = afro_brz;
            st.hair = [34.0, 28.0, 26.0];
            st.iris = [46.0, 32.0, 22.0];
            st.coat = black_coat;
            st.sash = Some([42.0, 134.0, 68.0]);
            st.sash2 = Some([230.0, 192.0, 56.0]);
            st.receding = 0.04;
            st.age = 0.24;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 151;
        }
        "АРГ" | "ARG" => {
            // Хосе Фигероа Алькорта
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [52.0, 42.0, 34.0];
            st.iris = [62.0, 46.0, 34.0];
            st.coat = black_coat;
            st.sash = Some([112.0, 174.0, 224.0]);
            st.sash2 = Some([238.0, 238.0, 234.0]);
            st.receding = 0.24;
            st.age = 0.42;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 157;
        }
        "КОЛ" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [96.0, 88.0, 82.0];
            st.iris = [60.0, 44.0, 32.0];
            st.coat = black_coat;
            st.sash = Some([228.0, 192.0, 56.0]);
            st.sash2 = Some([46.0, 88.0, 166.0]);
            st.sash3 = Some([184.0, 44.0, 42.0]);
            st.age = 0.56;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 163;
        }
        "ВЕН" => {
            st.facial = FacialHair::Walrus;
            st.skin = tanned_skin;
            st.hair = [48.0, 44.0, 42.0];
            st.iris = [52.0, 38.0, 28.0];
            st.coat = [62.0, 56.0, 44.0];
            st.sash = Some([228.0, 192.0, 56.0]);
            st.sash2 = Some([46.0, 88.0, 166.0]);
            st.sash3 = Some([184.0, 44.0, 42.0]);
            st.age = 0.48;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 167;
        }
        "ПРУ" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [58.0, 52.0, 48.0];
            st.iris = [58.0, 44.0, 32.0];
            st.coat = black_coat;
            st.sash = Some([188.0, 44.0, 44.0]);
            st.sash2 = Some([236.0, 234.0, 228.0]);
            st.age = 0.40;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 173;
        }
        "ЧИЛ" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [152.0, 148.0, 142.0];
            st.iris = [64.0, 48.0, 34.0];
            st.coat = black_coat;
            st.sash = Some([186.0, 44.0, 44.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.sash3 = Some([48.0, 88.0, 166.0]);
            st.age = 0.62;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 179;
        }
        "БОЛ" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [174.0, 170.0, 162.0];
            st.iris = [58.0, 44.0, 32.0];
            st.coat = black_coat;
            st.sash = Some([188.0, 46.0, 42.0]);
            st.sash2 = Some([230.0, 194.0, 56.0]);
            st.sash3 = Some([46.0, 132.0, 68.0]);
            st.age = 0.64;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 181;
        }
        "ЭКВ" => {
            st.facial = FacialHair::MustacheGoatee;
            st.skin = olive_skin;
            st.hair = [212.0, 210.0, 204.0];
            st.iris = [58.0, 44.0, 30.0];
            st.coat = navy;
            st.sash = Some([228.0, 192.0, 56.0]);
            st.sash2 = Some([46.0, 88.0, 166.0]);
            st.sash3 = Some([184.0, 44.0, 42.0]);
            st.age = 0.72;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 191;
        }
        "ПАР" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [76.0, 68.0, 62.0];
            st.iris = [62.0, 46.0, 32.0];
            st.coat = black_coat;
            st.sash = Some([188.0, 48.0, 46.0]);
            st.sash2 = Some([234.0, 234.0, 228.0]);
            st.sash3 = Some([48.0, 88.0, 168.0]);
            st.age = 0.44;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 193;
        }
        "УРУ" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::DroopingMustache;
            st.skin = white_skin;
            st.hair = [72.0, 56.0, 42.0];
            st.iris = [68.0, 54.0, 38.0];
            st.coat = black_coat;
            st.sash = Some([112.0, 174.0, 222.0]);
            st.sash2 = Some([238.0, 238.0, 232.0]);
            st.age = 0.36;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 197;
        }
        "КУБ" | "CUB" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [78.0, 72.0, 68.0];
            st.iris = [60.0, 44.0, 30.0];
            st.coat = black_coat;
            st.sash = Some([44.0, 88.0, 166.0]);
            st.sash2 = Some([232.0, 232.0, 226.0]);
            st.sash3 = Some([186.0, 46.0, 44.0]);
            st.head_w = 0.43;
            st.age = 0.48;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 199;
        }
        "ЛИБ" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = dark_skin;
            st.hair = [62.0, 58.0, 56.0];
            st.iris = [40.0, 28.0, 20.0];
            st.coat = black_coat;
            st.sash = None;
            st.lapel_pin = Some([186.0, 48.0, 52.0]);
            st.age = 0.50;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 211;
        }
        "ГВА" | "GUA" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [48.0, 42.0, 38.0];
            st.iris = [56.0, 40.0, 28.0];
            st.coat = black_coat;
            st.sash = Some([108.0, 174.0, 224.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.age = 0.46;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 223;
        }
        "САЛ" | "SAL" => {
            st.facial = FacialHair::Walrus;
            st.skin = olive_skin;
            st.hair = [174.0, 170.0, 162.0];
            st.iris = [56.0, 42.0, 30.0];
            st.coat = navy;
            st.sash = Some([48.0, 96.0, 178.0]);
            st.sash2 = Some([234.0, 234.0, 230.0]);
            st.age = 0.62;
            st.aiguillette = true;
            st.medal_stars = 1;
            st.seed = 227;
        }
        "ГОН" | "HON" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::MustacheGoatee;
            st.skin = olive_skin;
            st.hair = [92.0, 86.0, 80.0];
            st.iris = [56.0, 42.0, 30.0];
            st.coat = black_coat;
            st.sash = Some([48.0, 108.0, 188.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.age = 0.52;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 229;
        }
        "НИК" | "NIC" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [48.0, 40.0, 34.0];
            st.iris = [54.0, 38.0, 26.0];
            st.coat = black_coat;
            st.sash = Some([52.0, 112.0, 188.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.age = 0.36;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 233;
        }
        "КОС" | "COS" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = olive_skin;
            st.hair = [92.0, 86.0, 80.0];
            st.iris = [62.0, 48.0, 34.0];
            st.coat = black_coat;
            st.sash = Some([44.0, 86.0, 168.0]);
            st.sash2 = Some([234.0, 234.0, 230.0]);
            st.sash3 = Some([186.0, 46.0, 44.0]);
            st.age = 0.50;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 239;
        }
        "ПАН" | "PAN" => {
            st.outfit = LeaderOutfit::Republican;
            st.skin = [174.0, 128.0, 94.0];
            st.hair = [44.0, 40.0, 38.0];
            st.iris = [48.0, 34.0, 24.0];
            st.coat = black_coat;
            st.sash = Some([48.0, 96.0, 174.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.sash3 = Some([188.0, 48.0, 46.0]);
            st.age = 0.38;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 241;
        }
        "ГАИ" | "HAI" => {
            st.facial = FacialHair::MustacheGoatee;
            st.skin = [124.0, 82.0, 56.0];
            st.hair = [212.0, 210.0, 206.0];
            st.iris = [38.0, 26.0, 18.0];
            st.coat = navy;
            st.sash = Some([44.0, 82.0, 166.0]);
            st.sash2 = Some([188.0, 44.0, 46.0]);
            st.age = 0.72;
            st.aiguillette = true;
            st.medal_stars = 2;
            st.seed = 251;
        }
        "ДОМ" | "DOM" => {
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::Walrus;
            st.skin = [194.0, 148.0, 112.0];
            st.hair = [42.0, 38.0, 34.0];
            st.iris = [52.0, 36.0, 24.0];
            st.coat = black_coat;
            st.sash = Some([186.0, 46.0, 46.0]);
            st.sash2 = Some([236.0, 236.0, 232.0]);
            st.sash3 = Some([44.0, 86.0, 166.0]);
            st.age = 0.44;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 257;
        }
        "ИНД" => {
            // Граф Минто (вице-король Индии)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::Walrus;
            st.skin = white_skin;
            st.hair = [152.0, 148.0, 140.0];
            st.iris = [78.0, 96.0, 114.0];
            st.coat = [118.0, 34.0, 38.0];
            st.collar_trim = gold;
            st.sash = Some([48.0, 86.0, 152.0]);
            st.receding = 0.28;
            st.age = 0.62;
            st.medal_stars = 3;
            st.aiguillette = true;
            st.seed = 263;
        }
        "КАН" => {
            // Граф Грей (генерал-губернатор Канады)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::ClassicMustache;
            st.skin = white_skin;
            st.hair = [142.0, 134.0, 126.0];
            st.iris = [74.0, 96.0, 116.0];
            st.coat = navy;
            st.collar_trim = gold;
            st.sash = Some([178.0, 44.0, 48.0]);
            st.receding = 0.30;
            st.age = 0.56;
            st.medal_stars = 2;
            st.seed = 269;
        }
        "АВС" => {
            // Граф Дадли (генерал-губернатор Австралии)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::HandlebarUp;
            st.skin = white_skin;
            st.hair = [78.0, 56.0, 40.0];
            st.iris = [70.0, 92.0, 114.0];
            st.coat = [28.0, 38.0, 60.0];
            st.collar_trim = gold;
            st.sash = Some([168.0, 44.0, 52.0]);
            st.receding = 0.14;
            st.age = 0.38;
            st.medal_stars = 2;
            st.seed = 271;
        }
        "ЮАС" => {
            // Луис Бота (премьер-министр ЮАС)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::RoyalBeard;
            st.skin = white_skin;
            st.hair = [86.0, 66.0, 48.0];
            st.iris = [68.0, 84.0, 96.0];
            st.coat = [84.0, 82.0, 58.0];
            st.collar_trim = [174.0, 152.0, 92.0];
            st.sash = None;
            st.receding = 0.24;
            st.head_w = 0.43;
            st.jaw_w = 0.88;
            st.age = 0.46;
            st.medal_stars = 1;
            st.seed = 277;
        }
        "НЗЛ" => {
            // Лорд Ислингтон (губернатор Новой Зеландии)
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::ClassicMustache;
            st.skin = white_skin;
            st.hair = [108.0, 84.0, 60.0];
            st.iris = [80.0, 98.0, 112.0];
            st.coat = black_coat;
            st.sash = Some([48.0, 82.0, 148.0]);
            st.receding = 0.20;
            st.age = 0.42;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 281;
        }
        "ЕГИ" => {
            // Аббас II Хильми (хедив Египта)
            st.outfit = LeaderOutfit::Military;
            st.headgear = LeaderHeadgear::Fez;
            st.facial = FacialHair::ClassicMustache;
            st.skin = olive_skin;
            st.hair = [38.0, 32.0, 28.0];
            st.iris = [56.0, 40.0, 28.0];
            st.coat = [30.0, 40.0, 62.0];
            st.collar_trim = gold;
            st.sash = Some([184.0, 44.0, 44.0]);
            st.age = 0.34;
            st.medal_stars = 2;
            st.seed = 283;
        }
        "ФИН" => {
            // Франц-Альберт Зейн (генерал-губернатор Финляндии)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::Walrus;
            st.skin = [226.0, 190.0, 160.0];
            st.hair = [138.0, 130.0, 116.0];
            st.iris = [82.0, 108.0, 122.0];
            st.coat = [48.0, 64.0, 48.0];
            st.collar_trim = gold;
            st.sash = Some([56.0, 118.0, 178.0]);
            st.receding = 0.26;
            st.age = 0.48;
            st.medal_stars = 2;
            st.aiguillette = true;
            st.seed = 293;
        }
        "БУХ" => {
            // Сеид Абдул-Ахад-хан (эмир Бухары)
            st.outfit = LeaderOutfit::OmaniBisht;
            st.headgear = LeaderHeadgear::MassarTurban;
            st.facial = FacialHair::RoyalBeard;
            st.skin = tanned_skin;
            st.hair = [92.0, 86.0, 80.0];
            st.iris = [52.0, 38.0, 26.0];
            st.coat = [64.0, 34.0, 42.0];
            st.collar_trim = gold;
            st.sash = Some(gold);
            st.age = 0.52;
            st.medal_stars = 2;
            st.seed = 307;
        }
        "ХИВ" => {
            // Мухаммад Рахим-хан II (хан Хивы)
            st.outfit = LeaderOutfit::AbyssinianCloak;
            st.headgear = LeaderHeadgear::KarakulCap;
            st.facial = FacialHair::RoyalBeard;
            st.skin = tanned_skin;
            st.hair = [194.0, 190.0, 182.0];
            st.iris = [50.0, 36.0, 24.0];
            st.coat = [34.0, 56.0, 62.0];
            st.collar_trim = gold;
            st.sash = Some([188.0, 152.0, 64.0]);
            st.age = 0.66;
            st.medal_stars = 1;
            st.seed = 311;
        }
        "ИНК" => {
            // Антони Клобуковский (генерал-губернатор Индокитая)
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::MustacheGoatee;
            st.skin = white_skin;
            st.hair = [98.0, 92.0, 84.0];
            st.iris = [72.0, 88.0, 102.0];
            st.coat = black_coat;
            st.sash = None;
            st.lapel_pin = Some([198.0, 42.0, 42.0]);
            st.receding = 0.24;
            st.age = 0.50;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 313;
        }
        "ОИД" => {
            // Александр Иденбург (генерал-губернатор Ост-Индии)
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::RoyalBeard;
            st.skin = white_skin;
            st.hair = [118.0, 104.0, 88.0];
            st.iris = [76.0, 98.0, 114.0];
            st.coat = black_coat;
            st.sash = Some([222.0, 124.0, 44.0]);
            st.sash2 = Some([48.0, 88.0, 158.0]);
            st.receding = 0.22;
            st.age = 0.48;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 317;
        }
        "КОР" => {
            // Император Сунджон (Корея)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::ThinMustache;
            st.skin = east_asian;
            st.hair = [28.0, 26.0, 26.0];
            st.iris = [42.0, 32.0, 24.0];
            st.coat = [24.0, 34.0, 56.0];
            st.collar_trim = gold;
            st.sash = Some([188.0, 48.0, 50.0]);
            st.sash2 = Some(gold);
            st.glasses = false;
            st.age = 0.34;
            st.medal_stars = 2;
            st.seed = 331;
        }
        "ФИЛ" => {
            // Уильям Кэмерон Форбс (губернатор Филиппин)
            st.outfit = LeaderOutfit::Republican;
            st.facial = FacialHair::None;
            st.skin = white_skin;
            st.hair = [72.0, 52.0, 38.0];
            st.iris = [78.0, 96.0, 112.0];
            st.coat = [34.0, 38.0, 48.0];
            st.sash = None;
            st.receding = 0.16;
            st.age = 0.38;
            st.ribbons = false;
            st.medal_stars = 0;
            st.seed = 337;
        }
        "КОН" => {
            // Теофиль Вахис (генерал-губернатор Бельгийского Конго)
            st.outfit = LeaderOutfit::Military;
            st.facial = FacialHair::ClassicMustache;
            st.skin = white_skin;
            st.hair = [164.0, 160.0, 152.0];
            st.iris = [72.0, 88.0, 104.0];
            st.coat = [32.0, 40.0, 62.0];
            st.collar_trim = gold;
            st.sash = Some([216.0, 178.0, 58.0]);
            st.sash2 = Some([178.0, 42.0, 46.0]);
            st.receding = 0.32;
            st.age = 0.58;
            st.medal_stars = 2;
            st.seed = 347;
        }
        _ => {}
    }

    st
}

#[inline]
fn ps_smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let d = e1 - e0;
    if d.abs() < 1e-6 {
        return if x < e0 { 0.0 } else { 1.0 };
    }
    let t = ((x - e0) / d).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn ps_mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let tc = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * tc,
        a[1] + (b[1] - a[1]) * tc,
        a[2] + (b[2] - a[2]) * tc,
    ]
}

#[inline]
fn ps_mul3(a: [f32; 3], m: f32) -> [f32; 3] {
    [
        (a[0] * m).clamp(0.0, 255.0),
        (a[1] * m).clamp(0.0, 255.0),
        (a[2] * m).clamp(0.0, 255.0),
    ]
}

#[inline]
fn ps_hash(x: i32, y: i32, seed: i32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393))
        ^ (y.wrapping_mul(668_265_263))
        ^ (seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFF) as f32 / 255.0
}

#[inline]
fn ps_noise(x: f32, y: f32, seed: i32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = ps_hash(ix, iy, seed);
    let b = ps_hash(ix + 1, iy, seed);
    let c = ps_hash(ix, iy + 1, seed);
    let d = ps_hash(ix + 1, iy + 1, seed);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

#[inline]
fn head_hw(gy: f32, head_w: f32, jaw_w: f32) -> f32 {
    let t = gy + 0.22;
    if t < 0.0 {
        let r = (-t / 0.54).clamp(0.0, 1.0);
        head_w * (1.0 - r * r * 0.96).max(0.0).sqrt() * 0.98
    } else {
        let r = (t / 0.49).clamp(0.0, 1.0);
        let taper = 1.0 - (1.0 - jaw_w) * r.powf(1.7);
        head_w * taper * (1.0 - r.powf(2.35)).max(0.0).sqrt()
    }
}

fn render_leader_portrait_texture(tag: &str, country_col: [u8; 3]) -> Texture2D {
    let st = leader_style_for(tag, country_col);
    let mut img = Image::gen_image_color(PORT_W as u16, PORT_H as u16, Color::from_rgba(18, 20, 24, 255));
    let bg_tint = [
        country_col[0] as f32 * 0.14 + 34.0,
        country_col[1] as f32 * 0.14 + 34.0,
        country_col[2] as f32 * 0.14 + 30.0,
    ];
    let gold = [220.0, 182.0, 76.0];
    let hy = -0.20_f32;
    let hair_dark = ps_mul3(st.hair, 0.72);
    let skin_shade_base = ps_mul3(st.skin, 0.70);

    for py in 0..PORT_H {
        let ny = (py as f32 + 0.5) / PORT_H as f32 * 2.0 - 1.0;
        let gy = ny * PORT_ASPECT;
        for px in 0..PORT_W {
            let nx = (px as f32 + 0.5) / PORT_W as f32 * 2.0 - 1.0;
            let gx = nx;

            // 1. Студийный фон с драпировкой, тёплым ореолом Рембрандта и фактурой холста
            let fold = 0.5 + 0.5 * (gx * 7.0 + ps_noise(gx * 2.8, gy * 1.4, st.seed) * 0.85).sin();
            let canvas = (ps_noise(px as f32 * 0.36, py as f32 * 0.24, st.seed + 5) - 0.5) * 0.08
                + (ps_noise(px as f32 * 1.15, py as f32 * 1.15, st.seed + 13) - 0.5) * 0.04;
            let glow = (-((gx + 0.08) * (gx + 0.08) / 0.65 + (gy + 0.30) * (gy + 0.30) / 0.88)).exp();
            let rad = (gx * 0.92).hypot(gy * 0.82);
            let vig = 1.0 - 0.48 * ps_smoothstep(0.50, 1.42, rad);
            let mut col = ps_mul3(bg_tint, (0.72 + 0.26 * fold + 0.85 * glow + canvas) * vig);

            // 2. Задние волосы (высокая причёска Вильгельмины / коса Цзайфэна)
            if st.female {
                let d_updo = ((gx / 0.49).powi(2) + ((gy + 0.40) / 0.45).powi(2)).sqrt();
                let a_up = 1.0 - ps_smoothstep(0.88, 1.04, d_updo);
                if a_up > 0.0 {
                    let sn = ps_noise(gx * 18.0, gy * 14.0, st.seed + 3);
                    col = ps_mix3(col, ps_mul3(st.hair, 0.62 + 0.34 * sn), a_up);
                }
                let d_bun = ((gx / 0.24).powi(2) + ((gy + 0.80) / 0.16).powi(2)).sqrt();
                let a_bun = 1.0 - ps_smoothstep(0.80, 1.06, d_bun);
                if a_bun > 0.0 {
                    col = ps_mix3(col, ps_mul3(st.hair, 0.78 - gx * 0.25), a_bun);
                }
            } else if st.headgear == LeaderHeadgear::QingQueue {
                let qx = gx - (0.31 + (gy - 0.10) * 0.05);
                if (-0.05..=0.65).contains(&gy) && qx.abs() < 0.09 {
                    let wave = 0.72 + 0.28 * (gy * 34.0).sin();
                    let a_q = 1.0 - ps_smoothstep(0.045, 0.075, qx.abs());
                    col = ps_mix3(col, ps_mul3(st.hair, wave), a_q * 0.92);
                }
            }

            // 3. Плечи, торс, мундиры, рубашки, эполеты и награды
            let sh_top = 0.46 + 0.34 * gx.abs().powf(1.72);
            let a_torso = ps_smoothstep(sh_top - 0.025, sh_top + 0.025, gy)
                * (1.0 - ps_smoothstep(0.98, 1.06, gx.abs() - (gy - 0.55) * 0.35));
            if a_torso > 0.0 {
                let fabric_n = (ps_noise(px as f32 * 0.48, py as f32 * 0.48, st.seed + 17) - 0.5) * 0.07;
                let tl = (0.76 + 0.30 * (0.32 - gx * 0.58) - 0.22 * ps_smoothstep(0.55, 1.15, gx.abs()) + fabric_n)
                    .clamp(0.45, 1.18);
                let mut tc = ps_mul3(st.coat, tl);

                match st.outfit {
                    LeaderOutfit::Military => {
                        if gx.abs() < 0.024 && gy > 0.56 {
                            tc = ps_mul3(tc, 0.68);
                        }
                        for by in [0.68_f32, 0.86, 1.04] {
                            let bd = gx.hypot(gy - by);
                            if bd < 0.048 {
                                let bl = 0.82 + 0.42 * (0.018 - gx) / 0.048;
                                tc = ps_mix3(tc, ps_mul3(gold, bl), 1.0 - ps_smoothstep(0.032, 0.046, bd));
                            }
                        }
                        for side in [-1.0_f32, 1.0] {
                            let sh_y = 0.46 + 0.34 * 0.72_f32.powf(1.72) + 0.035;
                            let dx = gx - side * 0.70;
                            let dy = gy - (sh_y + side * dx * 0.30);
                            let ed = ((dx / 0.24).powi(2) + (dy / 0.088).powi(2)).sqrt();
                            let a_ep = 1.0 - ps_smoothstep(0.84, 1.06, ed);
                            if a_ep > 0.0 {
                                let fringe = 0.82 + 0.22 * (dx * 58.0).sin();
                                let el = fringe * (1.06 - side * 0.14 - dy * 2.0);
                                tc = ps_mix3(tc, ps_mul3(gold, el), a_ep);
                            }
                        }
                        if st.aiguillette && gx < -0.10 && gx > -0.66 && gy > 0.58 && gy < 1.06 {
                            let loop_d = ((gx + 0.36) * 2.1).hypot((gy - 0.78) * 1.45) - 0.38;
                            let a_ag = 1.0 - ps_smoothstep(0.016, 0.034, loop_d.abs());
                            let braid = 0.85 + 0.20 * ((gx + gy) * 70.0).sin();
                            tc = ps_mix3(tc, ps_mul3(gold, braid), a_ag * 0.88);
                        }
                        if st.ribbons && (0.20..=0.58).contains(&gx) && (0.72..=0.81).contains(&gy) {
                            let rcols = [
                                [186.0, 48.0, 44.0],
                                [234.0, 232.0, 224.0],
                                [48.0, 92.0, 168.0],
                                [214.0, 174.0, 58.0],
                            ];
                            let idx = (((gx - 0.20) * 32.0).floor() as i32).rem_euclid(4) as usize;
                            let bar_m = if gy < 0.745 { 1.08 } else if gy > 0.785 { 0.80 } else { 0.96 };
                            tc = ps_mix3(tc, ps_mul3(rcols[idx], bar_m), 0.94);
                        }
                        for mi in 0..st.medal_stars.min(2) {
                            let mx = if mi == 0 { 0.30 } else { 0.52 };
                            let my = if mi == 0 { 0.94 } else { 0.98 };
                            let md = (gx - mx).hypot(gy - my);
                            let mang = (gy - my).atan2(gx - mx);
                            let star_r = 0.072 + 0.022 * (mang * 8.0).cos();
                            let a_st = 1.0 - ps_smoothstep(star_r - 0.012, star_r + 0.010, md);
                            if a_st > 0.0 {
                                tc = ps_mix3(tc, [224.0, 228.0, 234.0], a_st * 0.94);
                                let a_mid = 1.0 - ps_smoothstep(0.026, 0.036, md);
                                let mid_c = if mi == 0 { [186.0, 46.0, 44.0] } else { gold };
                                tc = ps_mix3(tc, mid_c, a_mid);
                            }
                        }
                    }
                    LeaderOutfit::Republican => {
                        let v_w = (1.0 - ps_smoothstep(0.46, 1.02, gy)) * 0.26 + 0.02;
                        if gy > 0.44 && gx.abs() < v_w + 0.08 {
                            let lap_a = (1.0 - ps_smoothstep(v_w + 0.055, v_w + 0.085, gx.abs()))
                                * ps_smoothstep(v_w - 0.015, v_w + 0.015, gx.abs());
                            tc = ps_mix3(tc, ps_mul3([56.0, 58.0, 66.0], 0.92 - gx * 0.3), lap_a * 0.65);
                            let sh_a = 1.0 - ps_smoothstep(v_w - 0.016, v_w + 0.008, gx.abs());
                            if sh_a > 0.0 {
                                let mut wc = ps_mul3([232.0, 230.0, 224.0], 0.94 - gx.abs() * 0.6);
                                let tie_w = 0.044 + 0.018 * ps_smoothstep(0.54, 0.88, gy);
                                let tie_a = (1.0 - ps_smoothstep(tie_w - 0.010, tie_w + 0.010, gx.abs()))
                                    * ps_smoothstep(0.50, 0.56, gy);
                                wc = ps_mix3(wc, [28.0, 26.0, 32.0], tie_a);
                                let pin_d = gx.hypot(gy - 0.68);
                                wc = ps_mix3(wc, [238.0, 232.0, 214.0], 1.0 - ps_smoothstep(0.010, 0.020, pin_d));
                                tc = ps_mix3(tc, wc, sh_a);
                            }
                        }
                        if let Some(pin) = st.lapel_pin {
                            let pd = ((gx - 0.40) / 0.052).hypot((gy - 0.80) / 0.020);
                            tc = ps_mix3(tc, pin, (1.0 - ps_smoothstep(0.70, 1.05, pd)) * 0.92);
                        }
                    }
                    LeaderOutfit::QingRobe => {
                        let med_d = gx.hypot(gy - 0.96);
                        let a_med = 1.0 - ps_smoothstep(0.28, 0.31, med_d);
                        if a_med > 0.0 {
                            let pat = 0.5 + 0.5 * (med_d * 42.0).sin() * ((gy - 0.96).atan2(gx) * 8.0).cos();
                            tc = ps_mix3(tc, ps_mix3([148.0, 42.0, 36.0], gold, 0.35 + 0.65 * pat), a_med * 0.88);
                        }
                        let bead_d = ((gx / 0.44).powi(2) + ((gy - 0.52) / 0.66).powi(2)).sqrt() - 1.0;
                        if bead_d.abs() < 0.06 && gy > 0.48 {
                            let ang = (gy - 0.52).atan2(gx);
                            let bead = 0.5 + 0.5 * (ang * 26.0).sin();
                            let a_b = (1.0 - ps_smoothstep(0.018, 0.042, bead_d.abs())) * bead;
                            tc = ps_mix3(tc, [238.0, 234.0, 224.0], a_b * 0.95);
                        }
                    }
                    LeaderOutfit::RoyalGown => {
                        if gy > 0.44 && gy < 0.72 && gx.abs() < 0.42 {
                            let lace = 0.88 + 0.14 * (gx * 52.0).sin() * (gy * 44.0).cos();
                            tc = ps_mix3(tc, ps_mul3([242.0, 238.0, 228.0], lace), 0.72 * (1.0 - ps_smoothstep(0.58, 0.72, gy)));
                        }
                        for pr in [0.46_f32, 0.56] {
                            let pd = ((gx / 0.32).powi(2) + ((gy - 0.42) / pr).powi(2)).sqrt() - 1.0;
                            if pd.abs() < 0.055 && gy > 0.46 {
                                let bead = (0.5 + 0.5 * (gx * 62.0).sin()).clamp(0.0, 1.0);
                                let a_p = (1.0 - ps_smoothstep(0.015, 0.040, pd.abs())) * (0.55 + 0.45 * bead);
                                tc = ps_mix3(tc, [248.0, 244.0, 236.0], a_p);
                            }
                        }
                        let md = (gx - 0.32).hypot(gy - 0.90);
                        let star_r = 0.080 + 0.025 * ((gy - 0.90).atan2(gx - 0.32) * 8.0).cos();
                        tc = ps_mix3(tc, [232.0, 234.0, 240.0], 1.0 - ps_smoothstep(star_r - 0.012, star_r + 0.010, md));
                    }
                    LeaderOutfit::AbyssinianCloak => {
                        let v_sh = (1.0 - ps_smoothstep(0.46, 1.15, gy)) * 0.24 + 0.06;
                        if gy > 0.46 {
                            let a_w = 1.0 - ps_smoothstep(v_sh - 0.02, v_sh + 0.02, gx.abs());
                            tc = ps_mix3(tc, ps_mul3([232.0, 224.0, 206.0], 0.92 - gx * 0.25), a_w);
                            let brd = 1.0 - ps_smoothstep(0.015, 0.050, (gx.abs() - v_sh - 0.05).abs());
                            let fil = 0.72 + 0.32 * (gy * 44.0).sin();
                            tc = ps_mix3(tc, ps_mul3(gold, fil), brd * 0.92);
                        }
                    }
                    LeaderOutfit::OmaniBisht => {
                        let v_sh = 0.26 + 0.08 * (gy - 0.48);
                        if gy > 0.46 {
                            let a_w = 1.0 - ps_smoothstep(v_sh - 0.02, v_sh + 0.02, gx.abs());
                            tc = ps_mix3(tc, ps_mul3([236.0, 232.0, 222.0], 0.94 - gx * 0.22), a_w);
                            let brd = 1.0 - ps_smoothstep(0.012, 0.048, (gx.abs() - v_sh - 0.03).abs());
                            tc = ps_mix3(tc, ps_mul3(gold, 0.92 - gx * 0.20), brd * 0.95);
                        }
                    }
                }

                // Диагональная лента поверх мундира / рубашки / пиджака
                if let Some(s1) = st.sash {
                    let sd = gx * 0.74 - (gy - 0.80) * 0.66;
                    let half_w = if st.sash3.is_some() { 0.135 } else if st.sash2.is_some() { 0.125 } else { 0.115 };
                    let a_s = (1.0 - ps_smoothstep(half_w - 0.012, half_w + 0.012, sd.abs()))
                        * ps_smoothstep(0.48, 0.56, gy);
                    if a_s > 0.0 {
                        let silk = 0.86 + 0.18 * (sd * 48.0).sin() - gx * 0.22;
                        let s_col = if let (Some(s2), Some(s3)) = (st.sash2, st.sash3) {
                            let u = (sd + half_w) / (2.0 * half_w);
                            if u < 0.333 { s1 } else if u < 0.666 { s2 } else { s3 }
                        } else if let Some(s2) = st.sash2 {
                            let u = (sd + half_w) / (2.0 * half_w);
                            if (0.34..0.66).contains(&u) { s2 } else { s1 }
                        } else {
                            s1
                        };
                        tc = ps_mix3(tc, ps_mul3(s_col, silk), a_s);
                        let rim_a = 1.0 - ps_smoothstep(0.008, 0.018, (sd.abs() - half_w + 0.008).abs());
                        tc = ps_mix3(tc, ps_mul3(gold, 0.82), rim_a * ps_smoothstep(0.50, 0.56, gy) * 0.45);
                    }
                }
                col = ps_mix3(col, tc, a_torso);
            }

            // 4. Шея и высокий стоячий воротник
            let neck_w = 0.175 + 0.065 * ps_smoothstep(0.24, 0.56, gy);
            if (0.16..=0.60).contains(&gy) {
                let a_n = 1.0 - ps_smoothstep(neck_w - 0.02, neck_w + 0.02, gx.abs());
                if a_n > 0.0 {
                    let nl = 0.68 + 0.30 * (0.35 - gx * 1.45);
                    let chin_ao = 0.50 + 0.50 * ps_smoothstep(0.24, 0.44, gy);
                    col = ps_mix3(col, ps_mul3(st.skin, nl * chin_ao), a_n);
                }
            }
            if matches!(st.outfit, LeaderOutfit::Military | LeaderOutfit::QingRobe) && (0.38..=0.58).contains(&gy) {
                let cw = 0.22 + 0.055 * ps_smoothstep(0.38, 0.58, gy);
                let cy_top = 0.405 + 0.04 * (gx * gx) * 6.0;
                let a_c = (1.0 - ps_smoothstep(cw - 0.016, cw + 0.016, gx.abs()))
                    * ps_smoothstep(cy_top - 0.016, cy_top + 0.016, gy);
                if a_c > 0.0 {
                    let mut cc = ps_mul3(st.coat, 0.86 - gx * 0.26);
                    if (gy - cy_top).abs() < 0.028 || (gy - 0.56).abs() < 0.022 {
                        cc = ps_mul3(st.collar_trim, 0.94 - gx * 0.22);
                    } else if gx.abs() > 0.07 && (gy - 0.48).abs() < 0.022 {
                        let oak = 0.6 + 0.4 * (gx * 54.0).sin();
                        cc = ps_mix3(cc, ps_mul3(gold, oak), 0.72);
                    }
                    col = ps_mix3(col, cc, a_c);
                }
            }

            // 5. Уши (за контуром скулы)
            for side in [-1.0_f32, 1.0] {
                let ear_cx = head_hw(-0.14, st.head_w, st.jaw_w) * 0.98 * side;
                let ex = (gx - ear_cx) / 0.072;
                let ey = (gy + 0.14) / 0.142;
                let de = ex.hypot(ey);
                let a_ear = 1.0 - ps_smoothstep(0.82, 1.06, de);
                if a_ear > 0.0 {
                    let inner = 1.0 - ps_smoothstep(0.24, 0.68, (ex + side * 0.18).hypot(ey));
                    let el = 0.78 - 0.12 * side - 0.26 * inner;
                    col = ps_mix3(col, ps_mul3(st.skin, el), a_ear);
                }
            }

            // 6. Голова: скульптурный овал + светотень Рембрандта + черты лица
            let hw = head_hw(gy, st.head_w, st.jaw_w);
            let d_head = if (-0.76..=0.28).contains(&gy) { gx.abs() - hw } else { 1.0 };
            let a_head = 1.0 - ps_smoothstep(-0.022, 0.020, d_head);
            if a_head > 0.0 {
                let nx_s = (gx / hw.max(0.05)).clamp(-1.0, 1.0);
                let ny_s = ((gy - hy) / 0.50).clamp(-1.0, 1.0);
                let nz_s = (1.0 - 0.68 * nx_s * nx_s - 0.52 * ny_s * ny_s).max(0.02).sqrt();
                let ndotl = (-0.42 * nx_s - 0.34 * ny_s + 0.84 * nz_s).clamp(0.14, 1.16);
                let lit = 0.56 + 0.50 * ndotl;
                let mut sc = ps_mul3(st.skin, lit);

                let ch_d = (gx + 0.185).hypot(gy + 0.04).min((gx - 0.185).hypot(gy + 0.04));
                let blush = (-ch_d * ch_d / 0.026).exp() * if st.female { 0.22 } else { 0.13 };
                sc = ps_mix3(sc, [218.0, 122.0, 108.0], blush);

                let fh_d = ((gx + 0.07) / 0.19).hypot((gy + 0.44) / 0.12);
                sc = ps_mix3(sc, ps_mul3(st.skin, 1.14), (-fh_d * fh_d * 2.2).exp() * 0.34);

                for side in [-1.0_f32, 1.0] {
                    let sd = ((gx - side * 0.165) / 0.118).hypot((gy + 0.20) / 0.078);
                    sc = ps_mul3(sc, 1.0 - 0.18 * (-sd * sd * 1.6).exp());
                }
                if st.age > 0.38 {
                    let wr_s = (st.age - 0.38) * 0.30;
                    for wy in [-0.46_f32, -0.41] {
                        let wd = (gy - (wy + 0.06 * gx * gx)).abs();
                        if gx.abs() < 0.22 {
                            sc = ps_mul3(sc, 1.0 - wr_s * (1.0 - ps_smoothstep(0.004, 0.014, wd)));
                        }
                    }
                    for side in [-1.0_f32, 1.0] {
                        let f_x = side * (0.08 + (gy + 0.02) * 0.55);
                        if (-0.02..=0.14).contains(&gy) {
                            let fd = (gx - f_x).abs();
                            sc = ps_mul3(sc, 1.0 - wr_s * 0.85 * (1.0 - ps_smoothstep(0.006, 0.022, fd)));
                        }
                    }
                }
                sc = ps_mul3(sc, 0.97 + 0.05 * ps_noise(px as f32 * 0.65, py as f32 * 0.65, st.seed + 2));
                let jaw_ao = ps_smoothstep(0.08, 0.28, gy) * (0.18 + 0.18 * ps_smoothstep(-0.1, 0.4, gx));
                sc = ps_mul3(sc, 1.0 - jaw_ao * 0.52);

                // Нос (спинка, тень справа, кончик и ноздри)
                let nose_w = 0.044 + 0.036 * ps_smoothstep(-0.20, -0.02, gy);
                if (-0.23..=0.00).contains(&gy) {
                    let nr = (-((gx + 0.016) / (nose_w * 0.62)).powi(2)).exp()
                        * (-((gy + 0.11) / 0.11).powi(2)).exp();
                    let nsh = (-((gx - 0.042) / (nose_w * 0.82)).powi(2)).exp()
                        * (-((gy + 0.09) / 0.11).powi(2)).exp();
                    sc = ps_mix3(sc, ps_mul3(st.skin, 1.15), nr * 0.44);
                    sc = ps_mul3(sc, 1.0 - nsh * 0.25);
                }
                let un_d = (gx / 0.072).hypot((gy + 0.010) / 0.028);
                sc = ps_mul3(sc, 1.0 - 0.30 * (-un_d * un_d * 2.0).exp());
                for side in [-1.0_f32, 1.0] {
                    let nd = ((gx - side * 0.042) / 0.020).hypot((gy + 0.022) / 0.014);
                    sc = ps_mix3(sc, ps_mul3(st.skin, 0.34), (1.0 - ps_smoothstep(0.50, 1.05, nd)) * 0.78);
                }

                // Миндалевидные глаза (склера, радужка, зрачок, блик, веки)
                for side in [-1.0_f32, 1.0] {
                    let ex = gx - side * 0.162;
                    let ey = gy + 0.202;
                    let almond = ex.abs() / 0.086;
                    if almond < 1.15 {
                        let lid_h = 0.036 * (1.0 - almond.min(1.0).powi(2)).max(0.0).sqrt();
                        if lid_h > 0.002 && ey.abs() < lid_h + 0.024 {
                            let a_scl = (1.0 - ps_smoothstep(lid_h * 0.76, lid_h * 1.06, ey.abs()))
                                * (1.0 - ps_smoothstep(0.84, 1.05, almond));
                            let mut eye_c = [234.0, 228.0, 220.0];
                            let di = (ex / 0.033).hypot(ey / 0.033);
                            eye_c = ps_mix3(eye_c, st.iris, 1.0 - ps_smoothstep(0.76, 1.05, di));
                            eye_c = ps_mix3(eye_c, [20.0, 20.0, 24.0], 1.0 - ps_smoothstep(0.32, 0.48, di));
                            let gl = ((ex + 0.012) / 0.010).hypot((ey + 0.012) / 0.010);
                            eye_c = ps_mix3(eye_c, [255.0, 252.0, 242.0], 1.0 - ps_smoothstep(0.45, 1.1, gl));
                            sc = ps_mix3(sc, eye_c, a_scl);
                            let ul_d = (ey + lid_h * 0.90).abs();
                            let a_ul = (1.0 - ps_smoothstep(0.005, 0.016, ul_d))
                                * (1.0 - ps_smoothstep(0.82, 1.08, almond));
                            sc = ps_mix3(sc, [42.0, 30.0, 24.0], a_ul * 0.86);
                        }
                    }
                }

                // Изогнутые брови
                for side in [-1.0_f32, 1.0] {
                    let bx = (gx - side * 0.162) * side;
                    if (-0.095..=0.098).contains(&bx) {
                        let arc_y = -0.285 + 0.020 * (bx * 9.5).powi(2) + 0.010 * bx;
                        let bt = 0.021 * st.brow_thick * (1.0 - 0.35 * (bx * 10.0).abs());
                        let a_br = (1.0 - ps_smoothstep(bt * 0.42, bt * 1.18, (gy - arc_y).abs()))
                            * (0.66 + 0.34 * ps_noise(gx * 42.0, gy * 30.0, st.seed + 21));
                        sc = ps_mix3(sc, hair_dark, a_br * 0.88);
                    }
                }

                // Губы (лук Купидона + тень нижней губы + линия смыкания)
                let mx_r = gx.abs() / 0.112;
                if mx_r < 1.1 && (0.02..=0.16).contains(&gy) {
                    let up_y = 0.080 - 0.011 * (gx * 26.0).cos() + 0.018 * mx_r * mx_r;
                    let lo_y = 0.092 + 0.032 * (1.0 - mx_r.min(1.0).powi(2));
                    let a_up = (1.0 - ps_smoothstep(0.011, 0.024, (gy - up_y).abs()))
                        * (1.0 - ps_smoothstep(0.75, 1.02, mx_r));
                    let a_lo = (1.0 - ps_smoothstep(0.014, 0.028, (gy - lo_y).abs()))
                        * (1.0 - ps_smoothstep(0.72, 1.00, mx_r));
                    let lip_u = if st.female { [164.0, 92.0, 88.0] } else { [146.0, 88.0, 82.0] };
                    let lip_l = if st.female { [196.0, 118.0, 112.0] } else { [178.0, 112.0, 104.0] };
                    sc = ps_mix3(sc, lip_u, a_up * 0.66);
                    sc = ps_mix3(sc, lip_l, a_lo * 0.64);
                    let pt_d = (gy - (0.090 + 0.010 * mx_r * mx_r)).abs();
                    let a_pt = (1.0 - ps_smoothstep(0.004, 0.012, pt_d))
                        * (1.0 - ps_smoothstep(0.78, 1.02, mx_r));
                    sc = ps_mix3(sc, [72.0, 38.0, 36.0], a_pt * 0.80);
                }

                // Растительность на лице с направлением волосков (без прямоугольников)
                if st.facial != FacialHair::None {
                    let sn = ps_noise(gx * 34.0, gy * 19.0, st.seed + 33);
                    let st_c = ps_mul3(st.hair, 0.72 + 0.44 * sn);
                    match st.facial {
                        FacialHair::RoyalBeard => {
                            if gy >= -0.02 {
                                let jaw_e = ps_smoothstep(0.00, 0.14, gy)
                                    * (1.0 - ps_smoothstep(hw * 0.70, hw * 1.05, gx.abs() - 0.04));
                                sc = ps_mix3(sc, st_c, jaw_e * (0.78 + 0.22 * sn));
                            }
                        }
                        FacialHair::MuttonChops => {
                            for side in [-1.0_f32, 1.0] {
                                let mc_d = ((gx - side * 0.282) / 0.148).hypot((gy - 0.055) / 0.185);
                                let a_mc = (1.0 - ps_smoothstep(0.55, 1.08, mc_d)) * (0.72 + 0.28 * sn);
                                sc = ps_mix3(sc, st_c, a_mc * 0.94);
                            }
                        }
                        FacialHair::MustacheGoatee => {
                            let gd = (gx / 0.115).hypot((gy - 0.195) / 0.095);
                            let a_g = (1.0 - ps_smoothstep(0.50, 1.04, gd)) * (0.72 + 0.28 * sn);
                            sc = ps_mix3(sc, st_c, a_g * 0.90);
                        }
                        _ => {}
                    }
                    let mx_n = gx.abs();
                    let (my_c, mt_t, lim) = match st.facial {
                        FacialHair::ThinMustache => (0.042 + 0.020 * (mx_n / 0.18).powf(1.4), 0.024, 0.16),
                        FacialHair::HandlebarUp => (
                            0.042 + 0.024 * ((mx_n / 0.20).min(1.0) * std::f32::consts::PI).sin()
                                - 0.095 * (((mx_n - 0.12).max(0.0)) / 0.14).powf(1.5),
                            0.042 * (1.0 - 0.62 * (mx_n / 0.28).clamp(0.0, 1.0)),
                            0.27,
                        ),
                        FacialHair::DroopingMustache => (0.040 + 0.068 * (mx_n / 0.22).powf(1.7), 0.046, 0.23),
                        FacialHair::Walrus | FacialHair::RoyalBeard | FacialHair::MuttonChops => {
                            (0.036 + 0.048 * (mx_n / 0.22).powf(1.6), 0.052, 0.24)
                        }
                        _ => (0.040 + 0.032 * (mx_n / 0.20).powf(1.5), 0.040, 0.21),
                    };
                    if mx_n < lim + 0.025 {
                        let a_m = (1.0 - ps_smoothstep(mt_t * 0.42, mt_t * 1.24, (gy - my_c).abs()))
                            * (1.0 - ps_smoothstep(lim - 0.05, lim, mx_n))
                            * (0.76 + 0.24 * sn);
                        sc = ps_mix3(sc, st_c, a_m * 0.94);
                    }
                }

                // Пенсне (Густав V)
                if st.glasses {
                    for side in [-1.0_f32, 1.0] {
                        let gl_d = ((gx - side * 0.162) / 0.105).hypot((gy + 0.202) / 0.072);
                        let a_rim = 1.0 - ps_smoothstep(0.04, 0.14, (gl_d - 1.0).abs());
                        sc = ps_mix3(sc, [188.0, 168.0, 108.0], a_rim * 0.85);
                    }
                    if gx.abs() < 0.06 && (gy + 0.21).abs() < 0.015 {
                        sc = ps_mix3(sc, [188.0, 168.0, 108.0], 0.88);
                    }
                }

                col = ps_mix3(col, sc, a_head);
            }

            // 7. Естественные волосы по контуру черепа ИЛИ исторический головной убор
            match st.headgear {
                LeaderHeadgear::None => {
                    let h_env_hw = st.head_w * if st.female { 1.22 } else { 1.11 };
                    let h_top_y = if st.female { -0.84 } else { -0.80 };
                    if gy <= -0.10 {
                        let r_y = ((-0.20 - gy) / (-(h_top_y + 0.20))).clamp(0.0, 1.0);
                        let mut outer_hw = h_env_hw * (1.0 - r_y.powf(2.2)).max(0.0).sqrt();
                        if gy > -0.26 {
                            let mix_t = ps_smoothstep(-0.26, -0.10, gy);
                            outer_hw += (st.head_w * 1.01 - outer_hw) * mix_t;
                        }
                        let part_notch = 0.036 * (-((gx - st.part_x) / 0.058).powi(2)).exp();
                        let mut hl_y = -0.45 - st.receding * 0.14 + 0.50 * gx * gx + part_notch;
                        if gx.abs() > 0.29 {
                            let t_s = ps_smoothstep(0.29, 0.40, gx.abs());
                            hl_y += (-0.16 - hl_y) * t_s;
                        }
                        let a_out = 1.0 - ps_smoothstep(outer_hw - 0.025, outer_hw + 0.016, gx.abs());
                        let mut a_in = 1.0 - ps_smoothstep(hl_y - 0.048, hl_y + 0.022, gy);
                        if st.receding > 0.50 && gx.abs() < 0.29 && gy < -0.46 {
                            a_in *= ps_smoothstep(0.16, 0.31, gx.abs());
                        }
                        let a_h = a_out * a_in;
                        if a_h > 0.004 {
                            let ang = (gy + 0.20).atan2(gx);
                            let strand = 0.5 + 0.5 * (ang * 32.0 + ps_noise(gx * 18.0, gy * 18.0, st.seed + 41) * 3.2).sin();
                            let rim = 0.24 * (-((gy - h_top_y - 0.08) / 0.18).powi(2)).exp() * (1.0 - gx.max(0.0));
                            let hl_l = 0.72 + 0.30 * (0.36 - gx * 0.78) + 0.22 * strand + rim;
                            col = ps_mix3(col, ps_mul3(st.hair, hl_l), a_h * 0.97);
                        }
                    }
                }
                LeaderHeadgear::Fez => {
                    if (-0.98..=-0.43).contains(&gy) {
                        let t = (gy + 0.98) / 0.55;
                        let fw = 0.30 + 0.08 * t;
                        let rim_y = -0.45 + 0.036 * gx * gx * 5.0;
                        let a_f = (1.0 - ps_smoothstep(fw - 0.020, fw + 0.020, gx.abs()))
                            * (1.0 - ps_smoothstep(rim_y - 0.014, rim_y + 0.014, gy));
                        if a_f > 0.0 {
                            let fl = 0.68 + 0.44 * (0.35 - gx * 1.15);
                            col = ps_mix3(col, ps_mul3([160.0, 32.0, 36.0], fl), a_f);
                        }
                    }
                    if (0.28..=0.44).contains(&gx) && (-0.94..=-0.44).contains(&gy) {
                        let tx = 0.31 + (gy + 0.94) * 0.20;
                        col = ps_mix3(col, [22.0, 22.0, 26.0], 1.0 - ps_smoothstep(0.028, 0.052, (gx - tx).abs()));
                    }
                }
                LeaderHeadgear::KarakulCap => {
                    if (-1.00..=-0.44).contains(&gy) {
                        let t = (gy + 1.00) / 0.56;
                        let fw = 0.34 + 0.07 * t;
                        let rim_y = -0.46 + 0.03 * gx * gx * 4.5;
                        let a_f = (1.0 - ps_smoothstep(fw - 0.025, fw + 0.025, gx.abs()))
                            * (1.0 - ps_smoothstep(rim_y - 0.015, rim_y + 0.015, gy));
                        if a_f > 0.0 {
                            let curl = ps_noise(px as f32 * 0.55, py as f32 * 0.55, st.seed + 55);
                            let fl = (0.65 + 0.55 * curl) * (0.95 - gx * 0.32);
                            col = ps_mix3(col, ps_mul3([34.0, 32.0, 32.0], fl), a_f);
                            let bd = (gx / 0.068).hypot((gy + 0.72) / 0.095);
                            if bd < 1.1 {
                                col = ps_mix3(col, gold, 1.0 - ps_smoothstep(0.75, 1.05, bd));
                                col = ps_mix3(col, [32.0, 148.0, 88.0], 1.0 - ps_smoothstep(0.35, 0.55, bd));
                            }
                        }
                    }
                }
                LeaderHeadgear::Headwrap => {
                    if (-0.88..=-0.38).contains(&gy) {
                        let r_y = ((-0.46 - gy) / 0.42).clamp(-1.0, 1.0);
                        let hw_w = 0.46 * (1.0 - r_y * r_y * 0.45).max(0.0).sqrt();
                        let rim_y = -0.42 + 0.045 * gx * gx * 4.0;
                        let a_h = (1.0 - ps_smoothstep(hw_w - 0.025, hw_w + 0.020, gx.abs()))
                            * (1.0 - ps_smoothstep(rim_y - 0.015, rim_y + 0.015, gy));
                        if a_h > 0.0 {
                            let fold_w = 0.86 + 0.16 * (gy * 36.0 + gx * 8.0).sin();
                            col = ps_mix3(col, ps_mul3([232.0, 226.0, 214.0], fold_w * (0.98 - gx * 0.25)), a_h);
                        }
                    }
                }
                LeaderHeadgear::MassarTurban => {
                    if (-0.98..=-0.38).contains(&gy) {
                        let d_t = (gx / 0.50).hypot((gy + 0.64) / 0.30);
                        let rim_y = -0.42 + 0.05 * gx * gx * 4.0;
                        let a_t = (1.0 - ps_smoothstep(0.88, 1.04, d_t))
                            * (1.0 - ps_smoothstep(rim_y - 0.015, rim_y + 0.015, gy));
                        if a_t > 0.0 {
                            let stripe = ((gy * 22.0 + gx * 12.0).sin() + 1.0) * 0.5;
                            let base_t = if stripe > 0.66 {
                                gold
                            } else if stripe > 0.33 {
                                [62.0, 96.0, 146.0]
                            } else {
                                [230.0, 226.0, 214.0]
                            };
                            col = ps_mix3(col, ps_mul3(base_t, 0.94 - gx * 0.26), a_t);
                        }
                    }
                }
                LeaderHeadgear::NepaliCrown => {
                    if gy < -0.58 && gx > -0.10 && gx < 0.62 {
                        let pl_d = ((gx - 0.22) / 0.32).hypot((gy + 0.96) / 0.24);
                        let a_pl = 1.0 - ps_smoothstep(0.65, 1.08, pl_d);
                        col = ps_mix3(col, ps_mul3([236.0, 232.0, 218.0], 0.92 + 0.12 * (gx * 34.0).sin()), a_pl * 0.92);
                    }
                    if (-0.86..=-0.42).contains(&gy) {
                        let d_cr = (gx / 0.42).hypot((gy + 0.54) / 0.26);
                        let rim_y = -0.44 + 0.03 * gx * gx * 4.5;
                        let a_cr = (1.0 - ps_smoothstep(0.86, 1.05, d_cr))
                            * (1.0 - ps_smoothstep(rim_y - 0.015, rim_y + 0.015, gy));
                        if a_cr > 0.0 {
                            let gem = 0.5 + 0.5 * (gx * 44.0).cos() * (gy * 32.0).sin();
                            let c_cr = ps_mix3([226.0, 222.0, 210.0], [34.0, 142.0, 92.0], (gem - 0.62).max(0.0) * 2.4);
                            col = ps_mix3(col, ps_mul3(c_cr, 0.96 - gx * 0.22), a_cr);
                        }
                    }
                }
                LeaderHeadgear::QingQueue => {
                    if (-0.78..=-0.38).contains(&gy) && gx.abs() < 0.42 {
                        let stubble = 0.86 + 0.08 * ps_noise(px as f32 * 1.1, py as f32 * 1.1, st.seed + 61);
                        let a_sh = (1.0 - ps_smoothstep(-0.56, -0.42, gy))
                            * (1.0 - ps_smoothstep(head_hw(gy, st.head_w, st.jaw_w) - 0.03, head_hw(gy, st.head_w, st.jaw_w) + 0.01, gx.abs()));
                        col = ps_mix3(col, ps_mul3(skin_shade_base, stubble * 1.15), a_sh * 0.42);
                    }
                    if gy <= -0.52 && gx.abs() < 0.44 {
                        let back_d = ((gx / 0.44).powi(2) + ((gy + 0.62) / 0.24).powi(2)).sqrt();
                        let a_bk = (1.0 - ps_smoothstep(0.84, 1.04, back_d)) * (1.0 - ps_smoothstep(-0.68, -0.54, gy));
                        col = ps_mix3(col, ps_mul3(st.hair, 0.82), a_bk * 0.92);
                    }
                }
            }

            let edge_v = (1.0 - 0.24 * ps_smoothstep(0.82, 1.24, nx.abs().max(ny.abs()))).clamp(0.65, 1.0);
            img.set_pixel(
                px as u32,
                py as u32,
                Color::from_rgba(
                    (col[0] * edge_v).clamp(0.0, 255.0) as u8,
                    (col[1] * edge_v).clamp(0.0, 255.0) as u8,
                    (col[2] * edge_v).clamp(0.0, 255.0) as u8,
                    255,
                ),
            );
        }
    }

    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Linear);
    tex
}

struct PortraitStore {
    cache: HashMap<&'static str, Texture2D>,
    cmd_cache: HashMap<(u32, bool, [u8; 3]), Texture2D>,
}

impl PortraitStore {
    fn new() -> Self {
        Self {
            cache: HashMap::new(),
            cmd_cache: HashMap::new(),
        }
    }

    fn get_or_render(&mut self, tag: &'static str, country_col: [u8; 3]) -> &Texture2D {
        self.cache
            .entry(tag)
            .or_insert_with(|| render_leader_portrait_texture(tag, country_col))
    }

    fn get_or_render_commander(
        &mut self,
        id: u32,
        is_marshal: bool,
        accent: [u8; 3],
    ) -> &Texture2D {
        self.cmd_cache
            .entry((id, is_marshal, accent))
            .or_insert_with(|| render_commander_portrait_texture(id, is_marshal, accent))
    }
}

fn draw_leader_portrait(
    portraits: &mut PortraitStore,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    country_col: [u8; 3],
    tag: &'static str,
) {
    let tex = portraits.get_or_render(tag, country_col);
    draw_rectangle(x, y, w, h, Color::from_rgba(18, 20, 24, 255));
    let ix = x + 2.0;
    let iy = y + 2.0;
    let iw = (w - 4.0).max(1.0);
    let ih = (h - 4.0).max(1.0);
    let tw = tex.width().max(1.0);
    let th = tex.height().max(1.0);
    let target_ratio = iw / ih;
    let tex_ratio = tw / th;
    let src = if tex_ratio > target_ratio {
        let sw = th * target_ratio;
        Rect::new((tw - sw) * 0.5, 0.0, sw, th)
    } else {
        let sh = tw / target_ratio;
        Rect::new(0.0, ((th - sh) * 0.14).max(0.0), tw, sh)
    };
    draw_texture_ex(
        tex,
        ix,
        iy,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(iw, ih)),
            source: Some(src),
            ..Default::default()
        },
    );
    // Двойная бронзовая рамка HoI4 в экранном разрешении
    draw_rectangle_lines(x, y, w, h, 2.0, Color::from_rgba(168, 140, 78, 245));
    draw_rectangle_lines(x + 2.5, y + 2.5, w - 5.0, h - 5.0, 1.0, Color::from_rgba(52, 46, 36, 220));
}

fn draw_conscription_icon(law: ConscriptionLaw, cx: f32, cy: f32, sz: f32, active: bool) {
    let fg = if active { GOLD } else { Color::from_rgba(202, 212, 198, 240) };
    match law {
        ConscriptionLaw::Volunteer => {
            // Одиночный доброволец (фуражка / силуэт)
            draw_circle(cx, cy - sz * 0.16, sz * 0.16, fg);
            draw_rectangle(cx - sz * 0.24, cy + sz * 0.04, sz * 0.48, sz * 0.30, Color::from_rgba(78, 152, 92, 255));
            draw_line(cx - sz * 0.20, cy - sz * 0.26, cx + sz * 0.20, cy - sz * 0.26, 1.8, fg);
        }
        ConscriptionLaw::Limited => {
            // Каска + одна шевронная полоска
            draw_bat_icon(BattalionKind::Infantry, cx, cy - sz * 0.08, sz * 0.78);
            draw_line(cx - sz * 0.22, cy + sz * 0.28, cx, cy + sz * 0.38, 1.8, fg);
            draw_line(cx, cy + sz * 0.38, cx + sz * 0.22, cy + sz * 0.28, 1.8, fg);
        }
        ConscriptionLaw::Extensive => {
            // Две каски рядом — массовый призыв
            draw_bat_icon(BattalionKind::Infantry, cx - sz * 0.18, cy, sz * 0.64);
            draw_bat_icon(BattalionKind::Infantry, cx + sz * 0.18, cy - sz * 0.05, sz * 0.64);
        }
        ConscriptionLaw::ServiceByReq => {
            // Всеобщая мобилизация (красное знамя + звезда)
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.34, sz * 0.68, sz * 0.68, Color::from_rgba(148, 42, 40, 235));
            draw_rectangle_lines(cx - sz * 0.34, cy - sz * 0.34, sz * 0.68, sz * 0.68, 1.4, fg);
            draw_triangle(vec2(cx, cy - sz * 0.22), vec2(cx - sz * 0.18, cy + sz * 0.14), vec2(cx + sz * 0.18, cy + sz * 0.14), fg);
            draw_triangle(vec2(cx, cy + sz * 0.20), vec2(cx - sz * 0.20, cy - sz * 0.08), vec2(cx + sz * 0.20, cy - sz * 0.08), fg);
        }
    }
}

fn draw_economy_icon(law: EconomyLaw, cx: f32, cy: f32, sz: f32, active: bool) {
    let fg = if active { GOLD } else { Color::from_rgba(226, 208, 166, 240) };
    match law {
        EconomyLaw::Civilian => {
            // Гражданский дом / мирная экономика
            let wall = Color::from_rgba(214, 188, 146, 255);
            let roof = Color::from_rgba(168, 86, 58, 255);
            draw_rectangle(cx - sz * 0.28, cy - sz * 0.02, sz * 0.56, sz * 0.38, wall);
            draw_triangle(vec2(cx - sz * 0.36, cy), vec2(cx + sz * 0.36, cy), vec2(cx, cy - sz * 0.34), roof);
            draw_rectangle(cx - sz * 0.08, cy + sz * 0.14, sz * 0.16, sz * 0.22, Color::from_rgba(62, 48, 38, 255));
        }
        EconomyLaw::EarlyMob => {
            // Шестерёнка ранней мобилизации
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::TAU / 6.0;
                draw_circle(cx + a.cos() * sz * 0.26, cy + a.sin() * sz * 0.26, sz * 0.10, fg);
            }
            draw_circle(cx, cy, sz * 0.23, fg);
            draw_circle(cx, cy, sz * 0.10, Color::from_rgba(28, 32, 28, 255));
        }
        EconomyLaw::PartialMob => {
            // Завод + щит
            draw_build_icon(BuildKind::CivFactory, cx - sz * 0.06, cy, sz * 0.78);
            draw_shield_mini_icon(cx + sz * 0.22, cy + sz * 0.16, sz * 0.48, Color::from_rgba(104, 198, 118, 255));
        }
        EconomyLaw::WarEconomy => {
            // Военный завод + красная/золотая молния производства
            draw_build_icon(BuildKind::MilFactory, cx, cy, sz * 0.84);
            draw_circle_lines(cx, cy, sz * 0.38, 1.5, Color::from_rgba(240, 116, 62, 240));
        }
    }
}

fn draw_trade_icon(law: TradeLaw, cx: f32, cy: f32, sz: f32, active: bool) {
    let fg = if active { GOLD } else { Color::from_rgba(156, 214, 238, 240) };
    match law {
        TradeLaw::FreeTrade => {
            // Свободная торговля: глобус + меридианы
            draw_circle_lines(cx, cy, sz * 0.32, 1.5, fg);
            draw_line(cx - sz * 0.32, cy, cx + sz * 0.32, cy, 1.2, fg);
            draw_line(cx, cy - sz * 0.32, cx, cy + sz * 0.32, 1.2, fg);
            draw_circle_lines(cx, cy, sz * 0.16, 1.0, fg);
        }
        TradeLaw::ExportFocus => {
            // Экспортный фокус: ящик + стрелка наружу
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.16, sz * 0.44, sz * 0.44, Color::from_rgba(176, 134, 76, 255));
            draw_line(cx - sz * 0.08, cy + sz * 0.06, cx + sz * 0.32, cy - sz * 0.24, 2.0, fg);
            draw_triangle(vec2(cx + sz * 0.36, cy - sz * 0.28), vec2(cx + sz * 0.18, cy - sz * 0.28), vec2(cx + sz * 0.34, cy - sz * 0.10), fg);
        }
        TradeLaw::LimitedExports => {
            // Ограниченный экспорт: ящик + полоса контроля
            draw_rectangle(cx - sz * 0.28, cy - sz * 0.20, sz * 0.56, sz * 0.48, Color::from_rgba(148, 118, 72, 255));
            draw_rectangle(cx - sz * 0.28, cy - sz * 0.04, sz * 0.56, sz * 0.10, Color::from_rgba(222, 178, 78, 255));
            draw_rectangle_lines(cx - sz * 0.28, cy - sz * 0.20, sz * 0.56, sz * 0.48, 1.2, fg);
        }
        TradeLaw::ClosedEconomy => {
            // Закрытая экономика: замок
            draw_lock_icon(cx, cy + sz * 0.04, sz * 0.80, Color::from_rgba(228, 108, 92, 255));
        }
    }
}

fn draw_designer_mode_icon(mode: u8, cx: f32, cy: f32, sz: f32, col: Color) {
    match mode {
        0 => {
            // Радар / обзор
            draw_circle_lines(cx, cy, sz * 0.36, 1.4, col);
            draw_circle_lines(cx, cy, sz * 0.18, 1.0, col);
            draw_line(cx, cy, cx + sz * 0.28, cy - sz * 0.24, 1.5, col);
            draw_circle(cx, cy, sz * 0.06, GOLD);
        }
        1 => {
            // Якорь (верфь / корабли)
            draw_circle_lines(cx, cy - sz * 0.26, sz * 0.09, 1.4, col);
            draw_line(cx, cy - sz * 0.17, cx, cy + sz * 0.28, 1.9, col);
            draw_line(cx - sz * 0.18, cy - sz * 0.04, cx + sz * 0.18, cy - sz * 0.04, 1.6, col);
            draw_line(cx - sz * 0.28, cy + sz * 0.10, cx, cy + sz * 0.30, 1.8, col);
            draw_line(cx + sz * 0.28, cy + sz * 0.10, cx, cy + sz * 0.30, 1.8, col);
            draw_triangle(vec2(cx - sz * 0.34, cy + sz * 0.06), vec2(cx - sz * 0.22, cy + sz * 0.04), vec2(cx - sz * 0.28, cy + sz * 0.17), col);
            draw_triangle(vec2(cx + sz * 0.34, cy + sz * 0.06), vec2(cx + sz * 0.22, cy + sz * 0.04), vec2(cx + sz * 0.28, cy + sz * 0.17), col);
        }
        _ => {
            // Самолёт (авиация)
            draw_rectangle(cx - sz * 0.42, cy - sz * 0.06, sz * 0.84, sz * 0.12, col);
            draw_rectangle(cx - sz * 0.06, cy - sz * 0.34, sz * 0.12, sz * 0.64, col);
            draw_rectangle(cx - sz * 0.18, cy + sz * 0.22, sz * 0.36, sz * 0.08, col);
            draw_circle(cx, cy - sz * 0.34, sz * 0.06, col);
        }
    }
}

fn draw_mod_slot_icon(is_ship: bool, slot_id: u8, cx: f32, cy: f32, sz: f32, col: Color) {
    let dark = Color::from_rgba(24, 34, 46, 255);
    match (is_ship, slot_id) {
        (true, 0) => {
            // Корпус
            draw_rectangle(cx - sz * 0.36, cy - sz * 0.04, sz * 0.56, sz * 0.18, col);
            draw_triangle(vec2(cx + sz * 0.20, cy - sz * 0.04), vec2(cx + sz * 0.42, cy - sz * 0.04), vec2(cx + sz * 0.20, cy + sz * 0.14), col);
            draw_line(cx - sz * 0.42, cy + sz * 0.20, cx + sz * 0.42, cy + sz * 0.20, 1.3, Color::from_rgba(88, 188, 232, 220));
        }
        (true, 1) => {
            // Башня ГК
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.06, sz * 0.42, sz * 0.22, col);
            draw_line(cx + sz * 0.12, cy - sz * 0.01, cx + sz * 0.42, cy - sz * 0.12, 1.8, WHITE);
            draw_line(cx + sz * 0.12, cy + sz * 0.09, cx + sz * 0.42, cy - sz * 0.02, 1.8, WHITE);
        }
        (true, 2) => {
            // Торпеды / доп. оружие
            draw_rectangle(cx - sz * 0.34, cy - sz * 0.08, sz * 0.56, sz * 0.16, col);
            draw_triangle(vec2(cx + sz * 0.22, cy - sz * 0.08), vec2(cx + sz * 0.42, cy), vec2(cx + sz * 0.22, cy + sz * 0.08), ORANGE);
            draw_line(cx - sz * 0.42, cy - sz * 0.12, cx - sz * 0.32, cy, 1.2, SKYBLUE);
            draw_line(cx - sz * 0.42, cy + sz * 0.12, cx - sz * 0.32, cy, 1.2, SKYBLUE);
        }
        (true, 3) => {
            // Бронепояс (щит)
            draw_triangle(vec2(cx, cy - sz * 0.34), vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), col);
            draw_triangle(vec2(cx - sz * 0.30, cy - sz * 0.14), vec2(cx + sz * 0.30, cy - sz * 0.14), vec2(cx, cy + sz * 0.34), Color::from_rgba(128, 162, 194, 255));
        }
        (true, 4) | (false, 2) => {
            // Двигатель / турбина
            draw_circle(cx, cy, sz * 0.26, col);
            draw_circle(cx, cy, sz * 0.12, dark);
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                draw_line(cx + a.cos() * sz * 0.22, cy + a.sin() * sz * 0.22, cx + a.cos() * sz * 0.36, cy + a.sin() * sz * 0.36, 2.2, col);
            }
        }
        (true, _) => {
            // Спец. модуль / дальномер
            draw_circle_lines(cx, cy, sz * 0.28, 1.4, col);
            draw_line(cx - sz * 0.34, cy, cx + sz * 0.34, cy, 1.1, col);
            draw_line(cx, cy - sz * 0.34, cx, cy + sz * 0.34, 1.1, col);
            draw_circle(cx, cy, sz * 0.08, GOLD);
        }
        (false, 0) => draw_designer_mode_icon(2, cx, cy, sz, col),
        (false, 1) => {
            // Вооружение авиа
            draw_rectangle(cx - sz * 0.30, cy - sz * 0.10, sz * 0.44, sz * 0.20, col);
            draw_triangle(vec2(cx + sz * 0.14, cy - sz * 0.10), vec2(cx + sz * 0.38, cy), vec2(cx + sz * 0.14, cy + sz * 0.10), ORANGE);
            draw_line(cx - sz * 0.30, cy - sz * 0.10, cx - sz * 0.42, cy - sz * 0.22, 1.4, col);
            draw_line(cx - sz * 0.30, cy + sz * 0.10, cx - sz * 0.42, cy + sz * 0.22, 1.4, col);
        }
        (false, _) => {
            // Защита / баки / камера
            draw_rectangle(cx - sz * 0.28, cy - sz * 0.22, sz * 0.56, sz * 0.44, col);
            draw_rectangle_lines(cx - sz * 0.28, cy - sz * 0.22, sz * 0.56, sz * 0.44, 1.1, WHITE);
            draw_circle(cx, cy, sz * 0.12, SKYBLUE);
        }
    }
}

fn draw_ship_blueprint(x: f32, y: f32, w: f32, h: f32, tpl: &ShipTemplate) {
    // Глубокий фон чертежа HoI4 Man the Guns
    draw_rectangle(x, y, w, h, Color::from_rgba(11, 24, 38, 255));
    let grid_c = Color::from_rgba(36, 78, 112, 85);
    let grid_sub = Color::from_rgba(26, 56, 82, 48);
    for i in 1..16 {
        let gx = x + w * (i as f32 / 16.0);
        draw_line(gx, y, gx, y + h, if i % 4 == 0 { 1.1 } else { 0.7 }, if i % 4 == 0 { grid_c } else { grid_sub });
    }
    for j in 1..6 {
        let gy = y + h * (j as f32 / 6.0);
        draw_line(x, gy, x + w, gy, if j == 3 { 1.1 } else { 0.7 }, if j == 3 { grid_c } else { grid_sub });
    }
    // Угловые рамки чертежа
    let br_c = Color::from_rgba(104, 196, 232, 220);
    for (cx, cy, dx, dy) in [
        (x + 3.0, y + 3.0, 10.0, 10.0),
        (x + w - 3.0, y + 3.0, -10.0, 10.0),
        (x + 3.0, y + h - 3.0, 10.0, -10.0),
        (x + w - 3.0, y + h - 3.0, -10.0, -10.0),
    ] {
        draw_line(cx, cy, cx + dx, cy, 1.6, br_c);
        draw_line(cx, cy, cx, cy + dy, 1.6, br_c);
    }

    let cy = y + h * 0.66;
    let hull_col = Color::from_rgba(118, 152, 182, 255);
    let hull_dark = Color::from_rgba(58, 78, 98, 255);
    let deck_col = Color::from_rgba(176, 202, 224, 255);
    let steel_hi = Color::from_rgba(222, 236, 248, 255);
    let gun_col = Color::from_rgba(242, 204, 112, 255);

    let (hl, hh) = match tpl.hull {
        ShipKind::Destroyer => (w * 0.62, h * 0.14),
        ShipKind::Cruiser => (w * 0.76, h * 0.17),
        ShipKind::Battleship => (w * 0.86, h * 0.21),
    };
    let lx = x + (w - hl) * 0.5;
    // Отражение / вода
    draw_rectangle(x + 2.0, cy + hh, w - 4.0, y + h - (cy + hh) - 2.0, Color::from_rgba(16, 42, 66, 165));
    // Подводная часть (красная грунтовка)
    draw_rectangle(lx + hl * 0.06, cy + hh * 0.72, hl * 0.86, hh * 0.36, Color::from_rgba(132, 54, 52, 230));
    // Основной борт и полубак
    draw_rectangle(lx + hl * 0.07, cy, hl * 0.82, hh * 0.76, hull_col);
    draw_rectangle(lx + hl * 0.66, cy - hh * 0.18, hl * 0.23, hh * 0.20, hull_col);
    // Острый клиперный нос
    draw_triangle(
        vec2(lx + hl * 0.89, cy - hh * 0.18),
        vec2(lx + hl * 1.02, cy - hh * 0.18),
        vec2(lx + hl * 0.90, cy + hh),
        hull_col,
    );
    draw_triangle(
        vec2(lx + hl * 0.89, cy - hh * 0.18),
        vec2(lx + hl * 0.99, cy - hh * 0.18),
        vec2(lx + hl * 0.89, cy),
        deck_col,
    );
    // Скруглённая корма
    draw_triangle(
        vec2(lx, cy + hh * 0.10),
        vec2(lx + hl * 0.07, cy),
        vec2(lx + hl * 0.07, cy + hh),
        hull_dark,
    );
    // Верхняя палуба (светлая кромка)
    draw_line(lx + hl * 0.06, cy, lx + hl * 0.66, cy, 1.5, steel_hi);
    draw_line(lx + hl * 0.66, cy - hh * 0.18, lx + hl * 1.02, cy - hh * 0.18, 1.5, steel_hi);
    // Бронепояс
    if tpl.armor != ShipArmor::Unarmored {
        let ac = if tpl.armor == ShipArmor::DreadnoughtBelt {
            Color::from_rgba(242, 178, 68, 255)
        } else {
            Color::from_rgba(116, 212, 236, 255)
        };
        draw_rectangle(lx + hl * 0.16, cy + hh * 0.34, hl * 0.62, hh * 0.28, ac);
        draw_rectangle_lines(lx + hl * 0.16, cy + hh * 0.34, hl * 0.62, hh * 0.28, 0.9, Color::from_rgba(255, 255, 255, 130));
    }
    // Иллюминаторы
    for pi in 0..7 {
        let px = lx + hl * (0.14 + pi as f32 * 0.095);
        draw_circle(px, cy + hh * 0.20, 1.3, Color::from_rgba(246, 232, 168, 180));
    }
    // Многоярусная надстройка (мостик)
    draw_rectangle(lx + hl * 0.31, cy - h * 0.14, hl * 0.32, h * 0.14, deck_col);
    draw_rectangle(lx + hl * 0.44, cy - h * 0.28, hl * 0.13, h * 0.15, deck_col);
    draw_rectangle(lx + hl * 0.47, cy - h * 0.36, hl * 0.08, h * 0.08, steel_hi);
    draw_line(lx + hl * 0.42, cy - h * 0.29, lx + hl * 0.59, cy - h * 0.29, 1.2, hull_dark);
    // Трубы (по мощности двигателя) + лёгкий дым
    let funnels = match tpl.engine {
        ShipEngine::SteamI => 1,
        ShipEngine::TurbineII => 2,
        ShipEngine::SuperTurbineIII => 3,
    };
    for fi in 0..funnels {
        let fx = lx + hl * (0.34 + fi as f32 * 0.068);
        draw_rectangle(fx, cy - h * 0.34, hl * 0.042, h * 0.20, Color::from_rgba(92, 108, 126, 255));
        draw_rectangle(fx, cy - h * 0.35, hl * 0.042, h * 0.04, Color::from_rgba(42, 48, 56, 255));
        draw_circle(fx - 2.0, cy - h * 0.39, 3.2, Color::from_rgba(196, 212, 224, 48));
        draw_circle(fx - 7.0, cy - h * 0.43, 4.4, Color::from_rgba(196, 212, 224, 30));
    }
    // Мачта с СУО / дальномером
    let mx = lx + hl * 0.54;
    draw_line(mx, cy - h * 0.28, mx, cy - h * 0.52, 1.8, steel_hi);
    draw_line(mx - 4.0, cy - h * 0.14, mx, cy - h * 0.46, 1.0, hull_col);
    if tpl.spec == ShipSpec::FireControl {
        draw_line(mx - 9.0, cy - h * 0.46, mx + 9.0, cy - h * 0.46, 2.2, GOLD);
        draw_circle(mx, cy - h * 0.52, 2.2, GOLD);
    } else {
        draw_line(mx - 6.0, cy - h * 0.44, mx + 6.0, cy - h * 0.44, 1.2, steel_hi);
    }
    // Башни главного калибра (сдвоенные стволы!)
    let (turrets, barrel_len, barrel_w) = match tpl.gun {
        ShipGun::Light102 => (1, hl * 0.09, 1.6),
        ShipGun::Medium152 => (2, hl * 0.11, 2.0),
        ShipGun::Heavy305 => (3, hl * 0.13, 2.5),
    };
    let positions = [0.71f32, 0.17f32, 0.61f32];
    for ti in 0..turrets {
        let tx = lx + hl * positions[ti];
        let ty = if ti == 0 { cy - hh * 0.18 - h * 0.09 } else { cy - h * 0.09 };
        let dir = if ti == 1 { -1.0 } else { 1.0 };
        draw_rectangle(tx, ty, hl * 0.085, h * 0.09, gun_col);
        draw_rectangle_lines(tx, ty, hl * 0.085, h * 0.09, 0.8, hull_dark);
        draw_line(tx + hl * 0.042, ty + 2.5, tx + hl * 0.042 + dir * barrel_len, ty - 1.5, barrel_w, steel_hi);
        draw_line(tx + hl * 0.042, ty + 5.5, tx + hl * 0.042 + dir * barrel_len, ty + 1.5, barrel_w, steel_hi);
    }
    // Торпедный / ПВО значок на палубе
    if tpl.aux == ShipAux::Torpedoes {
        draw_rectangle(lx + hl * 0.27, cy - 5.0, hl * 0.055, 5.0, Color::from_rgba(98, 224, 242, 255));
    } else if tpl.aux == ShipAux::AntiAir {
        draw_line(lx + hl * 0.30, cy - 2.0, lx + hl * 0.33, cy - 11.0, 1.6, Color::from_rgba(248, 212, 108, 255));
    }
    // Бурун у носа и ватерлиния
    draw_line(x + 4.0, cy + hh + 1.5, x + w - 4.0, cy + hh + 1.5, 2.0, Color::from_rgba(78, 186, 242, 210));
    draw_line(lx + hl * 0.88, cy + hh + 1.0, lx + hl * 1.04, cy + hh - 3.5, 2.0, Color::from_rgba(218, 244, 255, 195));
    draw_rectangle_lines(x, y, w, h, 1.3, Color::from_rgba(86, 174, 226, 235));
}

fn draw_air_blueprint(x: f32, y: f32, w: f32, h: f32, tpl: &AirTemplate) {
    // Чертёж HoI4 By Blood Alone
    draw_rectangle(x, y, w, h, Color::from_rgba(16, 20, 38, 255));
    let grid_c = Color::from_rgba(64, 78, 128, 80);
    let grid_sub = Color::from_rgba(44, 54, 92, 46);
    for i in 1..16 {
        let gx = x + w * (i as f32 / 16.0);
        draw_line(gx, y, gx, y + h, if i % 4 == 0 { 1.1 } else { 0.7 }, if i % 4 == 0 { grid_c } else { grid_sub });
    }
    for j in 1..6 {
        let gy = y + h * (j as f32 / 6.0);
        draw_line(x, gy, x + w, gy, if j == 3 { 1.1 } else { 0.7 }, if j == 3 { grid_c } else { grid_sub });
    }
    let cx = x + w * 0.5;
    let cy = y + h * 0.52;
    draw_circle_lines(cx, cy, h * 0.42, 0.9, Color::from_rgba(132, 114, 212, 70));
    draw_circle_lines(cx, cy, h * 0.24, 0.8, Color::from_rgba(132, 114, 212, 55));

    let br_c = Color::from_rgba(176, 138, 244, 220);
    for (ox, oy, dx, dy) in [
        (x + 3.0, y + 3.0, 10.0, 10.0),
        (x + w - 3.0, y + 3.0, -10.0, 10.0),
        (x + 3.0, y + h - 3.0, 10.0, -10.0),
        (x + w - 3.0, y + h - 3.0, -10.0, -10.0),
    ] {
        draw_line(ox, oy, ox + dx, oy, 1.6, br_c);
        draw_line(ox, oy, ox, oy + dy, 1.6, br_c);
    }

    let body_col = Color::from_rgba(198, 212, 232, 255);
    let body_d = Color::from_rgba(92, 108, 132, 255);
    let wing_col = Color::from_rgba(148, 182, 228, 255);
    let wing_hi = Color::from_rgba(218, 234, 252, 210);
    let canopy_c = Color::from_rgba(98, 212, 248, 240);
    let roundel_out = Color::from_rgba(82, 152, 224, 240);
    let roundel_in = Color::from_rgba(232, 92, 86, 240);
    let wep_col = Color::from_rgba(248, 198, 78, 255);

    match tpl.frame {
        AirframeKind::Biplane => {
            // Детальный силуэт истребителя сверху (сужающиеся крылья, кабина, кок винта, знаки)
            draw_rectangle(cx - w * 0.34, cy - h * 0.14, w * 0.68, h * 0.17, wing_col);
            draw_triangle(vec2(cx - w * 0.34, cy - h * 0.14), vec2(cx - w * 0.39, cy - h * 0.04), vec2(cx - w * 0.34, cy + h * 0.03), wing_col);
            draw_triangle(vec2(cx + w * 0.34, cy - h * 0.14), vec2(cx + w * 0.39, cy - h * 0.04), vec2(cx + w * 0.34, cy + h * 0.03), wing_col);
            draw_line(cx - w * 0.34, cy - h * 0.14, cx + w * 0.34, cy - h * 0.14, 1.4, wing_hi);
            // Опознавательные знаки
            draw_circle(cx - w * 0.22, cy - h * 0.055, h * 0.06, roundel_out);
            draw_circle(cx - w * 0.22, cy - h * 0.055, h * 0.028, roundel_in);
            draw_circle(cx + w * 0.22, cy - h * 0.055, h * 0.06, roundel_out);
            draw_circle(cx + w * 0.22, cy - h * 0.055, h * 0.028, roundel_in);
            // Хвостовое оперение
            draw_rectangle(cx - w * 0.15, cy + h * 0.25, w * 0.30, h * 0.10, wing_col);
            draw_line(cx - w * 0.15, cy + h * 0.25, cx + w * 0.15, cy + h * 0.25, 1.1, wing_hi);
            // Фюзеляж и кок
            draw_rectangle(cx - w * 0.042, cy - h * 0.30, w * 0.084, h * 0.62, body_col);
            draw_triangle(vec2(cx - w * 0.042, cy + h * 0.32), vec2(cx + w * 0.042, cy + h * 0.32), vec2(cx, cy + h * 0.42), body_col);
            draw_circle(cx, cy - h * 0.30, w * 0.042, body_d);
            // Кабина и пропеллер
            draw_circle(cx, cy - h * 0.02, h * 0.055, canopy_c);
            draw_line(cx - w * 0.11, cy - h * 0.35, cx + w * 0.11, cy - h * 0.35, 2.6, GOLD);
            draw_line(cx - w * 0.08, cy - h * 0.35, cx + w * 0.08, cy - h * 0.35, 1.0, WHITE);
        }
        AirframeKind::HeavyPlane => {
            // Двухмоторный тяжёлый бомбардировщик
            draw_rectangle(cx - w * 0.42, cy - h * 0.13, w * 0.84, h * 0.18, wing_col);
            draw_line(cx - w * 0.42, cy - h * 0.13, cx + w * 0.42, cy - h * 0.13, 1.5, wing_hi);
            draw_circle(cx - w * 0.32, cy - h * 0.04, h * 0.06, roundel_out);
            draw_circle(cx - w * 0.32, cy - h * 0.04, h * 0.028, roundel_in);
            draw_circle(cx + w * 0.32, cy - h * 0.04, h * 0.06, roundel_out);
            draw_circle(cx + w * 0.32, cy - h * 0.04, h * 0.028, roundel_in);
            // Два двигателя с пропеллерами
            for sx in [-1.0f32, 1.0] {
                let nx = cx + sx * w * 0.18;
                draw_rectangle(nx - w * 0.032, cy - h * 0.24, w * 0.064, h * 0.23, body_d);
                draw_line(nx - w * 0.075, cy - h * 0.26, nx + w * 0.075, cy - h * 0.26, 2.2, GOLD);
            }
            // Хвост и фюзеляж
            draw_rectangle(cx - w * 0.18, cy + h * 0.26, w * 0.36, h * 0.10, wing_col);
            draw_rectangle(cx - w * 0.055, cy - h * 0.30, w * 0.11, h * 0.68, body_col);
            draw_circle(cx, cy - h * 0.22, h * 0.06, canopy_c);
            draw_circle(cx, cy + h * 0.08, h * 0.042, body_d);
        }
        AirframeKind::Zeppelin => {
            // Жёсткий дирижабль с продольными шпангоутами, гондолой и хвостовыми стабилизаторами
            draw_rectangle(cx - w * 0.34, cy - h * 0.22, w * 0.68, h * 0.42, body_col);
            draw_circle(cx - w * 0.34, cy - h * 0.01, h * 0.21, body_col);
            draw_circle(cx + w * 0.34, cy - h * 0.01, h * 0.21, body_col);
            for ri in [-0.14f32, -0.04, 0.06, 0.16] {
                draw_line(cx - w * 0.36, cy + h * ri, cx + w * 0.36, cy + h * ri, 0.8, Color::from_rgba(92, 108, 134, 145));
            }
            draw_rectangle(cx - w * 0.12, cy + h * 0.19, w * 0.24, h * 0.11, body_d);
            draw_triangle(vec2(cx - w * 0.36, cy - h * 0.20), vec2(cx - w * 0.20, cy - h * 0.20), vec2(cx - w * 0.38, cy - h * 0.38), wing_col);
            draw_triangle(vec2(cx - w * 0.36, cy + h * 0.18), vec2(cx - w * 0.20, cy + h * 0.18), vec2(cx - w * 0.38, cy + h * 0.36), wing_col);
        }
    }
    // Подвесное вооружение
    match tpl.weapon {
        AirWeapon::SingleMg | AirWeapon::TwinMg => {
            draw_line(cx - 6.0, cy - h * 0.24, cx - 6.0, cy - h * 0.44, 2.0, wep_col);
            if tpl.weapon == AirWeapon::TwinMg {
                draw_line(cx + 6.0, cy - h * 0.24, cx + 6.0, cy - h * 0.44, 2.0, wep_col);
            }
        }
        AirWeapon::LightBombs | AirWeapon::HeavyBombs => {
            let cnt = if tpl.weapon == AirWeapon::HeavyBombs { 4 } else { 2 };
            let span = (cnt - 1) as f32 * 14.0;
            for bi in 0..cnt {
                let bx = cx - span * 0.5 + bi as f32 * 14.0;
                draw_circle(bx, cy + h * 0.06, 4.2, wep_col);
                draw_circle(bx, cy + h * 0.06, 2.0, Color::from_rgba(242, 98, 68, 255));
            }
        }
    }
    draw_rectangle_lines(x, y, w, h, 1.3, Color::from_rgba(164, 132, 236, 235));
}


fn draw_country_flag_box(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    col: [u8; 3],
    tag: &str,
    selected: bool,
    s: f32,
    font: Option<&Font>,
) {
    let c_main = Color::from_rgba(col[0], col[1], col[2], 255);
    let c_dark = Color::from_rgba(
        (col[0] as f32 * 0.55) as u8,
        (col[1] as f32 * 0.55) as u8,
        (col[2] as f32 * 0.55) as u8,
        255,
    );
    let c_light = Color::from_rgba(
        (col[0] as u16 + 50).min(255) as u8,
        (col[1] as u16 + 50).min(255) as u8,
        (col[2] as u16 + 50).min(255) as u8,
        255,
    );
    draw_rectangle(x, y, w, h, c_main);
    draw_rectangle(x, y, w, h * 0.30, c_light);
    draw_rectangle(x, y + h * 0.70, w, h * 0.30, c_dark);
    draw_rectangle(x, y + h * 0.30, w, h * 0.40, Color::from_rgba(14, 17, 22, 165));
    let font_sz = (h * 0.54).clamp(8.5 * s, 14.5 * s);
    let tx = x + (w - tag.chars().count() as f32 * font_sz * 0.56).max(2.0 * s) * 0.5;
    draw_txt(tag, tx, y + h * 0.67, font_sz, WHITE, font);
    draw_rectangle_lines(
        x,
        y,
        w,
        h,
        if selected { 2.0 * s } else { 1.0 * s },
        if selected { GOLD } else { Color::from_rgba(128, 114, 78, 220) },
    );
}

fn draw_terrain_preview(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    terrain: u8,
    coastal: bool,
    supplied: bool,
    s: f32,
    font: Option<&Font>,
) {
    match terrain {
        2 => {
            // Альпийские горы со снежными вершинами
            draw_rectangle(x, y, w, h, Color::from_rgba(88, 108, 132, 255));
            draw_rectangle(x, y + h * 0.34, w, h * 0.66, Color::from_rgba(122, 136, 152, 255));
            // Дальние склоны
            draw_triangle(vec2(x - 2.0, y + h), vec2(x + w * 0.28, y + h * 0.22), vec2(x + w * 0.62, y + h), Color::from_rgba(78, 84, 92, 255));
            draw_triangle(vec2(x + w * 0.16, y + h * 0.48), vec2(x + w * 0.28, y + h * 0.22), vec2(x + w * 0.40, y + h * 0.48), Color::from_rgba(232, 238, 246, 255));
            // Главный пик
            draw_triangle(vec2(x + w * 0.30, y + h), vec2(x + w * 0.66, y + h * 0.14), vec2(x + w + 2.0, y + h), Color::from_rgba(92, 86, 80, 255));
            draw_triangle(vec2(x + w * 0.50, y + h * 0.46), vec2(x + w * 0.66, y + h * 0.14), vec2(x + w * 0.80, y + h * 0.46), Color::from_rgba(242, 246, 252, 255));
            // Тёмное предгорье
            draw_rectangle(x, y + h * 0.80, w, h * 0.20, Color::from_rgba(44, 62, 42, 255));
        }
        1 => {
            // Хвойный лес
            draw_rectangle(x, y, w, h, Color::from_rgba(116, 138, 136, 255));
            draw_rectangle(x, y + h * 0.50, w, h * 0.50, Color::from_rgba(44, 78, 42, 255));
            draw_rectangle(x, y + h * 0.72, w, h * 0.28, Color::from_rgba(32, 60, 32, 255));
            for i in 0..6 {
                let tx = x + w * (0.09 + i as f32 * 0.165);
                let top_y = y + h * (if i % 2 == 0 { 0.28 } else { 0.38 });
                let col = if i % 2 == 0 { Color::from_rgba(24, 58, 30, 255) } else { Color::from_rgba(34, 74, 38, 255) };
                draw_triangle(vec2(tx, top_y), vec2(tx - 9.0 * s, y + h * 0.84), vec2(tx + 9.0 * s, y + h * 0.84), col);
            }
        }
        4 => {
            // Тропические джунгли с рекой
            draw_rectangle(x, y, w, h, Color::from_rgba(78, 128, 108, 255));
            draw_rectangle(x, y + h * 0.44, w, h * 0.56, Color::from_rgba(28, 72, 36, 255));
            for i in 0..5 {
                let cx = x + w * (0.12 + i as f32 * 0.20);
                let cy = y + h * (if i % 2 == 0 { 0.48 } else { 0.56 });
                draw_circle(cx, cy, 13.0 * s, Color::from_rgba(22, 62, 28, 255));
                draw_circle(cx - 2.0 * s, cy - 2.0 * s, 9.0 * s, Color::from_rgba(40, 96, 42, 255));
            }
            draw_line(x + w * 0.12, y + h * 0.94, x + w * 0.86, y + h * 0.72, 3.0 * s, Color::from_rgba(62, 134, 152, 235));
        }
        3 => {
            // Пустыня и барханы
            draw_rectangle(x, y, w, h, Color::from_rgba(164, 178, 186, 255));
            draw_rectangle(x, y + h * 0.28, w, h * 0.24, Color::from_rgba(218, 198, 156, 255));
            draw_circle(x + w * 0.78, y + h * 0.26, 7.5 * s, Color::from_rgba(248, 234, 178, 240));
            draw_triangle(vec2(x, y + h), vec2(x + w * 0.34, y + h * 0.48), vec2(x + w * 0.86, y + h), Color::from_rgba(196, 158, 92, 255));
            draw_triangle(vec2(x + w * 0.32, y + h), vec2(x + w * 0.76, y + h * 0.54), vec2(x + w, y + h), Color::from_rgba(170, 130, 72, 255));
            draw_rectangle(x, y + h * 0.84, w, h * 0.16, Color::from_rgba(148, 112, 62, 255));
        }
        _ => {
            // Равнины / поля
            draw_rectangle(x, y, w, h, Color::from_rgba(118, 162, 198, 255));
            draw_rectangle(x, y + h * 0.38, w, h * 0.16, Color::from_rgba(164, 194, 210, 255));
            draw_rectangle(x, y + h * 0.50, w, h * 0.50, Color::from_rgba(92, 134, 68, 255));
            draw_rectangle(x, y + h * 0.68, w, h * 0.32, Color::from_rgba(128, 146, 72, 255));
            draw_line(x, y + h * 0.90, x + w, y + h * 0.60, 2.2 * s, Color::from_rgba(176, 156, 118, 220));
        }
    }

    if coastal {
        draw_rectangle(x, y + h * 0.84, w, h * 0.16, Color::from_rgba(32, 92, 142, 240));
        draw_line(x, y + h * 0.84, x + w, y + h * 0.84, 1.0 * s, Color::from_rgba(130, 198, 232, 220));
    }

    // Плашка названия местности сверху слева
    draw_rectangle(x + 2.0 * s, y + 2.0 * s, 56.0 * s, 12.5 * s, Color::from_rgba(14, 18, 16, 200));
    draw_txt(terrain_name(terrain), x + 5.0 * s, y + 11.2 * s, 9.0 * s, WHITE, font);

    // Компактный значок снабжения / котла снизу слева
    let sup_col = if supplied {
        Color::from_rgba(88, 216, 108, 245)
    } else {
        Color::from_rgba(232, 74, 68, 245)
    };
    draw_rectangle(x + 2.0 * s, y + h - 13.0 * s, if supplied { 38.0 * s } else { 44.0 * s }, 11.0 * s, Color::from_rgba(14, 18, 16, 215));
    draw_circle(x + 7.5 * s, y + h - 7.5 * s, 2.8 * s, sup_col);
    draw_txt(if supplied { "СНБ" } else { "КОТЁЛ" }, x + 12.5 * s, y + h - 4.0 * s, 8.2 * s, sup_col, font);

    draw_rectangle_lines(x, y, w, h, 1.2 * s, Color::from_rgba(128, 118, 86, 235));
}

fn draw_lock_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_circle_lines(cx, cy - sz * 0.14, sz * 0.20, (sz * 0.10).max(1.0), col);
    draw_rectangle(cx - sz * 0.28, cy - sz * 0.08, sz * 0.56, sz * 0.44, col);
    draw_circle(cx, cy + sz * 0.12, sz * 0.08, Color::from_rgba(20, 24, 22, 255));
}

fn draw_fist_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_rectangle(cx - sz * 0.28, cy - sz * 0.24, sz * 0.56, sz * 0.36, col);
    draw_rectangle(cx - sz * 0.20, cy + sz * 0.10, sz * 0.40, sz * 0.22, col);
    draw_line(cx - sz * 0.10, cy - sz * 0.24, cx - sz * 0.10, cy - sz * 0.02, 1.0, Color::from_rgba(20, 22, 20, 220));
    draw_line(cx + sz * 0.10, cy - sz * 0.24, cx + sz * 0.10, cy - sz * 0.02, 1.0, Color::from_rgba(20, 22, 20, 220));
}

fn draw_mini_flag_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_line(cx - sz * 0.26, cy - sz * 0.34, cx - sz * 0.26, cy + sz * 0.36, 1.4, Color::from_rgba(208, 206, 198, 245));
    draw_rectangle(cx - sz * 0.24, cy - sz * 0.32, sz * 0.56, sz * 0.34, col);
}

fn draw_anchor_mini_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_circle_lines(cx, cy - sz * 0.22, sz * 0.11, 1.2, col);
    draw_line(cx, cy - sz * 0.12, cx, cy + sz * 0.30, 1.5, col);
    draw_line(cx - sz * 0.22, cy - sz * 0.02, cx + sz * 0.22, cy - sz * 0.02, 1.3, col);
    draw_line(cx - sz * 0.26, cy + sz * 0.14, cx, cy + sz * 0.32, 1.5, col);
    draw_line(cx + sz * 0.26, cy + sz * 0.14, cx, cy + sz * 0.32, 1.5, col);
}

fn draw_shield_mini_icon(cx: f32, cy: f32, sz: f32, col: Color) {
    draw_rectangle(cx - sz * 0.28, cy - sz * 0.32, sz * 0.56, sz * 0.34, col);
    draw_triangle(
        vec2(cx - sz * 0.28, cy + sz * 0.02),
        vec2(cx + sz * 0.28, cy + sz * 0.02),
        vec2(cx, cy + sz * 0.36),
        col,
    );
}

fn short_city_label(name: &str) -> &str {
    let picked = if let Some((left, right)) = name.split_once(" и ") {
        let is_region_prefix = left.starts_with("Северн")
            || left.starts_with("Южн")
            || left.starts_with("Западн")
            || left.starts_with("Восточн")
            || left.starts_with("Центральн")
            || left.starts_with("Нижн")
            || left.starts_with("Верхн")
            || left.starts_with("Внутренн")
            || left.starts_with("Дальн");
        if is_region_prefix { right } else { left }
    } else {
        name
    };
    picked.split(" (").next().unwrap_or(picked)
}

fn draw_other_countries_silhouette(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x, y, w, h, Color::from_rgba(24, 28, 34, 255));
    draw_rectangle(x + 2.0, y + 2.0, w - 4.0, h - 4.0, Color::from_rgba(38, 42, 48, 255));
    let cx = x + w * 0.5;
    let sil = Color::from_rgba(16, 18, 22, 245);
    draw_rectangle(x + w * 0.14, y + h * 0.64, w * 0.72, h * 0.34, sil);
    draw_circle(cx, y + h * 0.64, w * 0.36, sil);
    draw_rectangle(cx - w * 0.10, y + h * 0.50, w * 0.20, h * 0.16, sil);
    draw_circle(cx, y + h * 0.36, w * 0.22, sil);
    draw_rectangle_lines(x, y, w, h, 1.5, Color::from_rgba(130, 120, 92, 220));
}

fn draw_loading_screen(progress: f32, status: &str, quote: &str, font: Option<&Font>) {
    let sw = screen_width();
    let sh = screen_height();
    let s = ui_scale();

    clear_background(Color::from_rgba(14, 21, 32, 255));
    let grid_step = (36.0 * s).max(20.0);
    let grid_col = Color::from_rgba(26, 38, 56, 155);
    let mut gx = 0.0;
    while gx < sw {
        draw_line(gx, 0.0, gx, sh, 1.0, grid_col);
        gx += grid_step;
    }
    let mut gy = 0.0;
    while gy < sh {
        draw_line(0.0, gy, sw, gy, 1.0, grid_col);
        gy += grid_step;
    }

    let pad = 12.0 * s;
    draw_rectangle_lines(pad, pad, sw - pad * 2.0, sh - pad * 2.0, 1.8 * s, Color::from_rgba(168, 138, 72, 200));

    let cx = sw * 0.5;
    let cy = sh * 0.38;
    let r = (sh * 0.19).min(sw * 0.16).clamp(48.0, 125.0);

    draw_circle(cx, cy, r, Color::from_rgba(24, 38, 56, 235));
    draw_circle_lines(cx, cy, r, 2.5 * s, Color::from_rgba(196, 160, 74, 240));
    draw_circle_lines(cx, cy, r * 0.72, 1.2 * s, Color::from_rgba(104, 134, 164, 140));
    draw_line(cx - r * 1.15, cy, cx + r * 1.15, cy, 1.4 * s, Color::from_rgba(186, 152, 72, 165));
    draw_line(cx, cy - r * 1.15, cx, cy + r * 1.15, 1.4 * s, Color::from_rgba(186, 152, 72, 165));

    let cannon = Color::from_rgba(148, 162, 178, 255);
    draw_line(cx - r * 0.92, cy - r * 0.78, cx + r * 0.92, cy + r * 0.78, (r * 0.14).max(5.0), cannon);
    draw_line(cx + r * 0.92, cy - r * 0.78, cx - r * 0.92, cy + r * 0.78, (r * 0.14).max(5.0), cannon);

    let sw_sh = r * 0.88;
    let sh_sh = r * 0.96;
    draw_rectangle(cx - sw_sh * 0.5, cy - sh_sh * 0.48, sw_sh * 0.5, sh_sh * 0.48, Color::from_rgba(142, 32, 38, 255));
    draw_rectangle(cx, cy - sh_sh * 0.48, sw_sh * 0.5, sh_sh * 0.48, Color::from_rgba(32, 58, 96, 255));
    draw_rectangle(cx - sw_sh * 0.5, cy, sw_sh * 0.5, sh_sh * 0.34, Color::from_rgba(32, 58, 96, 255));
    draw_rectangle(cx, cy, sw_sh * 0.5, sh_sh * 0.34, Color::from_rgba(142, 32, 38, 255));
    draw_triangle(
        vec2(cx - sw_sh * 0.5, cy + sh_sh * 0.34),
        vec2(cx + sw_sh * 0.5, cy + sh_sh * 0.34),
        vec2(cx, cy + sh_sh * 0.60),
        Color::from_rgba(112, 30, 42, 255),
    );
    draw_rectangle_lines(cx - sw_sh * 0.5, cy - sh_sh * 0.48, sw_sh, sh_sh * 0.82, 2.4 * s, GOLD);
    draw_rectangle(cx - r * 0.09, cy - r * 0.28, r * 0.18, r * 0.56, Color::from_rgba(22, 24, 28, 255));
    draw_rectangle(cx - r * 0.28, cy - r * 0.09, r * 0.56, r * 0.18, Color::from_rgba(22, 24, 28, 255));
    draw_circle(cx, cy, r * 0.10, GOLD);

    let title = "IRON FRONT: 1910";
    let title_sz = (28.0 * s).clamp(18.0, 46.0);
    let title_w = title.chars().count() as f32 * title_sz * 0.56;
    draw_txt(title, cx - title_w * 0.5, cy + r + 32.0 * s, title_sz, GOLD, font);

    let bar_w = (sw * 0.72).min(620.0 * s);
    let bar_h = 20.0 * s;
    let bar_x = (sw - bar_w) * 0.5;
    let bar_y = sh * 0.82;

    if font.is_some() && !quote.is_empty() {
        let q_lines = wrap_short_lines(quote, 64, 2);
        let q_sz = 13.0 * s;
        for (i, ql) in q_lines.iter().enumerate() {
            let qw = ql.chars().count() as f32 * q_sz * 0.48;
            draw_txt(
                ql,
                (cx - qw * 0.5).max(bar_x),
                bar_y - 34.0 * s + i as f32 * 16.0 * s,
                q_sz,
                Color::from_rgba(216, 206, 182, 235),
                font,
            );
        }
    }

    draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::from_rgba(18, 24, 34, 248));
    let p_clamped = progress.clamp(0.0, 1.0);
    let fill_w = (bar_w - 4.0 * s) * p_clamped;
    if fill_w > 1.0 {
        draw_rectangle(
            bar_x + 2.0 * s,
            bar_y + 2.0 * s,
            fill_w,
            bar_h - 4.0 * s,
            Color::from_rgba(196, 154, 62, 255),
        );
        draw_rectangle(
            bar_x + 2.0 * s,
            bar_y + 2.0 * s,
            fill_w,
            (bar_h - 4.0 * s) * 0.35,
            Color::from_rgba(232, 198, 108, 180),
        );
    }
    draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 1.5 * s, Color::from_rgba(176, 144, 78, 240));

    let pct_str = format!("{:.0}%", p_clamped * 100.0);
    draw_txt(&pct_str, bar_x + bar_w - 38.0 * s, bar_y + bar_h + 18.0 * s, 13.0 * s, GOLD, font);
    draw_txt(status, bar_x, bar_y + bar_h + 18.0 * s, 13.0 * s, WHITE, font);
}

fn build_shared_borders(
    prov_grid: &[Option<usize>],
) -> std::collections::HashMap<(usize, usize), Vec<(f32, f32, f32, f32)>> {
    use std::collections::HashMap;
    let mut borders: HashMap<(usize, usize), Vec<(f32, f32, f32, f32)>> = HashMap::new();
    let w = MAP_W;
    let h = MAP_H;
    if prov_grid.len() < w * h {
        return borders;
    }

    // Горизонтальные границы (между строкой y и y + 1), со склейкой соседних пикселей
    for y in 0..h.saturating_sub(1) {
        let mut cur_pair: Option<(usize, usize)> = None;
        let mut x_start = 0usize;
        let row0 = y * w;
        let row1 = (y + 1) * w;
        for x in 0..w {
            let pair = match (prov_grid[row0 + x], prov_grid[row1 + x]) {
                (Some(a), Some(b)) if a != b => Some((a.min(b), a.max(b))),
                _ => None,
            };
            if pair != cur_pair {
                if let Some(p) = cur_pair {
                    borders.entry(p).or_default().push((
                        x_start as f32,
                        (y + 1) as f32,
                        x as f32,
                        (y + 1) as f32,
                    ));
                }
                cur_pair = pair;
                x_start = x;
            }
        }
        if let Some(p) = cur_pair {
            borders.entry(p).or_default().push((
                x_start as f32,
                (y + 1) as f32,
                w as f32,
                (y + 1) as f32,
            ));
        }
    }

    // Вертикальные границы (между столбцом x и (x + 1) % w), со склейкой соседних пикселей
    for x in 0..w {
        let xn = (x + 1) % w;
        let mut cur_pair: Option<(usize, usize)> = None;
        let mut y_start = 0usize;
        for y in 0..h {
            let row = y * w;
            let pair = match (prov_grid[row + x], prov_grid[row + xn]) {
                (Some(a), Some(b)) if a != b => Some((a.min(b), a.max(b))),
                _ => None,
            };
            if pair != cur_pair {
                if let Some(p) = cur_pair {
                    borders.entry(p).or_default().push((
                        (x + 1) as f32,
                        y_start as f32,
                        (x + 1) as f32,
                        y as f32,
                    ));
                }
                cur_pair = pair;
                y_start = y;
            }
        }
        if let Some(p) = cur_pair {
            borders.entry(p).or_default().push((
                (x + 1) as f32,
                y_start as f32,
                (x + 1) as f32,
                h as f32,
            ));
        }
    }

    borders
}

impl GameState {
    fn from_parts(
        font: Option<Font>,
        sim: Sim,
        prov_grid: Vec<Option<usize>>,
        atlas: MapAtlas,
    ) -> Self {
        let num_p = sim.provinces.len();
        let prov_stacks = vec![None; num_p];
        let prov_geom = build_prov_geom(&sim.provinces, &atlas, font.as_ref());
        let label_order = build_label_order(&sim.provinces, &prov_geom);
        let shared_borders = build_shared_borders(&prov_grid);
        let border_flags_buf = vec![false; num_p];
        let shown_enemy_buf = vec![false; num_p];
        let owner_div_buf = vec![0u32; num_p];
        let settings = load_settings();
        let save_slots = list_save_slots();
        let save_dir_label = save_dir_display();
        Self {
            screen: AppScreen::MainMenu,
            menu_modal: MenuModal::None,
            modal_return_to_pause: false,
            settings,
            save_slots,
            save_dir_label,
            toast: None,
            started: false,
            country_select_modal: false,
            minor_flag_scroll: 0,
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
            selected_army: None,
            selected_marshal: None,
            frontline_mode: false,
            active_tab: 0,
            build_brush: None,
            queue_scroll: 0,
            selected_tpl: 0,
            editing_tpl: false,
            army_subtab: 0,
            designer_brush: DesignerBrush::Bat(BattalionKind::Infantry),
            rebase_wing_idx: None,
            rebase_fleet_idx: None,
            selected_fleet_idx: 0,
            nav_air_mode: 0,
            selected_ship_tpl: 0,
            selected_air_tpl: 0,
            research_branch: TechBranch::Infantry,
            research_subtab: 0,
            research_scroll: Vec2::ZERO,
            research_dragging: false,
            decision_cat: DecisionCategory::Politics,
            focus_scroll: Vec2::ZERO,
            selected_focus: None,
            country_subtab: 0,
            prod_picker_cat: 0,
            prod_show_outdated: false,
            prod_selected_model: [0; 4],
            prod_scroll: 0.0,
            research_selected: Some(TechId::Rifles1910),
            diplomacy_target: None,
            show_log_drawer: false,
            show_alliances_drawer: false,
            last_alliances_mode: false,
            last_daynight_hour: -1,
            was_peace_conf: false,
            used_touch: false,
            is_fullscreen: false,
            drag_start: Vec2::ZERO,
            drag_last: Vec2::ZERO,
            drag_started_on_ui: false,
            is_panning: false,
            mouse_down: false,
            pan_touch_id: None,
            pinch_ids: None,
            pinch_dist: None,
            pinch_mid: None,
            tap_pos: None,
            right_click_pos: None,
            anim_time: 0.0,
            prov_grid,
            shared_borders,
            prov_geom,
            prov_stacks,
            atlas,
            last_build_sig: Vec::new(),
            bld_batch: MeshBatch3D::new(),
            smoke_buf: Vec::with_capacity(128),
            placed_labels: Vec::with_capacity(64),
            label_order,
            label_grid: Vec::new(),
            label_grid_w: 0,
            label_grid_h: 0,
            border_flags_buf,
            shown_enemy_buf,
            owner_div_buf,
            portraits: PortraitStore::new(),
            last_use_prov: false,
            last_show_bld: false,
            last_show_unit: false,
        }
    }

    fn center_camera_on_country(&mut self, cid: usize) {
        let cap = self
            .sim
            .provinces
            .iter()
            .filter(|p| p.owner == cid)
            .max_by_key(|p| p.used_slots() * 10 + p.infrastructure as u32);
        if let Some(p) = cap {
            let (px, py) = lonlat_to_pixel(p.lon, p.lat);
            self.cam_x = px.rem_euclid(MAP_W as f32);
            let half_h = (screen_height() * 0.5) / self.zoom.max(0.55);
            if half_h >= MAP_H as f32 * 0.5 {
                self.cam_y = MAP_H as f32 * 0.5;
            } else {
                self.cam_y = py.clamp(half_h, MAP_H as f32 - half_h);
            }
        }
    }

    fn sync_build_overlay(&mut self) {
        let show_hatch = self.started && self.active_tab == 1;
        let queue: &[BuildOrder] = if show_hatch {
            &self.sim.countries[self.player].build_queue
        } else {
            &[]
        };
        let sig: Vec<(usize, BuildKind)> = queue
            .iter()
            .map(|o| (o.province, o.kind))
            .collect();
        if sig != self.last_build_sig {
            self.atlas.update_build_overlay(
                queue,
                &self.sim.provinces,
                &self.sim.countries,
                &self.sim.alliances,
                self.show_alliances_drawer,
            );
            self.last_build_sig = sig;
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 2.8));
    }

    fn refresh_save_slots(&mut self) {
        self.save_slots = list_save_slots();
    }

    fn save_to_slot(&mut self, slot_id: &str, silent_auto: bool) {
        self.sim.player_id = self.player;
        match self.sim.save_to_slot(slot_id) {
            Ok(_) => {
                self.refresh_save_slots();
                if silent_auto {
                    self.show_toast(format!(
                        "Автосохранение ({:04}-{:02}-{:02})",
                        self.sim.year, self.sim.month, self.sim.day
                    ));
                } else {
                    let lbl = SAVE_SLOTS
                        .iter()
                        .find(|(id, _)| *id == slot_id)
                        .map(|(_, l)| *l)
                        .unwrap_or(slot_id);
                    self.show_toast(format!("Игра сохранена: {lbl}"));
                }
            }
            Err(e) => {
                self.show_toast(format!("Ошибка сохранения: {e}"));
            }
        }
    }

    fn reset_new_game(&mut self) {
        let mut fresh = Sim::new();
        fresh.apply_coastal_map(&self.prov_grid);
        let np = fresh.provinces.len();
        self.prov_stacks = vec![None; np];
        self.border_flags_buf.resize(np, false);
        self.border_flags_buf.fill(false);
        self.shown_enemy_buf.resize(np, false);
        self.shown_enemy_buf.fill(false);
        self.owner_div_buf.resize(np, 0);
        self.owner_div_buf.fill(0);
        self.sim = fresh;
        self.paused = true;
        self.hour_accum = 0.0;
        self.active_tab = 0;
        self.selected_prov = None;
        self.order_mode = false;
        self.frontline_mode = false;
        self.selected_army = None;
        self.selected_marshal = None;
        self.build_brush = None;
        self.editing_tpl = false;
        self.rebase_wing_idx = None;
        self.rebase_fleet_idx = None;
        self.selected_fleet_idx = 0;
        self.diplomacy_target = None;
        self.research_subtab = 0;
        self.research_scroll = Vec2::ZERO;
        self.research_dragging = false;
        self.research_selected = None;
        self.selected_focus = None;
        self.focus_scroll = Vec2::ZERO;
        self.last_daynight_hour = -1;
        self.last_build_sig.clear();
        self.was_peace_conf = false;
        self.sim.map_dirty = true;
    }

    fn load_from_slot(&mut self, slot_id: &str) {
        match Sim::load_from_slot(slot_id, &self.prov_grid) {
            Ok(loaded_sim) => {
                let p = loaded_sim.player_id.min(loaded_sim.countries.len().saturating_sub(1));
                let tag = loaded_sim.countries[p].tag;
                let y = loaded_sim.year;
                let m = loaded_sim.month;
                let d = loaded_sim.day;
                let np = loaded_sim.provinces.len();
                self.prov_stacks = vec![None; np];
                self.border_flags_buf.resize(np, false);
                self.shown_enemy_buf.resize(np, false);
                self.owner_div_buf.resize(np, 0);
                self.sim = loaded_sim;
                self.player = p;
                self.screen = AppScreen::InGame;
                self.menu_modal = MenuModal::None;
                self.modal_return_to_pause = false;
                self.started = true;
                self.country_select_modal = false;
                self.paused = true;
                self.hour_accum = 0.0;
                self.active_tab = 0;
                self.selected_prov = None;
                self.order_mode = false;
                self.frontline_mode = false;
                self.selected_army = None;
                self.selected_marshal = None;
                self.build_brush = None;
                self.editing_tpl = false;
                self.rebase_wing_idx = None;
                self.rebase_fleet_idx = None;
                self.selected_fleet_idx = 0;
                self.diplomacy_target = None;
                self.selected_focus = None;
                self.focus_scroll = Vec2::ZERO;
                self.last_daynight_hour = -1;
                self.last_build_sig.clear();
                self.was_peace_conf = self.sim.peace_conf.is_some();
                self.sim.map_dirty = true;
                self.center_camera_on_country(p);
                self.refresh_save_slots();
                self.show_toast(format!("Загружено: {tag} ({y:04}-{m:02}-{d:02})"));
            }
            Err(e) => {
                self.show_toast(format!("Ошибка загрузки: {e}"));
            }
        }
    }

    fn close_modal_back(&mut self) {
        if self.modal_return_to_pause && self.screen == AppScreen::InGame {
            self.menu_modal = MenuModal::PauseMenu;
            self.modal_return_to_pause = false;
        } else {
            self.menu_modal = MenuModal::None;
            self.modal_return_to_pause = false;
        }
    }

    fn sync_daynight(&mut self) {
        if !self.settings.daynight_enabled || self.screen == AppScreen::MainMenu {
            if self.last_daynight_hour != -2 {
                self.atlas.reset_daynight_white();
                self.last_daynight_hour = -2;
            }
            return;
        }
        let step = match self.speed {
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 6,
            _ => 12,
        };
        let key = (self.sim.month as i32) * 1000 + (self.sim.day as i32) * 32 + (self.sim.hour as i32 / step);
        if key != self.last_daynight_hour {
            self.atlas
                .update_daynight(self.sim.hour as f32, self.sim.month, self.sim.day);
            self.last_daynight_hour = key;
        }
    }

    fn is_over_ui(&self, p: Vec2) -> bool {
        if self.screen == AppScreen::MainMenu
            || self.menu_modal != MenuModal::None
            || (!self.started && self.country_select_modal)
        {
            return true;
        }
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        if p.y <= 64.0 * s {
            return true;
        }
        if !self.started && p.y <= 104.0 * s && p.x >= sw * 0.5 - 300.0 * s && p.x <= sw * 0.5 + 300.0 * s {
            return true;
        }
        if self.started && self.active_tab == 1 && p.x <= 446.0 * s && p.y >= 82.0 * s && p.y <= 474.0 * s {
            return true;
        }
        if self.started && self.active_tab == 2 && p.x <= 434.0 * s && p.y >= 82.0 * s && p.y <= 454.0 * s {
            return true;
        }
        if self.started && self.active_tab == 3 {
            let max_w = if self.editing_tpl { 560.0 * s } else { 448.0 * s };
            if p.x <= max_w && p.y >= 82.0 * s && p.y <= 474.0 * s {
                return true;
            }
        }
        if self.started && self.active_tab == 4 {
            let max_w = if self.nav_air_mode == 1 || self.nav_air_mode == 3 { 544.0 * s } else { 474.0 * s };
            if p.x <= max_w && p.y >= 64.0 * s && p.y <= 458.0 * s {
                return true;
            }
        }
        if self.started && (self.active_tab == 5 || self.active_tab == 6 || self.sim.peace_conf.is_some()) {
            if p.x <= 478.0 * s && p.y >= 66.0 * s && p.y <= 474.0 * s {
                return true;
            }
        }
        if self.started && self.active_tab == 9 && self.sim.peace_conf.is_none() {
            if p.x <= 482.0 * s && p.y >= 64.0 * s && p.y <= 410.0 * s {
                return true;
            }
        }
        if self.started && self.active_tab == 8 && self.sim.peace_conf.is_none() {
            if p.x <= 482.0 * s && p.y >= 64.0 * s && p.y <= 440.0 * s {
                return true;
            }
        }
        if self.started && self.active_tab == 7 && self.sim.peace_conf.is_none() {
            if p.x <= 486.0 * s && p.y >= 64.0 * s && p.y <= 460.0 * s {
                return true;
            }
        }
        // Всплывающие дипломатические уведомления справа сбоку
        if self.started && !self.sim.diplo_notices.is_empty() {
            let max_bottom = if self.show_alliances_drawer {
                sh - 226.0 * s
            } else if self.show_log_drawer {
                sh - 150.0 * s
            } else {
                sh - 44.0 * s
            };
            let mut ny = 162.0 * s;
            let nh = 56.0 * s;
            for _ in self.sim.diplo_notices.iter().rev() {
                if ny + nh > max_bottom {
                    break;
                }
                if p.x >= sw - 284.0 * s && p.x <= sw - 8.0 * s && p.y >= ny && p.y <= ny + nh {
                    return true;
                }
                ny += nh + 4.0 * s;
            }
        }
        if p.x >= sw - 54.0 * s && p.y >= 68.0 * s && p.y <= 160.0 * s {
            return true;
        }
        if self.active_tab == 0 && self.selected_prov.is_some() && p.x <= 360.0 * s && p.y >= sh - 252.0 * s {
            return true;
        }
        // Кнопки и шторки «АЛЬЯНСЫ» и «ХРОНИКА» в правом нижнем углу
        if p.x >= sw - 248.0 * s && p.y >= sh - 38.0 * s {
            return true;
        }
        if self.show_log_drawer && p.x >= sw - 304.0 * s && p.y >= sh - 152.0 * s {
            return true;
        }
        if self.show_alliances_drawer && p.x >= sw - 336.0 * s && p.y >= sh - 228.0 * s {
            return true;
        }
        if self.started && self.active_tab == 0 && self.sim.peace_conf.is_none() {
            let (bx, bw) = self.commander_bar_rect(sw, s);
            if p.x >= bx && p.x <= bx + bw && p.y >= sh - 70.0 * s {
                return true;
            }
            if self.selected_army.is_some() || self.selected_marshal.is_some() {
                let cw = self.cmd_bar_width(sw, bx, bw, s);
                if p.x >= bx && p.x <= bx + cw && p.y >= sh - 108.0 * s {
                    return true;
                }
            }
        }
        false
    }

    fn commander_bar_rect(&self, sw: f32, s: f32) -> (f32, f32) {
        let min_x = if self.active_tab == 0 && self.selected_prov.is_some() { 362.0 * s } else { 10.0 * s };
        let max_r = (sw - 252.0 * s).max(min_x + 120.0 * s);
        let max_w = (max_r - min_x).max(114.0 * s);

        let mut visible_cards = 0usize;
        for m in self.sim.marshals.iter().filter(|m| m.owner == self.player) {
            visible_cards += 1;
            if !m.collapsed {
                visible_cards += self
                    .sim
                    .armies
                    .iter()
                    .filter(|a| a.owner == self.player && a.marshal_id == Some(m.id))
                    .count();
            }
        }
        visible_cards += self
            .sim
            .armies
            .iter()
            .filter(|a| a.owner == self.player && a.marshal_id.is_none())
            .count();

        let needed_w = if visible_cards == 0 {
            110.0 * s
        } else {
            110.0 * s + visible_cards as f32 * 60.0 * s + 6.0 * s
        };
        let bar_w = needed_w.min(max_w);
        let bar_x = if self.active_tab == 0 && self.selected_prov.is_some() {
            min_x
        } else {
            (min_x + (max_w - bar_w) * 0.5).max(min_x)
        };
        (bar_x, bar_w)
    }

    fn cmd_bar_width(&self, sw: f32, bar_x: f32, bar_w: f32, s: f32) -> f32 {
        bar_w.max(454.0 * s).min(sw - bar_x - 128.0 * s).max(296.0 * s)
    }

    fn camera_tilt(&self) -> f32 {
        let (min_z, _) = self.zoom_bounds();
        let start = (min_z * 2.1).max(1.55);
        let end = (min_z * 5.0).max(3.8);
        let t = ((self.zoom - start) / (end - start).max(0.1)).clamp(0.0, 1.0);
        let smooth = t * t * (3.0 - 2.0 * t);
        0.015 + smooth * 0.80
    }

    fn camera_3d(&self) -> Camera3D {
        let sh = screen_height().max(1.0);
        let tilt = self.camera_tilt();
        let half_fov_tan = (45.0_f32 * 0.5).to_radians().tan();
        let dist = (sh / self.zoom) / (2.0 * half_fov_tan);
        let height = dist * tilt.cos();
        let back_z = dist * tilt.sin();
        Camera3D {
            position: vec3(self.cam_x, height, self.cam_y + back_z),
            target: vec3(self.cam_x, 0.0, self.cam_y),
            up: vec3(0.0, 1.0, 0.0),
            projection: Projection::Perspective,
            ..Default::default()
        }
    }

    fn project_3d(vp: &Mat4, wx: f32, wy: f32, wz: f32) -> Option<Vec2> {
        let clip = *vp * Vec4::new(wx, wy, wz, 1.0);
        if clip.w <= 0.001 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.z < -1.0 || ndc.z > 1.0 {
            return None;
        }
        let sx = (ndc.x + 1.0) * 0.5 * screen_width();
        let sy = (1.0 - ndc.y) * 0.5 * screen_height();
        Some(vec2(sx, sy))
    }

    fn screen_to_world(&self, sx: f32, sy: f32) -> Option<Vec2> {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        let ndc_x = (sx / sw) * 2.0 - 1.0;
        let ndc_y = 1.0 - (sy / sh) * 2.0;
        let inv = self.camera_3d().matrix().inverse();
        let p_near4 = inv * Vec4::new(ndc_x, ndc_y, -1.0, 1.0);
        let p_far4 = inv * Vec4::new(ndc_x, ndc_y, 1.0, 1.0);
        if p_near4.w.abs() < 1e-6 || p_far4.w.abs() < 1e-6 {
            return None;
        }
        let p_near = p_near4.truncate() / p_near4.w;
        let p_far = p_far4.truncate() / p_far4.w;
        let dir = p_far - p_near;
        if dir.y.abs() < 1e-6 {
            return None;
        }
        let mut t = -p_near.y / dir.y;
        if t < 0.0 {
            return None;
        }
        let mut hit = p_near + dir * t;
        for _ in 0..3 {
            let h = self.atlas.sample_height(hit.x, hit.z);
            let nt = (h - p_near.y) / dir.y;
            if nt < 0.0 {
                break;
            }
            t = nt;
            hit = p_near + dir * t;
        }
        Some(vec2(hit.x, hit.z))
    }

    fn province_at_screen(&self, sx: f32, sy: f32) -> Option<usize> {
        let w = self.screen_to_world(sx, sy)?;
        if w.y < 0.0 || w.y >= MAP_H as f32 {
            return None;
        }
        let wx = (w.x.rem_euclid(MAP_W as f32) as usize).min(MAP_W - 1);
        let wy = (w.y as usize).min(MAP_H - 1);
        self.prov_grid[wy * MAP_W + wx]
    }

    fn update_simulation(&mut self, dt: f32) {
        if let Some((_, ref mut tl)) = self.toast {
            *tl -= dt;
            if *tl <= 0.0 {
                self.toast = None;
            }
        }
        if self.screen != AppScreen::InGame || self.menu_modal != MenuModal::None {
            return;
        }
        self.sim.player_id = self.player;
        self.sim.update_diplo_notices(dt);
        if self.sim.peace_conf.is_some() {
            if !self.was_peace_conf {
                self.paused = true;
                self.active_tab = 0;
                self.was_peace_conf = true;
            }
            return;
        } else {
            self.was_peace_conf = false;
        }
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
        let dt_safe = dt.min(0.05);
        self.hour_accum = (self.hour_accum + dt_safe * hours_per_sec).min(4.0);
        let max_steps = if self.pinch_ids.is_some() || self.is_panning { 1 } else { 3 };
        let mut steps = 0;
        while self.hour_accum >= 1.0 && steps < max_steps {
            self.hour_accum -= 1.0;
            let prev_month = self.sim.month;
            self.sim.tick_hour(self.player);
            if self.sim.month != prev_month {
                let should_auto = match self.settings.autosave_mode {
                    1 => true,                    // каждый месяц (как в HoI4)
                    2 => self.sim.month % 3 == 1, // раз в 3 месяца
                    3 => self.sim.month == 1,     // раз в год
                    _ => false,
                };
                if should_auto {
                    self.save_to_slot("autosave", true);
                }
            }
            steps += 1;
        }
    }

    fn zoom_bounds(&self) -> (f32, f32) {
        let sw = screen_width();
        let sh = screen_height();
        let min_zoom = (sh / MAP_H as f32).max(sw / MAP_W as f32).max(0.55);
        (min_zoom, min_zoom * 14.0)
    }

    fn handle_input(&mut self, dt: f32) {
        let s = ui_scale();
        let (min_zoom, max_zoom) = self.zoom_bounds();
        self.tap_pos = None;
        self.right_click_pos = None;

        if is_key_pressed(KeyCode::Escape) {
            match self.screen {
                AppScreen::MainMenu => {
                    if self.menu_modal != MenuModal::None {
                        self.menu_modal = MenuModal::None;
                        self.modal_return_to_pause = false;
                    }
                }
                AppScreen::CountrySelect => {
                    if self.menu_modal != MenuModal::None {
                        self.menu_modal = MenuModal::None;
                    } else {
                        self.screen = AppScreen::MainMenu;
                        self.country_select_modal = false;
                        self.refresh_save_slots();
                    }
                }
                AppScreen::InGame => {
                    if self.menu_modal != MenuModal::None {
                        self.close_modal_back();
                    } else if self.active_tab != 0 {
                        self.active_tab = 0;
                        self.build_brush = None;
                        self.rebase_wing_idx = None;
                        self.rebase_fleet_idx = None;
                        self.editing_tpl = false;
                    } else {
                        self.refresh_save_slots();
                        self.menu_modal = MenuModal::PauseMenu;
                        self.modal_return_to_pause = false;
                    }
                }
            }
        }

        if self.screen != AppScreen::MainMenu
            && self.menu_modal == MenuModal::None
            && !(!self.started && self.country_select_modal)
        {
            let pan_speed = 320.0 / self.zoom;
            if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) { self.cam_y -= pan_speed * dt; }
            if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) { self.cam_y += pan_speed * dt; }
            if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) { self.cam_x -= pan_speed * dt; }
            if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) { self.cam_x += pan_speed * dt; }

            let m_now = vec2(mouse_position().0, mouse_position().1);
            let over_res_grid = self.active_tab == 7
                && self.sim.peace_conf.is_none()
                && m_now.x >= 18.0 * s
                && m_now.x <= 474.0 * s
                && m_now.y >= 180.0 * s
                && m_now.y <= 394.0 * s;
            let (_, wy) = mouse_wheel();
            if wy != 0.0 && !over_res_grid {
                self.zoom = (self.zoom * if wy > 0.0 { 1.15 } else { 0.87 }).clamp(min_zoom, max_zoom);
            }
            if is_key_pressed(KeyCode::Equal) { self.zoom = (self.zoom * 1.2).clamp(min_zoom, max_zoom); }
            if is_key_pressed(KeyCode::Minus) { self.zoom = (self.zoom * 0.83).clamp(min_zoom, max_zoom); }
        }
        #[cfg(not(target_os = "android"))]
        if is_key_pressed(KeyCode::F11) {
            self.is_fullscreen = !self.is_fullscreen;
            set_fullscreen(self.is_fullscreen);
        }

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
                let pair = (active[0].id, active[1].id);
                if self.pinch_ids == Some(pair) {
                    if let (Some(prev_dist), Some(prev_mid)) = (self.pinch_dist, self.pinch_mid) {
                        let factor = (dist / prev_dist).clamp(0.80, 1.25);
                        self.zoom = (self.zoom * factor).clamp(min_zoom, max_zoom);
                        let delta = mid - prev_mid;
                        let max_step = screen_width().max(screen_height()) * 0.25;
                        if delta.length() < max_step {
                            self.cam_x -= delta.x / self.zoom;
                            self.cam_y -= delta.y / (self.zoom * self.camera_tilt().cos().max(0.55));
                        }
                    }
                }
                self.pinch_ids = Some(pair);
                self.pinch_dist = Some(dist);
                self.pinch_mid = Some(mid);
                self.pan_touch_id = None;
                self.is_panning = true;
            } else if active.len() == 1 {
                let t = active[0];
                if self.pinch_dist.is_some() || self.pan_touch_id != Some(t.id) {
                    // Новый палец или смена ID пальца (например, после пинча / случайного касания) —
                    // просто перепривязываем точку отсчёта без скачка камеры
                    self.pinch_ids = None;
                    self.pinch_dist = None;
                    self.pinch_mid = None;
                    self.pan_touch_id = Some(t.id);
                    self.drag_start = t.position;
                    self.drag_last = t.position;
                    if t.phase == TouchPhase::Started {
                        self.drag_started_on_ui = self.is_over_ui(t.position);
                        self.research_dragging = self.active_tab == 7
                            && self.sim.peace_conf.is_none()
                            && t.position.x >= 18.0 * s
                            && t.position.x <= 474.0 * s
                            && t.position.y >= 180.0 * s
                            && t.position.y <= 394.0 * s;
                        self.is_panning = false;
                    }
                } else {
                    let delta = t.position - self.drag_last;
                    let max_step = screen_width().max(screen_height()) * 0.25;
                    if delta.length() > max_step {
                        // Защита от выброса координат тачскрина в одном кадре
                        self.drag_last = t.position;
                    } else if self.research_dragging {
                        if !self.is_panning && t.position.distance(self.drag_start) > 8.0 * s {
                            self.is_panning = true;
                        }
                        if self.is_panning {
                            self.research_scroll -= delta;
                        }
                        self.drag_last = t.position;
                    } else {
                        if !self.drag_started_on_ui
                            && !self.is_panning
                            && t.position.distance(self.drag_start) > 12.0 * s
                        {
                            self.is_panning = true;
                        }
                        if self.is_panning {
                            self.cam_x -= delta.x / self.zoom;
                            self.cam_y -= delta.y / (self.zoom * self.camera_tilt().cos().max(0.55));
                        }
                        self.drag_last = t.position;
                    }
                }
            } else {
                if !self.is_panning {
                    if let Some(ended) = all_touches.iter().find(|t| t.phase == TouchPhase::Ended) {
                        self.tap_pos = Some(ended.position);
                    }
                }
                self.pan_touch_id = None;
                self.pinch_ids = None;
                self.pinch_dist = None;
                self.pinch_mid = None;
                self.is_panning = false;
                self.research_dragging = false;
                self.drag_started_on_ui = false;
            }
        } else {
            self.pan_touch_id = None;
            self.pinch_ids = None;
            self.pinch_dist = None;
            self.pinch_mid = None;
            if self.used_touch {
                self.is_panning = false;
                self.drag_started_on_ui = false;
            }
        }
        // Автопереключение обратно на мышь (например, на ноутбуке с сенсорным экраном)
        if all_touches.is_empty()
            && self.used_touch
            && (is_mouse_button_pressed(MouseButton::Left)
                || is_mouse_button_pressed(MouseButton::Right)
                || is_mouse_button_pressed(MouseButton::Middle)
                || mouse_wheel().1 != 0.0)
        {
            self.used_touch = false;
        }
        if !self.used_touch {
            let m = vec2(mouse_position().0, mouse_position().1);
            // Перетаскивание карты средней кнопкой мыши (СКМ) как в стратегиях на ПК
            if is_mouse_button_pressed(MouseButton::Middle) {
                self.drag_last = m;
            }
            if is_mouse_button_down(MouseButton::Middle) {
                let delta = m - self.drag_last;
                self.cam_x -= delta.x / self.zoom;
                self.cam_y -= delta.y / (self.zoom * self.camera_tilt().cos().max(0.55));
                self.drag_last = m;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                self.mouse_down = true;
                self.drag_start = m;
                self.drag_last = m;
                self.drag_started_on_ui = self.is_over_ui(m);
                self.research_dragging = self.active_tab == 7
                    && self.sim.peace_conf.is_none()
                    && m.x >= 18.0 * s
                    && m.x <= 474.0 * s
                    && m.y >= 180.0 * s
                    && m.y <= 394.0 * s;
                self.is_panning = false;
            }
            if self.mouse_down && is_mouse_button_down(MouseButton::Left) {
                let delta = m - self.drag_last;
                if self.research_dragging {
                    if !self.is_panning && m.distance(self.drag_start) > 6.0 {
                        self.is_panning = true;
                    }
                    if self.is_panning {
                        self.research_scroll -= delta;
                    }
                } else {
                    if !self.drag_started_on_ui && !self.is_panning && m.distance(self.drag_start) > 8.0 {
                        self.is_panning = true;
                    }
                    if self.is_panning {
                        self.cam_x -= delta.x / self.zoom;
                        self.cam_y -= delta.y / (self.zoom * self.camera_tilt().cos().max(0.55));
                    }
                }
                self.drag_last = m;
            }
            if is_mouse_button_released(MouseButton::Left) {
                if self.mouse_down && !self.is_panning {
                    self.tap_pos = Some(m);
                }
                self.mouse_down = false;
                self.research_dragging = false;
                self.is_panning = false;
            }
            if self.active_tab == 7
                && self.sim.peace_conf.is_none()
                && m.x >= 18.0 * s
                && m.x <= 474.0 * s
                && m.y >= 180.0 * s
                && m.y <= 394.0 * s
            {
                let (wx, wy) = mouse_wheel();
                if wy != 0.0 || wx != 0.0 {
                    self.research_scroll.y -= wy * 26.0 * s;
                    self.research_scroll.x -= wx * 26.0 * s;
                }
            }
            if is_mouse_button_pressed(MouseButton::Right) {
                self.right_click_pos = Some(m);
            }
        }

        if self.screen == AppScreen::MainMenu {
            // Плавный дрейф камеры над Европой, Средиземноморьем и Атлантикой
            let t = self.anim_time;
            self.zoom = (min_zoom * 2.15 + 0.14 * (t * 0.08).sin()).clamp(min_zoom, max_zoom);
            self.cam_x = (MAP_W as f32 * (0.525 + 0.055 * (t * 0.055).sin())).rem_euclid(MAP_W as f32);
            self.cam_y = MAP_H as f32 * (0.255 + 0.028 * (t * 0.041).cos());
        } else {
            self.zoom = self.zoom.clamp(min_zoom, max_zoom);
            self.cam_x = self.cam_x.rem_euclid(MAP_W as f32);
        }
        let half_h = (screen_height() * 0.5) / self.zoom;
        if half_h >= MAP_H as f32 * 0.5 {
            self.cam_y = MAP_H as f32 * 0.5;
        } else {
            self.cam_y = self.cam_y.clamp(half_h, MAP_H as f32 - half_h);
        }
    }

    fn wrap_range(&self, vis_w: f32) -> std::ops::RangeInclusive<i32> {
        let w = MAP_W as f32;
        let min_w = if self.cam_x - vis_w < 0.0 { -1 } else { 0 };
        let max_w = if self.cam_x + vis_w > w { 1 } else { 0 };
        min_w..=max_w
    }

    fn draw_map_3d(&mut self) {
        let cam3d = self.camera_3d();
        let (min_zoom, _) = self.zoom_bounds();
        let rel_z = (self.zoom / min_zoom.max(0.1)).max(1.0);
        let use_prov = if self.started && self.active_tab == 1 {
            true
        } else if self.last_use_prov {
            rel_z >= 1.25
        } else {
            rel_z >= 1.45
        };
        self.last_use_prov = use_prov;

        let vis_w = (screen_width() / self.zoom) * 0.88 + 32.0;
        let vis_h = (screen_height() / self.zoom) * 1.45 + 32.0;
        let wraps = self.wrap_range(vis_w);

        // 1. Один непрозрачный проход по 32 чанкам рельефа (8×4, до 2 400 индексов на чанк < 5 000!)
        for wrap in wraps.clone() {
            let ox = wrap as f32 * MAP_W as f32;
            let shifted_cam = Camera3D {
                position: vec3(cam3d.position.x - ox, cam3d.position.y, cam3d.position.z),
                target: vec3(cam3d.target.x - ox, cam3d.target.y, cam3d.target.z),
                up: vec3(0.0, 1.0, 0.0),
                projection: Projection::Perspective,
                ..Default::default()
            };
            set_camera(&shifted_cam);
            self.atlas.draw_terrain_chunks(
                use_prov,
                self.cam_x - ox,
                vis_w,
                self.cam_y,
                vis_h,
            );
        }

        // Возвращаем базовую камеру для зданий, монументов, флота и юнитов
        set_camera(&cam3d);

        // Более жёсткое отсечение для зданий и юнитов (с запасом под наклон камеры)
        let vis_w_b = (screen_width() / self.zoom) * 0.68 + 24.0;
        let vis_h_b = (screen_height() / self.zoom) * 1.15 + 24.0;
        let wraps_b = self.wrap_range(vis_w_b);

        // Относительные пороги LOD: на мире (rel_z ~ 1-2) 3D-декора нет, на ближнем и МАКС зуме — все здания!
        let show_landmarks = rel_z >= 2.60;
        let bld_on = if self.last_show_bld { rel_z >= 2.95 } else { rel_z >= 3.25 };
        self.last_show_bld = bld_on;
        let unit_on = if self.last_show_unit { rel_z >= 2.65 } else { rel_z >= 2.95 };
        self.last_show_unit = unit_on;
        let bld_grow = if bld_on { ((rel_z - 2.95) / 1.25).clamp(0.05, 1.0) } else { 0.0 };
        let unit_grow = if unit_on { ((rel_z - 2.65) / 1.25).clamp(0.05, 1.0) } else { 0.0 };

        self.bld_batch.mesh.vertices.clear();
        self.bld_batch.mesh.indices.clear();
        self.smoke_buf.clear();

        if show_landmarks || bld_grow > 0.03 {
            let b_sc = (0.58 + 0.42 * bld_grow) * (3.8 / rel_z).clamp(0.75, 1.15);
            let lm_sc = if bld_grow > 0.03 {
                b_sc * 1.05
            } else {
                ((rel_z - 2.60) / 0.80).clamp(0.55, 1.0) * 1.02
            };
            let hi_detail = rel_z >= 4.60;

            for (pid, p) in self.sim.provinces.iter().enumerate() {
                let is_lm = matches!(pid, 53 | 130 | 148 | 170 | 179 | 207 | 231 | 262);
                let total_fac = p.civ_factories + p.mil_factories;
                if bld_grow <= 0.03 {
                    if !is_lm {
                        continue;
                    }
                } else if total_fac == 0 && p.airbase == 0 && p.dockyards == 0 && p.forts == 0 && !is_lm {
                    continue;
                }
                let pg = self.prov_geom[pid];
                if (pg.py - self.cam_y).abs() > vis_h_b {
                    continue;
                }
                for wrap in wraps_b.clone() {
                    let wx = pg.px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w_b {
                        continue;
                    }
                    if is_lm {
                        emit_landmark_3d(&mut self.bld_batch, pid, wx + 0.2, pg.h_lm, pg.py - 2.9, lm_sc);
                    } else if bld_grow > 0.03 && total_fac >= 4 {
                        emit_urban_block_3d(&mut self.bld_batch, wx - 0.4, pg.h_lm, pg.py - 2.8, b_sc * 0.92);
                    }
                    if bld_grow > 0.03 {
                        if total_fac > 0 {
                            emit_factory_building_3d(
                                &mut self.bld_batch,
                                &mut self.smoke_buf,
                                wx + 2.4,
                                pg.h_fac,
                                pg.py - 1.4,
                                b_sc * 0.92,
                                p.mil_factories > p.civ_factories,
                                total_fac >= 5,
                                hi_detail,
                                self.anim_time,
                            );
                        }
                        if p.airbase > 0 {
                            emit_airbase_3d(&mut self.bld_batch, wx - 2.6, pg.h_air, pg.py - 1.7, b_sc * 0.88, hi_detail);
                        }
                        if p.dockyards > 0 {
                            emit_dockyard_3d(&mut self.bld_batch, wx + 2.8, pg.h_dock, pg.py + 2.1, b_sc * 0.90, hi_detail);
                        }
                        if p.forts > 0 {
                            emit_fort_bunker_3d(&mut self.bld_batch, wx - 2.6, pg.h_fort, pg.py + 1.9, b_sc * 0.90, hi_detail);
                        }
                    }
                }
            }
        }

        // 3D-корабли в портах (в том же батче!)
        if self.started && bld_grow > 0.05 {
            let p_sc = 0.56 + 0.44 * bld_grow;
            for f in &self.sim.fleets {
                if f.total_ships() == 0 {
                    continue;
                }
                let fpid = f.port_province;
                let pg = self.prov_geom[fpid];
                if (pg.py - self.cam_y).abs() > vis_h_b {
                    continue;
                }
                let has_dock = self.sim.provinces[fpid].dockyards > 0;
                let (ox, oz, base_y) = if has_dock {
                    (4.1, 2.8, pg.h_ship_dock + 0.05)
                } else {
                    (2.6, 2.2, pg.h_ship_plain + 0.05)
                };
                let col = self.sim.countries[f.owner].color;
                for wrap in wraps_b.clone() {
                    let wx = pg.px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w_b {
                        continue;
                    }
                    emit_ship_3d(&mut self.bld_batch, wx + ox, base_y, pg.py + oz, p_sc * 0.95, col);
                }
            }
        }

        // Один вызов GPU для всех непрозрачных зданий, монументов и кораблей!
        self.bld_batch.flush();

        // Затем одним батчем рисуем полупрозрачный дым из труб (без артефактов сортировки)
        if !self.smoke_buf.is_empty() {
            for &(sx, sy, sz, puff, alpha) in &self.smoke_buf {
                self.bld_batch.push_box(sx, sy, sz, puff, puff * 0.80, puff, [208, 212, 218], alpha);
            }
            self.bld_batch.flush();
            self.smoke_buf.clear();
        }

        // 2. 3D-дивизии на поверхности рельефа (появляются на ближнем зуме и остаются на макс. зуме)
        if self.started && unit_grow > 0.02 {
            let u_sc = (0.82 + 0.38 * unit_grow) * (5.6 / rel_z).clamp(0.70, 1.25);

            for (pid, st_opt) in self.prov_stacks.iter().enumerate() {
                let Some(st) = st_opt else { continue; };
                let pg = self.prov_geom[pid];
                if (pg.py - self.cam_y).abs() > vis_h_b {
                    continue;
                }
                let col = self.sim.countries[st.owner].color;
                let fig_cnt = (st.count as usize).min(2);
                let base_y = pg.h_center + 0.06;
                for wrap in wraps_b.clone() {
                    let wx = pg.px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w_b {
                        continue;
                    }
                    for fi in 0..fig_cnt {
                        let off_x = (fi as f32 - (fig_cnt as f32 - 1.0) * 0.5) * 1.45 * u_sc;
                        let off_z = if fi == 1 { -0.45 * u_sc } else { 0.35 * u_sc };
                        draw_unit_3d(
                            &mut self.bld_batch,
                            &mut self.smoke_buf,
                            wx + off_x,
                            base_y,
                            pg.py + off_z,
                            0.18,
                            u_sc,
                            st.vk,
                            col,
                            false,
                            false,
                            self.anim_time,
                            (pid * 7 + fi * 13) as f32,
                        );
                    }
                }
            }

            for (di, d) in self.sim.divisions.iter().enumerate() {
                if d.owner != self.player {
                    continue;
                }
                let Some(target) = d.moving_to else { continue; };
                let pg1 = self.prov_geom[d.province];
                let pg2 = self.prov_geom[target];
                let dx = shortest_dx(pg1.px, pg2.px);
                let dz = pg2.py - pg1.py;
                let t = (d.move_progress / 100.0).clamp(0.05, 0.95);
                let mx = pg1.px + dx * t;
                let mz = pg1.py + dz * t;
                if (mz - self.cam_y).abs() > vis_h_b {
                    continue;
                }
                let yaw = dx.atan2(dz);
                let hostile = self.sim.is_at_war(d.owner, self.sim.provinces[target].owner);
                let col = self.sim.countries[d.owner].color;
                let vk = self.sim.countries[d.owner]
                    .templates
                    .get(d.template_idx)
                    .map(template_visual_kind)
                    .unwrap_or(BattalionKind::Infantry);

                for wrap in wraps_b.clone() {
                    let wx = mx + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w_b {
                        continue;
                    }
                    let base_y = self.atlas.sample_height(wx, mz) + 0.06;
                    draw_unit_3d(
                        &mut self.bld_batch,
                        &mut self.smoke_buf,
                        wx,
                        base_y,
                        mz,
                        yaw,
                        u_sc * 1.05,
                        vk,
                        col,
                        true,
                        hostile,
                        self.anim_time,
                        (di * 17) as f32,
                    );
                }
            }
            self.bld_batch.flush();
            if !self.smoke_buf.is_empty() {
                for &(sx, sy, sz, puff, alpha) in &self.smoke_buf {
                    self.bld_batch.push_box(sx, sy, sz, puff, puff * 0.80, puff, [208, 212, 218], alpha);
                }
                self.bld_batch.flush();
                self.smoke_buf.clear();
            }
        }

        set_default_camera();
    }

    fn draw_map_overlays_2d(&mut self) {
        let s = ui_scale();
        let sw = screen_width();
        let sh = screen_height();
        let font = self.font.as_ref();
        let vp = self.camera_3d().matrix();
        let (min_zoom, _) = self.zoom_bounds();
        let rel_z = (self.zoom / min_zoom.max(0.1)).max(1.0);
        let vis_w = (sw / self.zoom) * 0.72 + 18.0;
        let vis_h_ov = (sh / self.zoom) * 1.15 + 24.0;
        let wraps = self.wrap_range(vis_w);
        let in_3d_units = rel_z >= 3.00;

        // Пересобираем O(N) буфер стационарных дивизий без аллокаций памяти
        for slot in &mut self.prov_stacks {
            *slot = None;
        }
        if self.started {
            for d in &self.sim.divisions {
                if d.owner != self.player || d.moving_to.is_some() {
                    continue;
                }
                let max_org = self.sim.countries[d.owner]
                    .templates
                    .get(d.template_idx)
                    .map(|t| t.max_org.max(1.0))
                    .unwrap_or(60.0);
                let org_r = (d.org / max_org).clamp(0.0, 1.0);
                let hp_r = (d.hp / 100.0).clamp(0.0, 1.0);
                let vk = self.sim.countries[d.owner]
                    .templates
                    .get(d.template_idx)
                    .map(template_visual_kind)
                    .unwrap_or(BattalionKind::Infantry);
                if let Some(st) = &mut self.prov_stacks[d.province] {
                    if st.owner == d.owner {
                        st.count += 1;
                        st.org_sum += org_r;
                        st.hp_sum += hp_r;
                    }
                } else {
                    let army_color = d.army_id.and_then(|aid| self.sim.army_color_by_id(aid));
                    self.prov_stacks[d.province] = Some(ProvDivStack {
                        owner: d.owner,
                        count: 1,
                        org_sum: org_r,
                        hp_sum: hp_r,
                        vk,
                        army_color,
                    });
                }
            }
        }

        // Линии фронта и стрелки батлпланов строго по реальной границе (как в HoI4!)
        if self.started {
            let pulse = 0.55 + 0.45 * (self.anim_time * 4.2).sin();
            for army in &self.sim.armies {
                if army.owner != self.player {
                    continue;
                }
                let Some(enemy) = army.frontline_enemy else { continue; };
                let border = &army.frontline_provinces;
                if border.is_empty() {
                    continue;
                }
                let is_sel = self.selected_army == Some(army.id)
                    || (self.selected_marshal.is_some() && army.marshal_id == self.selected_marshal);
                let base_col = Color::from_rgba(army.color[0], army.color[1], army.color[2], if is_sel { 255 } else { 215 });
                let glow_col = Color::from_rgba(army.color[0], army.color[1], army.color[2], if is_sel { 115 } else { 65 });
                let casing_col = Color::from_rgba(12, 14, 18, if is_sel { 215 } else { 155 });
                let line_w = if is_sel { 3.6 * s } else { 2.5 * s };

                for &bp in border.iter() {
                    let pg_bp = self.prov_geom[bp];
                    let (bp_x, bp_y) = (pg_bp.px, pg_bp.py);
                    if (bp_y - self.cam_y).abs() > vis_h_ov + 36.0 {
                        continue;
                    }
                    let mut arrow_drawn = false;

                    for &en_nb in &self.sim.provinces[bp].neighbors {
                        if self.sim.provinces[en_nb].owner != enemy {
                            continue;
                        }
                        let key = (bp.min(en_nb), bp.max(en_nb));
                        let pg_en = self.prov_geom[en_nb];
                        let (ex, ey) = (pg_en.px, pg_en.py);
                        let exs = bp_x + shortest_dx(bp_x, ex);

                        if let Some(segs) = self.shared_borders.get(&key) {
                            let mut mid_sx = 0.0f32;
                            let mut mid_sy = 0.0f32;
                            let mut mid_n = 0.0f32;
                            let step_px = if rel_z < 2.0 { 18.0 } else if rel_z < 3.2 { 13.0 } else { 9.5 };

                            for &(x1, y1, x2, y2) in segs {
                                let seg_len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
                                let steps = (seg_len / step_px).ceil().max(1.0) as usize;
                                // Усредняем центр границы относительно bp_x для корректного wrap
                                let mx_raw = (x1 + x2) * 0.5;
                                let my_raw = (y1 + y2) * 0.5;
                                let mx_ref = bp_x + shortest_dx(bp_x, mx_raw);
                                mid_sx += mx_ref * seg_len.max(1.0);
                                mid_sy += my_raw * seg_len.max(1.0);
                                mid_n += seg_len.max(1.0);

                                for wrap in wraps.clone() {
                                    let ox = wrap as f32 * MAP_W as f32;
                                    if (mx_ref + ox - self.cam_x).abs() > vis_w + 42.0 {
                                        continue;
                                    }
                                    let mut prev_pt: Option<Vec2> = None;
                                    for st in 0..=steps {
                                        let t = st as f32 / steps as f32;
                                        let wx = x1 + (x2 - x1) * t;
                                        let wy = y1 + (y2 - y1) * t;
                                        let h = self.atlas.sample_height(wx.rem_euclid(MAP_W as f32), wy) + 0.34;
                                        let cur = Self::project_3d(&vp, wx + ox, h, wy);
                                        if let (Some(p0), Some(p1)) = (prev_pt, cur) {
                                            if !((p0.x < -80.0 && p1.x < -80.0) || (p0.x > sw + 80.0 && p1.x > sw + 80.0)) {
                                                draw_line(p0.x, p0.y, p1.x, p1.y, line_w * 2.05, casing_col);
                                                draw_line(p0.x, p0.y, p1.x, p1.y, line_w * 1.45, glow_col);
                                                draw_line(p0.x, p0.y, p1.x, p1.y, line_w, base_col);
                                            }
                                        }
                                        prev_pt = cur;
                                    }
                                }
                            }

                            // Стрелка наступления стартует прямо от реальной линии границы в сторону врага
                            if !arrow_drawn && mid_n > 0.0 && (army.execute_plan || is_sel) {
                                arrow_drawn = true;
                                let bmx = mid_sx / mid_n;
                                let bmy = mid_sy / mid_n;
                                let arrow_a = if army.execute_plan {
                                    (175.0 + 80.0 * pulse) as u8
                                } else {
                                    165
                                };
                                let arrow_col = Color::from_rgba(army.color[0], army.color[1], army.color[2], arrow_a);
                                let bh = self.atlas.sample_height(bmx.rem_euclid(MAP_W as f32), bmy) + 0.36;
                                for wrap in wraps.clone() {
                                    let ox = wrap as f32 * MAP_W as f32;
                                    if (bmx + ox - self.cam_x).abs() > vis_w + 48.0 {
                                        continue;
                                    }
                                    let Some(s1) = Self::project_3d(&vp, bmx + ox, bh, bmy) else { continue; };
                                    let Some(s2) = Self::project_3d(&vp, exs + ox, pg_en.h_center + 0.32, ey) else { continue; };
                                    if (s1.x < -80.0 && s2.x < -80.0) || (s1.x > sw + 80.0 && s2.x > sw + 80.0) {
                                        continue;
                                    }
                                    let reach = if army.execute_plan { 0.85 } else { 0.58 };
                                    let tip = s1.lerp(s2, reach);
                                    let dir = (tip - s1).normalize_or_zero();
                                    if dir.length_squared() < 0.01 {
                                        continue;
                                    }
                                    let perp = vec2(-dir.y, dir.x);
                                    let aw = if army.execute_plan { 3.2 * s } else { 2.2 * s };
                                    draw_line(s1.x, s1.y, tip.x, tip.y, aw, arrow_col);
                                    draw_triangle(
                                        tip,
                                        tip - dir * 8.0 * s + perp * 4.8 * s,
                                        tip - dir * 8.0 * s - perp * 4.8 * s,
                                        arrow_col,
                                    );
                                }
                            }
                        } else {
                            // Резервная линия для морских проливов без общей пиксельной границы
                            let mx = (bp_x + exs) * 0.5;
                            let my = (bp_y + ey) * 0.5;
                            let dx = exs - bp_x;
                            let dy = ey - bp_y;
                            let len = (dx * dx + dy * dy).sqrt().max(1.0);
                            let px = -dy / len * 6.0;
                            let py = dx / len * 6.0;
                            for wrap in wraps.clone() {
                                let ox = wrap as f32 * MAP_W as f32;
                                if (mx + ox - self.cam_x).abs() > vis_w + 32.0 {
                                    continue;
                                }
                                let Some(p0) = Self::project_3d(&vp, mx - px + ox, pg_bp.h_center + 0.34, my - py) else { continue; };
                                let Some(p1) = Self::project_3d(&vp, mx + px + ox, pg_en.h_center + 0.34, my + py) else { continue; };
                                draw_line(p0.x, p0.y, p1.x, p1.y, line_w * 1.6, casing_col);
                                draw_line(p0.x, p0.y, p1.x, p1.y, line_w, base_col);
                            }
                        }
                    }
                }
            }
        }

        // Линии соседей и золотое кольцо выбранной провинции
        if let Some(sel) = self.selected_prov {
            let pg_s = self.prov_geom[sel];
            let (px, py) = (pg_s.px, pg_s.py);
            for wrap in wraps.clone() {
                let ox = wrap as f32 * MAP_W as f32;
                let Some(p1) = Self::project_3d(&vp, px + ox, pg_s.h_center + 0.22, py) else { continue; };
                for &nb in &self.sim.provinces[sel].neighbors {
                    let pg_n = self.prov_geom[nb];
                    let (nx, ny) = (pg_n.px, pg_n.py);
                    let nx_short = px + shortest_dx(px, nx);
                    let Some(p2) = Self::project_3d(&vp, nx_short + ox, pg_n.h_center + 0.22, ny) else { continue; };
                    if (p1.x < -80.0 && p2.x < -80.0) || (p1.x > sw + 80.0 && p2.x > sw + 80.0) {
                        continue;
                    }
                    let is_enemy = self.sim.is_at_war(self.sim.provinces[sel].owner, self.sim.provinces[nb].owner);
                    let col = if is_enemy {
                        Color::from_rgba(245, 75, 75, 220)
                    } else {
                        Color::from_rgba(110, 245, 140, 220)
                    };
                    if self.order_mode || is_enemy {
                        draw_line(p1.x, p1.y, p2.x, p2.y, 2.0 * s, col);
                    }
                    if self.order_mode {
                        draw_circle_lines(p2.x, p2.y, 11.0 * s, 2.0 * s, col);
                    }
                }
                if p1.x >= -40.0 && p1.x <= sw + 40.0 && p1.y >= 40.0 * s && p1.y <= sh + 40.0 {
                    draw_circle_lines(p1.x, p1.y, 13.0 * s, 2.4 * s, GOLD);
                }
            }
        }

        // Стрелки движения и атаки дивизий игрока (поддержка многошаговых маршрутов HoI4!)
        if self.started {
            for d in &self.sim.divisions {
                if d.owner != self.player {
                    continue;
                }
                if let Some(first_target) = d.moving_to {
                    let mut prev_p = d.province;
                    let total_hops = 1 + d.move_path.len();
                    for hop_i in 0..total_hops {
                        let next_p = if hop_i == 0 { first_target } else { d.move_path[hop_i - 1] };
                        let pg1 = self.prov_geom[prev_p];
                        let pg2 = self.prov_geom[next_p];
                        let (x1, y1) = (pg1.px, pg1.py);
                        let (x2, y2) = (pg2.px, pg2.py);
                        if (y1 - self.cam_y).abs() > vis_h_ov + 40.0 && (y2 - self.cam_y).abs() > vis_h_ov + 40.0 {
                            prev_p = next_p;
                            continue;
                        }
                        let x2_short = x1 + shortest_dx(x1, x2);
                        let is_sea_leg = self.sim.is_sea_crossing(prev_p, next_p);
                        let hostile = self.sim.is_at_war(d.owner, self.sim.provinces[next_p].owner);
                        let col = if is_sea_leg {
                            if hostile {
                                Color::from_rgba(248, 128, 62, 240)
                            } else {
                                Color::from_rgba(68, 224, 248, 238)
                            }
                        } else if hostile {
                            if hop_i == 0 { RED } else { Color::from_rgba(235, 92, 82, 185) }
                        } else if hop_i == 0 {
                            Color::from_rgba(110, 240, 138, 235)
                        } else {
                            Color::from_rgba(110, 240, 138, 165)
                        };
                        let is_last = hop_i + 1 == total_hops;
                        for wrap in wraps.clone() {
                            let ox = wrap as f32 * MAP_W as f32;
                            if (x1 + ox - self.cam_x).abs() > vis_w + 48.0 && (x2_short + ox - self.cam_x).abs() > vis_w + 48.0 {
                                continue;
                            }
                            let Some(s1) = Self::project_3d(&vp, x1 + ox, pg1.h_center + 0.26, y1) else { continue; };
                            let Some(s2) = Self::project_3d(&vp, x2_short + ox, pg2.h_center + 0.26, y2) else { continue; };
                            if (s1.x < -80.0 && s2.x < -80.0) || (s1.x > sw + 80.0 && s2.x > sw + 80.0) {
                                continue;
                            }
                            if is_sea_leg {
                                let segs = 10;
                                for si in 0..segs {
                                    if si % 2 == 1 { continue; }
                                    let t0 = si as f32 / segs as f32;
                                    let t1 = (si + 1) as f32 / segs as f32;
                                    draw_line(s1.lerp(s2, t0).x, s1.lerp(s2, t0).y, s1.lerp(s2, t1).x, s1.lerp(s2, t1).y, 2.4 * s, col);
                                }
                                let mid = s1.lerp(s2, 0.5);
                                draw_circle(mid.x, mid.y, 7.2 * s, Color::from_rgba(12, 28, 42, 232));
                                draw_circle_lines(mid.x, mid.y, 7.2 * s, 1.1 * s, col);
                                draw_anchor_mini_icon(mid.x, mid.y, 10.5 * s, col);
                            } else {
                                draw_line(s1.x, s1.y, s2.x, s2.y, if hop_i == 0 { 2.6 * s } else { 2.0 * s }, col);
                            }
                            if is_last {
                                let dir = (s2 - s1).normalize_or_zero();
                                let perp = vec2(-dir.y, dir.x);
                                let tip = s1.lerp(s2, 0.84);
                                draw_triangle(
                                    tip,
                                    tip - dir * 8.0 * s + perp * 4.5 * s,
                                    tip - dir * 8.0 * s - perp * 4.5 * s,
                                    col,
                                );
                            } else {
                                draw_circle(s2.x, s2.y, 2.8 * s, col);
                            }
                        }
                        prev_p = next_p;
                    }
                }
            }
        }

        // Фишки дивизий в стиле HoI4: скрыты при выборе страны (!self.started),
        // а после старта — быстрые и лёгкие для GPU
        if self.started && self.active_tab != 1 {
            let cs = s * (self.zoom / 2.2).clamp(0.66, 1.02);
            let show_text_far = rel_z >= 1.85;

            let draw_div_counter = |pos: Vec2, owner: usize, count: u32, org_r: f32, hp_r: f32, vk: BattalionKind, selected: bool, moving: bool, army_col: Option<[u8; 3]>| {
                let is_mine = owner == self.player;
                let enemy = self.sim.is_at_war(self.player, owner);
                let detailed = show_text_far || is_mine || enemy || count > 1 || moving || selected;

                let bw = if detailed { 33.0 * cs } else { 18.0 * cs };
                let bh = if detailed { 15.5 * cs } else { 11.0 * cs };
                let y_off = if in_3d_units { 12.0 * cs } else { 0.0 };
                let rx = pos.x - bw * 0.5;
                let ry = pos.y - bh * 0.5 + y_off;
                let c = self.sim.countries[owner].color;
                let col_c = Color::from_rgba(c[0], c[1], c[2], 255);
                let border = if selected {
                    GOLD
                } else if enemy {
                    RED
                } else if moving {
                    Color::from_rgba(120, 245, 145, 255)
                } else if is_mine {
                    WHITE
                } else {
                    Color::from_rgba(155, 165, 180, 210)
                };

                if detailed {
                    draw_rectangle(rx, ry, bw, bh, Color::from_rgba(18, 22, 28, 232));
                    draw_rectangle(rx, ry, 13.5 * cs, bh - 3.4 * cs, col_c);
                    draw_bat_icon(vk, rx + 6.8 * cs, ry + (bh - 3.4 * cs) * 0.5, 10.0 * cs);
                    draw_txt(&format!("{}", count), rx + 16.0 * cs, ry + 10.2 * cs, 10.5 * cs, WHITE, font);
                    let bar_w = bw - 2.0 * cs;
                    draw_rectangle(rx + 1.0 * cs, ry + bh - 3.4 * cs, bar_w * org_r, 1.7 * cs, Color::from_rgba(84, 226, 98, 255));
                    draw_rectangle(rx + 1.0 * cs, ry + bh - 1.7 * cs, bar_w * hp_r, 1.4 * cs, Color::from_rgba(244, 158, 42, 255));
                } else {
                    draw_rectangle(rx, ry, bw, bh, col_c);
                    draw_rectangle(rx, ry + bh - 2.2 * cs, bw * org_r, 2.2 * cs, Color::from_rgba(84, 226, 98, 255));
                }
                if let Some(ac) = army_col {
                    draw_rectangle(rx, ry - 2.2 * cs, bw, 2.2 * cs, Color::from_rgba(ac[0], ac[1], ac[2], 255));
                }
                draw_rectangle_lines(rx, ry, bw, bh, if selected || enemy { 1.3 * cs } else { 0.9 * cs }, border);
            };

            for (pid, st_opt) in self.prov_stacks.iter().enumerate() {
                let Some(st) = st_opt else { continue; };
                let pg = self.prov_geom[pid];
                if (pg.py - self.cam_y).abs() > vis_h_ov {
                    continue;
                }
                let avg_org = st.org_sum / st.count as f32;
                let avg_hp = st.hp_sum / st.count as f32;
                let is_sel = self.selected_prov == Some(pid);
                for wrap in wraps.clone() {
                    let wx = pg.px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w {
                        continue;
                    }
                    let Some(pos) = Self::project_3d(&vp, wx, pg.h_center + 0.20, pg.py) else { continue; };
                    if pos.x < -30.0 || pos.x > sw + 30.0 || pos.y < 44.0 * s || pos.y > sh + 20.0 {
                        continue;
                    }
                    draw_div_counter(pos, st.owner, st.count, avg_org, avg_hp, st.vk, is_sel, false, st.army_color);
                }
            }

            // Фишки движущихся дивизий игрока
            for d in &self.sim.divisions {
                if d.owner != self.player {
                    continue;
                }
                let Some(target) = d.moving_to else { continue; };
                let pg1 = self.prov_geom[d.province];
                let pg2 = self.prov_geom[target];
                let t = (d.move_progress / 100.0).clamp(0.05, 0.95);
                let mx = pg1.px + shortest_dx(pg1.px, pg2.px) * t;
                let my = pg1.py + (pg2.py - pg1.py) * t;
                if (my - self.cam_y).abs() > vis_h_ov {
                    continue;
                }
                let max_org = self.sim.countries[d.owner]
                    .templates
                    .get(d.template_idx)
                    .map(|tpl| tpl.max_org.max(1.0))
                    .unwrap_or(60.0);
                let vk = self.sim.countries[d.owner]
                    .templates
                    .get(d.template_idx)
                    .map(template_visual_kind)
                    .unwrap_or(BattalionKind::Infantry);
                let mut div_h: Option<f32> = None;
                for wrap in wraps.clone() {
                    let wx = mx + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w {
                        continue;
                    }
                    let h = *div_h.get_or_insert_with(|| self.atlas.sample_height(mx.rem_euclid(MAP_W as f32), my) + 0.24);
                    let Some(pos) = Self::project_3d(&vp, wx, h, my) else { continue; };
                    if pos.x < -30.0 || pos.x > sw + 30.0 || pos.y < 44.0 * s || pos.y > sh + 20.0 {
                        continue;
                    }
                    let ac = d.army_id.and_then(|aid| self.sim.army_color_by_id(aid));
                    let at_sea = self.sim.is_sea_crossing(d.province, target);
                    draw_div_counter(
                        pos,
                        d.owner,
                        1,
                        (d.org / max_org).clamp(0.0, 1.0),
                        (d.hp / 100.0).clamp(0.0, 1.0),
                        vk,
                        false,
                        true,
                        ac,
                    );
                    if at_sea {
                        let ccol = Color::from_rgba(68, 224, 248, 255);
                        draw_circle(pos.x + 17.5 * s, pos.y - 6.5 * s, 6.2 * s, Color::from_rgba(12, 32, 48, 245));
                        draw_circle_lines(pos.x + 17.5 * s, pos.y - 6.5 * s, 6.2 * s, 1.1 * s, ccol);
                        draw_anchor_mini_icon(pos.x + 17.5 * s, pos.y - 6.5 * s, 9.0 * s, ccol);
                    }
                }
            }
        }

        // Счётчики дивизий другой страны на границе с позициями игрока
        if self.started && self.active_tab != 1 {
            let np = self.sim.provinces.len();
            self.border_flags_buf.resize(np, false);
            self.border_flags_buf.fill(false);
            self.shown_enemy_buf.resize(np, false);
            self.shown_enemy_buf.fill(false);
            self.owner_div_buf.resize(np, 0);
            self.owner_div_buf.fill(0);
            for d in &self.sim.divisions {
                if d.province >= np {
                    continue;
                }
                if d.owner == self.player && (self.prov_geom[d.province].py - self.cam_y).abs() <= vis_h_ov + 28.0 {
                    let has_foreign_nb = self.sim.provinces[d.province]
                        .neighbors
                        .iter()
                        .any(|&nb| self.sim.provinces[nb].owner != self.player);
                    if has_foreign_nb {
                        self.border_flags_buf[d.province] = true;
                    }
                }
                if d.owner == self.sim.provinces[d.province].owner {
                    self.owner_div_buf[d.province] += 1;
                }
            }
            let bs = s * (rel_z / 2.0).clamp(0.65, 1.02);
            for (pid, p) in self.sim.provinces.iter().enumerate() {
                if !self.border_flags_buf[pid] {
                    continue;
                }
                for &nb in &p.neighbors {
                    let n_own = self.sim.provinces[nb].owner;
                    if n_own == self.player || self.shown_enemy_buf[nb] {
                        continue;
                    }
                    let cnt = self.owner_div_buf[nb] as usize;
                    if cnt == 0 {
                        continue;
                    }
                    let pg_nb = self.prov_geom[nb];
                    if (pg_nb.py - self.cam_y).abs() > vis_h_ov + 24.0 {
                        continue;
                    }
                    self.shown_enemy_buf[nb] = true;
                    let at_war = self.sim.is_at_war(self.player, n_own);
                    let tag = self.sim.countries[n_own].tag;
                    let col = self.sim.countries[n_own].color;
                    let lbl = format!("{}:{}", tag, cnt);
                    let bw = (38.0 + lbl.chars().count() as f32 * 4.5).max(44.0) * bs;
                    let bh = 15.0 * bs;
                    for wrap in wraps.clone() {
                        let wx = pg_nb.px + wrap as f32 * MAP_W as f32;
                        if (wx - self.cam_x).abs() > vis_w + 30.0 {
                            continue;
                        }
                        let Some(pos) = Self::project_3d(&vp, wx, pg_nb.h_center + 0.28, pg_nb.py) else { continue; };
                        if pos.x < -40.0 || pos.x > sw + 40.0 || pos.y < 46.0 * s || pos.y > sh {
                            continue;
                        }
                        let rx = pos.x - bw * 0.5;
                        let ry = pos.y - bh * 0.5 - 10.0 * bs;
                        draw_rectangle(rx, ry, bw, bh, Color::from_rgba(16, 20, 28, 232));
                        draw_rectangle(rx, ry, 4.0 * bs, bh, Color::from_rgba(col[0], col[1], col[2], 255));
                        draw_rectangle_lines(
                            rx,
                            ry,
                            bw,
                            bh,
                            1.1 * bs,
                            if at_war { RED } else { Color::from_rgba(235, 195, 95, 235) },
                        );
                        draw_txt(
                            &lbl,
                            rx + 6.5 * bs,
                            ry + 11.2 * bs,
                            10.2 * bs,
                            if at_war { Color::from_rgba(255, 130, 120, 255) } else { WHITE },
                            font,
                        );
                    }
                }
            }
        }

        // Подсветка провинций на карте во время мирной конференции
        if let Some(pc) = &self.sim.peace_conf {
            let cands = self.sim.peace_candidates(pc);
            let pulse = 0.60 + 0.40 * (self.anim_time * 4.0).sin();
            for (pid, is_occ) in cands {
                let (px, py) = lonlat_to_pixel(self.sim.provinces[pid].lon, self.sim.provinces[pid].lat);
                let claimed_opt = pc.claims.iter().find(|&&(cp, _)| cp == pid).map(|&(_, r)| r);
                for wrap in wraps.clone() {
                    let Some(pos) = Self::project_3d(&vp, px + wrap as f32 * MAP_W as f32, self.prov_geom[pid].h_center + 0.26, py) else { continue; };
                    if pos.x < -30.0 || pos.x > sw + 30.0 || pos.y < 60.0 * s || pos.y > sh {
                        continue;
                    }
                    if let Some(recip) = claimed_opt {
                        let rc = self.sim.countries[recip].color;
                        let fill_a = (95.0 + 45.0 * pulse) as u8;
                        draw_circle(pos.x, pos.y, 9.5 * s, Color::from_rgba(rc[0], rc[1], rc[2], fill_a));
                        draw_circle_lines(pos.x, pos.y, 11.5 * s, 2.4 * s, GOLD);
                    } else {
                        let ring_col = if is_occ {
                            Color::from_rgba(110, 235, 138, 220)
                        } else {
                            Color::from_rgba(245, 200, 92, 180)
                        };
                        draw_circle_lines(pos.x, pos.y, 9.0 * s, 1.6 * s, ring_col);
                    }
                }
            }
        }

        // Плашки ячеек стройки на карте (когда открыта вкладка СТРОЙКА)
        if self.started && self.active_tab == 1 {
            let bs = s * (self.zoom / 2.6).clamp(0.62, 1.05);
            let show_all = rel_z >= 2.20;
            let show_major = rel_z >= 1.25;

            for (pid, p) in self.sim.provinces.iter().enumerate() {
                if p.owner != self.player {
                    continue;
                }
                if self.build_brush == Some(BuildKind::Dockyard) && !p.coastal {
                    continue;
                }
                let pg = self.prov_geom[pid];
                if (pg.py - self.cam_y).abs() > vis_h_ov {
                    continue;
                }
                let q_fac = self.sim.queued_factory_slots(self.player, pid);
                let q_inf = self.sim.queued_kind_count(self.player, pid, BuildKind::Infrastructure) as u32;
                let q_fort = self.sim.queued_kind_count(self.player, pid, BuildKind::Fort) as u32;
                let q_air = self.sim.queued_kind_count(self.player, pid, BuildKind::Airbase) as u32;
                let has_any_q = q_fac + q_inf + q_fort + q_air > 0;

                if !show_all && self.build_brush != Some(BuildKind::Dockyard) {
                    if show_major {
                        if !has_any_q && p.total_slots() < 6 {
                            continue;
                        }
                    } else if !has_any_q {
                        continue;
                    }
                }

                let (px, py) = (pg.px, pg.py);
                let (top_str, bot_str, is_full, is_queued, bot_col) = match self.build_brush {
                    Some(BuildKind::Infrastructure) => {
                        let cur = p.infrastructure as u32;
                        let t = if q_inf > 0 { format!("{}+{}/5", cur, q_inf) } else { format!("{}/5", cur) };
                        let pct = self.sim.infra_speed_pct(pid);
                        let bc = if pct >= 60 {
                            Color::from_rgba(110, 235, 130, 255)
                        } else if pct >= 30 {
                            Color::from_rgba(240, 200, 82, 255)
                        } else {
                            Color::from_rgba(240, 145, 72, 255)
                        };
                        (t, format!("+{}%", pct), cur + q_inf >= 5, q_inf > 0, bc)
                    }
                    Some(BuildKind::Fort) => {
                        let cur = p.forts as u32;
                        let t = if q_fort > 0 { format!("{}+{}/5", cur, q_fort) } else { format!("{}/5", cur) };
                        (t, format!("+{}%", cur * 12), cur + q_fort >= 5, q_fort > 0, Color::from_rgba(195, 210, 228, 255))
                    }
                    Some(BuildKind::Airbase) => {
                        let cur = p.airbase as u32;
                        let t = if q_air > 0 { format!("{}+{}/5", cur, q_air) } else { format!("{}/5", cur) };
                        (t, format!("{} зв.", cur), cur + q_air >= 5, q_air > 0, Color::from_rgba(205, 165, 255, 255))
                    }
                    _ => {
                        let used = p.used_slots();
                        let cap = p.total_slots();
                        let t = if q_fac > 0 { format!("{}+{}/{}", used, q_fac, cap) } else { format!("{}/{}", used, cap) };
                        let pct = self.sim.infra_speed_pct(pid);
                        let bc = if pct >= 60 {
                            Color::from_rgba(110, 235, 130, 255)
                        } else if pct >= 30 {
                            Color::from_rgba(240, 200, 82, 255)
                        } else {
                            Color::from_rgba(240, 145, 72, 255)
                        };
                        (t, format!("+{}%", pct), used + q_fac >= cap, q_fac > 0, bc)
                    }
                };

                let bw = 46.0 * bs;
                let bh = 23.0 * bs;
                let border_col = if is_queued {
                    self.build_brush.map(build_kind_color).unwrap_or(GOLD)
                } else if is_full {
                    Color::from_rgba(195, 72, 72, 230)
                } else {
                    Color::from_rgba(110, 122, 138, 215)
                };
                let top_col = if is_full && !is_queued {
                    Color::from_rgba(235, 120, 110, 255)
                } else if is_queued {
                    GOLD
                } else {
                    WHITE
                };

                for wrap in wraps.clone() {
                    let wx = px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w {
                        continue;
                    }
                    let Some(pos) = Self::project_3d(&vp, wx, pg.h_center + 0.22, py) else { continue; };
                    if pos.x < -40.0 || pos.x > sw + 40.0 || pos.y < 44.0 * s || pos.y > sh {
                        continue;
                    }
                    let rx = pos.x - bw * 0.5;
                    let ry = pos.y - bh * 0.5;
                    draw_rectangle(rx, ry, bw, bh, Color::from_rgba(16, 20, 26, 222));
                    draw_rectangle(rx, ry, bw, bh * 0.48, Color::from_rgba(28, 34, 44, 210));
                    draw_rectangle_lines(rx, ry, bw, bh, 1.1 * bs, border_col);

                    draw_txt(&top_str, rx + 5.0 * bs, ry + 9.5 * bs, 9.8 * bs, top_col, font);
                    let ix = rx + 5.5 * bs;
                    let iy = ry + 13.5 * bs;
                    draw_rectangle(ix, iy, 5.0 * bs, 6.5 * bs, Color::from_rgba(235, 152, 42, 235));
                    draw_rectangle(ix + 1.4 * bs, iy + 1.0 * bs, 2.2 * bs, 4.5 * bs, Color::from_rgba(24, 28, 34, 255));
                    draw_txt(&bot_str, rx + 13.0 * bs, ry + 20.5 * bs, 9.5 * bs, bot_col, font);
                }
            }
        }

        // Значки флотов в портах, интерактивные морские зоны и авиазвенья на аэродромах (вкладка ФЛОТ/АВИА)
        if self.started && self.active_tab == 4 {
            let bs = s * (self.zoom / 2.5).clamp(0.7, 1.1);
            // Интерактивные бейджи 12 морских регионов HoI4 (видны в режиме ФЛОТ)
            if self.nav_air_mode == 0 {
                let sel_zone = self
                    .sim
                    .fleets
                    .iter()
                    .filter(|f| f.owner == self.player)
                    .nth(self.selected_fleet_idx)
                    .map(|f| f.sea_zone);
                for z in 0..(SEA_ZONE_COUNT as u8) {
                    let (zlon, zlat) = sea_zone_anchor(z);
                    let (zx, zy) = lonlat_to_pixel(zlon, zlat);
                    if (zy - self.cam_y).abs() > vis_h_ov + 30.0 {
                        continue;
                    }
                    let (my_p, en_p) = self.sim.sea_zone_supremacy_pair(self.player, z);
                    let pct = self.sim.sea_zone_supremacy_pct(self.player, z);
                    let is_sel = sel_zone == Some(z);
                    let has_mine = my_p > 0.1;
                    let border_col = if is_sel {
                        GOLD
                    } else if en_p > 0.1 && pct < 50 {
                        Color::from_rgba(242, 92, 82, 240)
                    } else if has_mine {
                        Color::from_rgba(78, 224, 152, 238)
                    } else {
                        Color::from_rgba(88, 168, 208, 210)
                    };
                    let bw = 76.0 * s;
                    let bh = 28.0 * s;
                    for wrap in wraps.clone() {
                        let wx = zx + wrap as f32 * MAP_W as f32;
                        if (wx - self.cam_x).abs() > vis_w + 40.0 {
                            continue;
                        }
                        let Some(pos) = Self::project_3d(&vp, wx, 0.25, zy) else { continue; };
                        if pos.x < -20.0 || pos.x > sw + 20.0 || pos.y < 64.0 * s || pos.y > sh - 16.0 * s {
                            continue;
                        }
                        let rx = pos.x - bw * 0.5;
                        let ry = pos.y - bh * 0.5;
                        draw_rectangle(rx, ry, bw, bh, Color::from_rgba(12, 24, 38, if is_sel { 244 } else { 218 }));
                        draw_rectangle_lines(rx, ry, bw, bh, if is_sel { 1.8 * s } else { 1.1 * s }, border_col);
                        draw_txt_centered(sea_zone_short(z), pos.x, ry + 11.2 * s, 8.8 * s, if is_sel { GOLD } else { Color::from_rgba(190, 232, 250, 255) }, font);
                        let sub = if my_p + en_p < 0.1 {
                            "нет флота".to_string()
                        } else {
                            format!("{}% госп.", pct)
                        };
                        draw_txt_centered(&sub, pos.x, ry + 22.8 * s, 8.6 * s, border_col, font);
                    }
                }
                // При перебазировании флота подсвечиваем дружественные прибрежные порты
                if self.rebase_fleet_idx.is_some() {
                    let pulse = 0.6 + 0.4 * (self.anim_time * 5.0).sin();
                    for (pid, p) in self.sim.provinces.iter().enumerate() {
                        if !p.coastal || !self.sim.is_friendly_territory(self.player, pid) {
                            continue;
                        }
                        let pg = self.prov_geom[pid];
                        if (pg.py - self.cam_y).abs() > vis_h_ov {
                            continue;
                        }
                        for wrap in wraps.clone() {
                            let wx = pg.px + wrap as f32 * MAP_W as f32;
                            if (wx - self.cam_x).abs() > vis_w {
                                continue;
                            }
                            let Some(pos) = Self::project_3d(&vp, wx, pg.h_center + 0.25, pg.py) else { continue; };
                            if pos.x < -16.0 || pos.x > sw + 16.0 || pos.y < 64.0 * s || pos.y > sh - 16.0 * s {
                                continue;
                            }
                            draw_circle_lines(pos.x, pos.y, (8.0 + 3.0 * pulse) * s, 1.8 * s, Color::from_rgba(68, 224, 248, 235));
                        }
                    }
                }
            }
            for f in &self.sim.fleets {
                if f.owner != self.player {
                    continue;
                }
                let pg = self.prov_geom[f.port_province];
                if (pg.py - self.cam_y).abs() > vis_h_ov {
                    continue;
                }
                let (px, py) = (pg.px, pg.py);
                for wrap in wraps.clone() {
                    let wx = px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w {
                        continue;
                    }
                    let Some(pos) = Self::project_3d(&vp, wx, pg.h_center + 0.22, py) else { continue; };
                    if pos.x < -40.0 || pos.x > sw + 40.0 {
                        continue;
                    }
                    let bw = 58.0 * bs;
                    let bh = 20.0 * bs;
                    draw_rectangle(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, Color::from_rgba(14, 34, 48, 240));
                    draw_rectangle_lines(pos.x - bw * 0.5, pos.y - bh * 0.5, bw, bh, 1.3 * bs, Color::from_rgba(46, 214, 198, 255));
                    draw_anchor_mini_icon(pos.x - bw * 0.36, pos.y, 10.5 * bs, Color::from_rgba(120, 245, 235, 255));
                    draw_txt(
                        &format!("{}", f.total_ships()),
                        pos.x - bw * 0.10,
                        pos.y + 4.0 * bs,
                        10.5 * bs,
                        Color::from_rgba(120, 245, 235, 255),
                        font,
                    );
                }
            }
            for w in &self.sim.air_wings {
                if w.owner != self.player {
                    continue;
                }
                let (px, py) = lonlat_to_pixel(self.sim.provinces[w.province].lon, self.sim.provinces[w.province].lat);
                for wrap in wraps.clone() {
                    let Some(pos) = Self::project_3d(&vp, px + wrap as f32 * MAP_W as f32, self.atlas.sample_height(px, py - 8.0) + 0.24, py - 8.0) else { continue; };
                    if pos.x < -40.0 || pos.x > sw + 40.0 {
                        continue;
                    }
                    draw_circle_lines(pos.x, pos.y, 18.0 * bs, 1.6 * bs, Color::from_rgba(186, 138, 248, 220));
                    draw_build_icon(BuildKind::Airbase, pos.x, pos.y, 18.0 * bs);
                }
            }
        }

        // Подписи столиц и крупных городов (приоритет по city_tier + factories, кэш ширин и высот!)
        if rel_z >= 1.45 && self.active_tab != 1 && self.screen != AppScreen::MainMenu {
            let min_fac = if rel_z >= 3.40 { 2 } else if rel_z >= 2.20 { 4 } else { 999 };
            let draw_shadow = rel_z >= 2.40;
            let fsz = (8.8 + (rel_z - 1.45) * 0.60).clamp(8.8, 12.2) * s;
            let w_scale = fsz * 0.10;
            self.placed_labels.clear();

            const LABEL_CELL: f32 = 64.0;
            let grid_w = ((sw / LABEL_CELL).ceil() as usize).max(1);
            let grid_h = ((sh / LABEL_CELL).ceil() as usize).max(1);
            let grid_len = grid_w * grid_h;
            if self.label_grid.len() != grid_len {
                self.label_grid = (0..grid_len).map(|_| Vec::with_capacity(8)).collect();
            } else {
                for cell in &mut self.label_grid {
                    cell.clear();
                }
            }
            self.label_grid_w = grid_w;
            self.label_grid_h = grid_h;

            for &pid in &self.label_order {
                let p = &self.sim.provinces[pid];
                let pg = self.prov_geom[pid];
                let fac = p.civ_factories + p.mil_factories;
                if pg.city_tier < 2 && fac < min_fac && !(rel_z >= 2.20 && pg.city_tier == 1) {
                    continue;
                }
                if (pg.py - self.cam_y).abs() > vis_h_ov {
                    continue;
                }
                let lbl = short_city_label(p.name);
                let lw = pg.city_w10 * w_scale + 8.0 * s;
                let lh = fsz + 3.0 * s;
                let h_y = pg.h_center + 0.16;
                for wrap in wraps.clone() {
                    let wx = pg.px + wrap as f32 * MAP_W as f32;
                    if (wx - self.cam_x).abs() > vis_w + 18.0 {
                        continue;
                    }
                    let Some(pos) = Self::project_3d(&vp, wx, h_y, pg.py) else { continue; };
                    if pos.x < 10.0 || pos.x > sw - 20.0 || pos.y < 68.0 * s || pos.y > sh - 20.0 * s {
                        continue;
                    }
                    let y_off = if self.started && self.prov_stacks[pid].is_some() { -18.0 * s } else { -8.0 * s };
                    let lx = pos.x - lw * 0.5;
                    let ly = pos.y + y_off - lh;
                    let cell_x0 = ((lx / LABEL_CELL).floor() as isize)
                        .clamp(0, self.label_grid_w as isize - 1) as usize;
                    let cell_y0 = ((ly / LABEL_CELL).floor() as isize)
                        .clamp(0, self.label_grid_h as isize - 1) as usize;
                    let cell_x1 = (((lx + lw) / LABEL_CELL).floor() as isize)
                        .clamp(0, self.label_grid_w as isize - 1) as usize;
                    let cell_y1 = (((ly + lh) / LABEL_CELL).floor() as isize)
                        .clamp(0, self.label_grid_h as isize - 1) as usize;

                    let mut overlaps = false;
                    'label_cells: for cy in cell_y0..=cell_y1 {
                        for cx in cell_x0..=cell_x1 {
                            let cell_idx = cy * self.label_grid_w + cx;
                            for &placed_idx in &self.label_grid[cell_idx] {
                                let (ax, ay, aw, ah) = self.placed_labels[placed_idx];
                                if lx < ax + aw && lx + lw > ax && ly < ay + ah && ly + lh > ay {
                                    overlaps = true;
                                    break 'label_cells;
                                }
                            }
                        }
                    }
                    if overlaps {
                        continue;
                    }
                    let placed_idx = self.placed_labels.len();
                    self.placed_labels.push((lx, ly, lw, lh));
                    for cy in cell_y0..=cell_y1 {
                        for cx in cell_x0..=cell_x1 {
                            let cell_idx = cy * self.label_grid_w + cx;
                            self.label_grid[cell_idx].push(placed_idx);
                        }
                    }
                    let is_cap = pg.city_tier == 2;
                    draw_circle(
                        pos.x,
                        pos.y + y_off + 2.0 * s,
                        if is_cap { 3.0 * s } else if fac >= 6 { 2.6 * s } else { 2.0 * s },
                        if is_cap { Color::from_rgba(248, 212, 102, 245) } else { Color::from_rgba(232, 224, 186, 232) },
                    );
                    if draw_shadow || is_cap {
                        draw_txt(lbl, lx + 4.5 * s, ly + lh - 2.2 * s, fsz, Color::from_rgba(14, 16, 14, 228), font);
                    }
                    draw_txt(
                        lbl,
                        lx + 3.5 * s,
                        ly + lh - 3.2 * s,
                        fsz,
                        if is_cap {
                            Color::from_rgba(255, 244, 202, 252)
                        } else if fac >= 6 {
                            Color::from_rgba(246, 236, 196, 246)
                        } else {
                            Color::from_rgba(228, 226, 214, 230)
                        },
                        font,
                    );
                }
            }
        }
    }

    fn draw_country_select_modal(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let tap = self.tap_pos;
        let font = self.font.as_ref();

        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(8, 10, 14, 155));

        let win_w = (sw - 20.0 * s).min(796.0 * s);
        let win_h = (sh - 16.0 * s).min(436.0 * s);
        let wx = (sw - win_w) * 0.5;
        let wy = (sh - win_h) * 0.5;

        draw_rectangle(wx, wy, win_w, win_h, Color::from_rgba(18, 21, 26, 246));
        draw_rectangle(wx, wy, win_w, 26.0 * s, Color::from_rgba(26, 30, 36, 252));
        draw_line(wx, wy + 26.0 * s, wx + win_w, wy + 26.0 * s, 1.4 * s, Color::from_rgba(168, 138, 72, 235));
        draw_rectangle_lines(wx, wy, win_w, win_h, 2.0 * s, Color::from_rgba(168, 138, 72, 245));

        let mut back_to_main = false;
        if ui_button(wx + 6.0 * s, wy + 3.0 * s, 82.0 * s, 20.0 * s, "← МЕНЮ", false, s, tap, font) {
            back_to_main = true;
        }
        draw_txt_centered("ВЫБОР СТРАНЫ — 1910", wx + win_w * 0.5, wy + 18.5 * s, 15.0 * s, GOLD, font);

        const MAJORS: [usize; 7] = [0, 1, 2, 3, 4, 5, 6];
        let pad = 8.0 * s;
        let gap = 5.0 * s;
        let card_w = (win_w - pad * 2.0 - gap * 7.0) / 8.0;
        let card_h = (win_h * 0.355).clamp(112.0 * s, 156.0 * s);
        let top_y = wy + 32.0 * s;

        let mut picked_country: Option<usize> = None;
        let mut close_to_map = false;
        let mut start_game = false;
        let mut new_scroll = self.minor_flag_scroll;

        for (slot_i, &cid) in MAJORS.iter().enumerate() {
            if cid >= self.sim.countries.len() {
                continue;
            }
            let cx = wx + pad + slot_i as f32 * (card_w + gap);
            let is_sel = self.player == cid;
            let c_col = self.sim.countries[cid].color;
            let c_tag = self.sim.countries[cid].tag;
            let c_name = self.sim.countries[cid].name;
            let short_c = country_short_ru(c_tag, c_name);

            let card_bg = if is_sel {
                Color::from_rgba(46, 40, 26, 250)
            } else {
                Color::from_rgba(26, 30, 36, 248)
            };
            draw_rectangle(cx, top_y, card_w, card_h, card_bg);

            let port_h = card_h * 0.62;
            draw_leader_portrait(&mut self.portraits, cx + 3.0 * s, top_y + 3.0 * s, card_w - 6.0 * s, port_h, c_col, c_tag);

            let flag_y = top_y + port_h + 6.0 * s;
            let flag_h = (card_h * 0.19).clamp(18.0 * s, 28.0 * s);
            draw_country_flag_box(cx + 5.0 * s, flag_y, card_w - 10.0 * s, flag_h, c_col, c_tag, is_sel, s, font);

            let lbl = short_name(&short_c, 12);
            let lbl_sz = 9.8 * s;
            let lbl_w = lbl.chars().count() as f32 * lbl_sz * 0.48;
            draw_txt(
                &lbl,
                cx + ((card_w - lbl_w) * 0.5).max(3.0 * s),
                top_y + card_h - 5.5 * s,
                lbl_sz,
                if is_sel { GOLD } else { WHITE },
                font,
            );

            draw_rectangle_lines(
                cx,
                top_y,
                card_w,
                card_h,
                if is_sel { 2.2 * s } else { 1.0 * s },
                if is_sel { GOLD } else { Color::from_rgba(88, 94, 106, 230) },
            );

            if tap
                .map(|p| p.x >= cx && p.x <= cx + card_w && p.y >= top_y && p.y <= top_y + card_h)
                .unwrap_or(false)
            {
                picked_country = Some(cid);
            }
        }

        // 8-я карточка: «Другие страны» (открывает выбор прямо на карте)
        let ox = wx + pad + 7.0 * (card_w + gap);
        draw_rectangle(ox, top_y, card_w, card_h, Color::from_rgba(24, 28, 34, 248));
        let port_h = card_h * 0.62;
        draw_other_countries_silhouette(ox + 3.0 * s, top_y + 3.0 * s, card_w - 6.0 * s, port_h);
        let flag_y = top_y + port_h + 6.0 * s;
        let flag_h = (card_h * 0.19).clamp(18.0 * s, 28.0 * s);
        draw_rectangle(ox + 5.0 * s, flag_y, card_w - 10.0 * s, flag_h, Color::from_rgba(32, 38, 46, 255));
        draw_rectangle_lines(ox + 5.0 * s, flag_y, card_w - 10.0 * s, flag_h, 1.0 * s, GRAY);
        draw_txt("КАРТА", ox + (card_w - 34.0 * s) * 0.5, flag_y + flag_h * 0.68, 9.6 * s, LIGHTGRAY, font);
        draw_txt("Другие стр.", ox + 6.0 * s, top_y + card_h - 5.5 * s, 9.6 * s, LIGHTGRAY, font);
        draw_rectangle_lines(ox, top_y, card_w, card_h, 1.2 * s, Color::from_rgba(128, 122, 102, 230));
        if tap
            .map(|p| p.x >= ox && p.x <= ox + card_w && p.y >= top_y && p.y <= top_y + card_h)
            .unwrap_or(false)
        {
            close_to_map = true;
        }

        // Средняя полоса: флаги остальных держав
        let strip_y = top_y + card_h + 6.0 * s;
        let strip_h = 30.0 * s;
        draw_rectangle(wx + pad, strip_y, win_w - pad * 2.0, strip_h, Color::from_rgba(13, 16, 20, 242));
        draw_rectangle_lines(wx + pad, strip_y, win_w - pad * 2.0, strip_h, 1.0 * s, Color::from_rgba(84, 78, 62, 220));

        let minors: Vec<usize> = (0..self.sim.countries.len())
            .filter(|cid| !MAJORS.contains(cid))
            .collect();
        let arrow_w = 22.0 * s;
        let avail_w = (win_w - pad * 2.0 - arrow_w * 2.0 - 12.0 * s).max(40.0 * s);
        let mf_w = 38.0 * s;
        let mf_gap = 4.0 * s;
        let visible_minors = ((avail_w + mf_gap) / (mf_w + mf_gap)).floor().max(1.0) as usize;
        let max_scroll = minors.len().saturating_sub(visible_minors);
        if new_scroll > max_scroll {
            new_scroll = max_scroll;
        }

        if ui_button(wx + pad + 2.0 * s, strip_y + 3.0 * s, arrow_w, strip_h - 6.0 * s, "<", false, s, tap, font) {
            new_scroll = new_scroll.saturating_sub(4);
        }
        if ui_button(
            wx + win_w - pad - arrow_w - 2.0 * s,
            strip_y + 3.0 * s,
            arrow_w,
            strip_h - 6.0 * s,
            ">",
            false,
            s,
            tap,
            font,
        ) {
            new_scroll = (new_scroll + 4).min(max_scroll);
        }

        let mf_start_x = wx + pad + arrow_w + 6.0 * s;
        let mf_h = strip_h - 8.0 * s;
        for (i, &cid) in minors.iter().skip(new_scroll).take(visible_minors).enumerate() {
            let fx = mf_start_x + i as f32 * (mf_w + mf_gap);
            let fy = strip_y + 4.0 * s;
            let c_col = self.sim.countries[cid].color;
            let c_tag = self.sim.countries[cid].tag;
            let is_sel = self.player == cid;
            draw_country_flag_box(fx, fy, mf_w, mf_h, c_col, c_tag, is_sel, s, font);
            if tap
                .map(|p| p.x >= fx && p.x <= fx + mf_w && p.y >= fy && p.y <= fy + mf_h)
                .unwrap_or(false)
            {
                picked_country = Some(cid);
            }
        }

        // Нижний блок (3 колонки как в HoI4)
        let bot_y = strip_y + strip_h + 7.0 * s;
        let bot_h = (wy + win_h - bot_y - pad).max(110.0 * s);
        let col_gap = 7.0 * s;
        let col_w = (win_w - pad * 2.0 - col_gap * 2.0) / 3.0;

        let sel_id = picked_country
            .unwrap_or(self.player)
            .min(self.sim.countries.len().saturating_sub(1));
        let (c_tag, c_name, c_col, c_mp) = {
            let c = &self.sim.countries[sel_id];
            (c.tag, c.name, c.color, c.manpower)
        };
        let (leader_name, ideology, spirit_title) = country_leader_info(c_tag, c_name);
        let brief_hist = country_brief_history(c_tag, c_name);
        let (civ_f, mil_f) = self.sim.country_factories(sel_id);
        let docks_f = self.sim.country_dockyards(sel_id);
        let prov_cnt = self.sim.country_prov_count(sel_id);
        let div_cnt = self.sim.divisions.iter().filter(|d| d.owner == sel_id).count();
        let ship_cnt: u32 = self
            .sim
            .fleets
            .iter()
            .filter(|f| f.owner == sel_id)
            .map(|f| f.total_ships())
            .sum();
        let al_name = if let Some(ov) = self.sim.countries[sel_id].overlord {
            format!("{} ({})", self.sim.countries[ov].tag, self.sim.countries[sel_id].autonomy.label())
        } else {
            self.sim
                .country_alliance(sel_id)
                .map(|ia| self.sim.alliances[ia].name.clone())
                .unwrap_or_else(|| "Нейтралитет".to_string())
        };

        let parchment_bg = Color::from_rgba(198, 182, 146, 248);
        let parchment_hdr = Color::from_rgba(174, 154, 114, 250);
        let parchment_border = Color::from_rgba(104, 86, 54, 245);
        let ink = Color::from_rgba(28, 22, 16, 255);
        let ink_muted = Color::from_rgba(68, 54, 38, 255);

        // Колонка 1: Информация (пергамент + портрет лидера)
        let c1_x = wx + pad;
        draw_rectangle(c1_x, bot_y, col_w, bot_h, parchment_bg);
        draw_rectangle(c1_x, bot_y, col_w, 20.0 * s, parchment_hdr);
        draw_rectangle_lines(c1_x, bot_y, col_w, bot_h, 1.5 * s, parchment_border);
        draw_txt("ИНФОРМАЦИЯ", c1_x + 8.0 * s, bot_y + 14.5 * s, 11.2 * s, ink, font);

        let mini_pw = (col_w * 0.30).clamp(50.0 * s, 72.0 * s);
        let mini_ph = (mini_pw * 1.18).min(bot_h - 32.0 * s);
        draw_leader_portrait(&mut self.portraits, c1_x + col_w - mini_pw - 6.0 * s, bot_y + 25.0 * s, mini_pw, mini_ph, c_col, c_tag);

        let tx1 = c1_x + 7.0 * s;
        let mut ty1 = bot_y + 36.0 * s;
        let step1 = 16.5 * s;
        draw_txt("Правитель:", tx1, ty1, 9.6 * s, ink_muted, font);
        ty1 += 12.0 * s;
        draw_txt(&short_name(leader_name, 19), tx1, ty1, 11.0 * s, ink, font);
        ty1 += step1;
        draw_txt("Гос. строй:", tx1, ty1, 9.6 * s, ink_muted, font);
        ty1 += 12.0 * s;
        draw_txt(&short_name(ideology, 19), tx1, ty1, 10.6 * s, ink, font);
        ty1 += step1;
        draw_txt(if self.sim.countries[sel_id].overlord.is_some() { "Сюзерен:" } else { "Альянс:" }, tx1, ty1, 9.6 * s, ink_muted, font);
        ty1 += 12.0 * s;
        draw_txt(&short_name(&al_name, 19), tx1, ty1, 10.6 * s, ink, font);
        ty1 += step1 + 2.0 * s;
        if ty1 + 28.0 * s <= bot_y + bot_h {
            draw_line(tx1, ty1 - 10.0 * s, c1_x + col_w - 7.0 * s, ty1 - 10.0 * s, 1.0 * s, parchment_border);
            draw_txt(
                &format!("Рег: {} | Фаб: {}/{}/{}", prov_cnt, civ_f, mil_f, docks_f),
                tx1,
                ty1 + 3.0 * s,
                10.2 * s,
                ink,
                font,
            );
            draw_txt(
                &format!("Див: {} | Флот: {} | Люд: {}", div_cnt, ship_cnt, format_manpower_hoi4(c_mp)),
                tx1,
                ty1 + 18.5 * s,
                10.2 * s,
                ink,
                font,
            );
        }

        // Колонка 2: Название державы, нац. дух и кнопки старта
        let c2_x = c1_x + col_w + col_gap;
        draw_rectangle(c2_x, bot_y, col_w, bot_h, Color::from_rgba(24, 28, 34, 248));
        draw_rectangle(c2_x, bot_y, col_w, 24.0 * s, Color::from_rgba(38, 34, 26, 250));
        draw_rectangle_lines(c2_x, bot_y, col_w, bot_h, 1.5 * s, Color::from_rgba(148, 124, 70, 235));

        let title_c = short_name(c_name, 22);
        let tc_sz = 12.0 * s;
        let tc_w = title_c.chars().count() as f32 * tc_sz * 0.50;
        draw_txt(&title_c, c2_x + ((col_w - tc_w) * 0.5).max(6.0 * s), bot_y + 16.5 * s, tc_sz, GOLD, font);

        let med_y = bot_y + 52.0 * s;
        let med_r = 16.5 * s;
        let centers = [
            (c2_x + col_w * 0.22, Color::from_rgba(196, 152, 62, 255), 0u8),
            (c2_x + col_w * 0.50, Color::from_rgba(88, 176, 104, 255), 1u8),
            (c2_x + col_w * 0.78, Color::from_rgba(72, 168, 224, 255), 2u8),
        ];
        for (mx, mcol, kind) in centers {
            draw_circle(mx, med_y, med_r, Color::from_rgba(16, 20, 26, 255));
            draw_circle_lines(mx, med_y, med_r, 2.0 * s, mcol);
            match kind {
                0 => draw_topbar_icon(0, mx, med_y, 17.0 * s),
                1 => draw_bat_icon(BattalionKind::Infantry, mx, med_y, 18.0 * s),
                _ => draw_topbar_icon(5, mx, med_y, 17.0 * s),
            }
        }

        let sp_y = bot_y + 78.0 * s;
        draw_rectangle(c2_x + 8.0 * s, sp_y, col_w - 16.0 * s, 36.0 * s, Color::from_rgba(18, 22, 28, 235));
        draw_rectangle_lines(c2_x + 8.0 * s, sp_y, col_w - 16.0 * s, 36.0 * s, 1.0 * s, Color::from_rgba(116, 102, 68, 220));
        draw_txt("НАЦИОНАЛЬНЫЙ ДУХ:", c2_x + 14.0 * s, sp_y + 13.0 * s, 9.4 * s, LIGHTGRAY, font);
        draw_txt(&format!("«{}»", short_name(spirit_title, 22)), c2_x + 14.0 * s, sp_y + 28.5 * s, 11.2 * s, GOLD, font);

        let btn_h = 30.0 * s;
        let btn_y = bot_y + bot_h - btn_h - 8.0 * s;
        let b1_w = (col_w - 20.0 * s) * 0.40;
        let b2_w = (col_w - 20.0 * s) * 0.60;

        if ui_button(c2_x + 7.0 * s, btn_y, b1_w, btn_h, "НА КАРТЕ", false, s, tap, font) {
            close_to_map = true;
        }
        if ui_button(c2_x + 13.0 * s + b1_w, btn_y, b2_w, btn_h, "ВЫБРАТЬ СТРАНУ", true, s, tap, font) {
            start_game = true;
        }

        // Колонка 3: Историческая справка (пергамент)
        let c3_x = c2_x + col_w + col_gap;
        draw_rectangle(c3_x, bot_y, col_w, bot_h, parchment_bg);
        draw_rectangle(c3_x, bot_y, col_w, 20.0 * s, parchment_hdr);
        draw_rectangle_lines(c3_x, bot_y, col_w, bot_h, 1.5 * s, parchment_border);
        draw_txt("ИСТОРИЧЕСКАЯ СПРАВКА", c3_x + 8.0 * s, bot_y + 14.5 * s, 11.0 * s, ink, font);

        let max_chars = ((col_w - 16.0 * s) / (5.6 * s)).floor().clamp(22.0, 44.0) as usize;
        let max_lines = ((bot_h - 30.0 * s) / (14.5 * s)).floor().clamp(4.0, 10.0) as usize;
        let h_lines = wrap_short_lines(brief_hist, max_chars, max_lines);
        for (li, hl) in h_lines.iter().enumerate() {
            draw_txt(hl, c3_x + 8.0 * s, bot_y + 34.0 * s + li as f32 * 14.5 * s, 10.4 * s, ink, font);
        }

        // Применяем изменения состояния после завершения всех обращений к `font`
        self.minor_flag_scroll = new_scroll;
        if let Some(cid) = picked_country {
            self.player = cid;
            self.sim.player_id = cid;
            self.center_camera_on_country(cid);
        }
        if back_to_main {
            self.screen = AppScreen::MainMenu;
            self.country_select_modal = false;
            self.started = false;
            self.refresh_save_slots();
        } else if close_to_map {
            self.country_select_modal = false;
        } else if start_game {
            let target = self.player;
            self.screen = AppScreen::InGame;
            self.menu_modal = MenuModal::None;
            self.started = true;
            self.paused = true; // Время стоит на паузе при входе в игру!
            self.hour_accum = 0.0;
            self.country_select_modal = false;
            self.center_camera_on_country(target);
        }
    }

    fn draw_toast(&self) {
        let Some((ref msg, tl)) = self.toast else {
            return;
        };
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let alpha = (tl.min(0.6) / 0.6).clamp(0.0, 1.0);
        let a_bg = (232.0 * alpha) as u8;
        let a_fg = (255.0 * alpha) as u8;
        let fsz = 13.0 * s;
        let m = measure_text(msg, font, fsz.round().max(8.0) as u16, 1.0);
        let bw = (m.width + 28.0 * s).min(sw - 32.0 * s);
        let bh = 30.0 * s;
        let bx = (sw - bw) * 0.5;
        let by = if self.screen == AppScreen::MainMenu {
            sh - 46.0 * s
        } else {
            70.0 * s
        };
        draw_rectangle(bx, by, bw, bh, Color::from_rgba(16, 20, 16, a_bg));
        draw_rectangle_lines(bx, by, bw, bh, 1.4 * s, Color::from_rgba(196, 168, 92, a_fg));
        draw_txt_centered(msg, sw * 0.5, by + bh * 0.66, fsz, Color::from_rgba(248, 232, 180, a_fg), font);
    }

    fn draw_main_menu(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let tap = if self.menu_modal == MenuModal::None {
            self.tap_pos
        } else {
            None
        };

        // Тёплая сепийно-оливковая атмосфера поверх живой панорамы карты 1910
        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(38, 34, 22, 108));
        for i in 0..4 {
            let t = i as f32;
            let a = (58 - i * 13) as u8;
            let bh = (22.0 + t * 18.0) * s;
            let bw = (24.0 + t * 22.0) * s;
            draw_rectangle(0.0, 0.0, sw, bh, Color::from_rgba(8, 10, 8, a));
            draw_rectangle(0.0, sh - bh, sw, bh, Color::from_rgba(8, 10, 8, a));
            draw_rectangle(0.0, 0.0, bw, sh, Color::from_rgba(8, 10, 8, (a as f32 * 0.85) as u8));
            draw_rectangle(sw - bw, 0.0, bw, sh, Color::from_rgba(8, 10, 8, (a as f32 * 0.85) as u8));
        }

        draw_iron_front_logo(22.0 * s, 20.0 * s, s, font);
        draw_studio_shield(sw - 116.0 * s, 16.0 * s, s, font);

        let panel_w = (sw * 0.305).clamp(246.0 * s, 290.0 * s);
        let panel_h = (sh - 24.0 * s).min(368.0 * s);
        let px = (sw - panel_w) * 0.5;
        let py = (sh - panel_h) * 0.5 + 8.0 * s;
        draw_hoi4_frame(px, py, panel_w, panel_h, s);

        let has_save = self.save_slots.iter().any(|sl| sl.exists);
        let latest_slot = self
            .save_slots
            .iter()
            .filter(|sl| sl.exists)
            .max_by_key(|sl| (sl.saved_ts, sl.mtime_secs, sl.year, sl.month, sl.day, sl.hour))
            .map(|sl| sl.slot_id);

        let bx = px + 12.0 * s;
        let bw = panel_w - 24.0 * s;
        let bh = ((panel_h - 134.0 * s) / 7.0).clamp(26.0 * s, 34.0 * s);
        let gap = 4.0 * s;
        let mut by = py + 12.0 * s;

        let mut act: u8 = 0;
        if hoi4_menu_button(bx, by, bw, bh, "Продолжить", has_save, !has_save, s, tap, font) {
            act = 1;
        }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Одиночная игра", !has_save, false, s, tap, font) {
            act = 2;
        }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Загрузить игру", false, false, s, tap, font) {
            act = 3;
        }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Сетевая игра", false, false, s, tap, font) {
            act = 4;
        }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Настройки", false, false, s, tap, font) {
            act = 5;
        }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Авторы", false, false, s, tap, font) {
            act = 6;
        }
        by += bh + 20.0 * s;
        if hoi4_menu_button(bx, by, bw, bh, "Выход", false, false, s, tap, font) {
            act = 7;
        }

        let icon_y = by + bh + 24.0 * s;
        let icon_r = 14.5 * s;
        let icon_gap = 38.0 * s;
        let start_ix = px + panel_w * 0.5 - icon_gap * 1.5;
        for (i, mapped_act) in [3u8, 5u8, 6u8, 2u8].iter().enumerate() {
            if draw_hoi4_round_icon(start_ix + i as f32 * icon_gap, icon_y, icon_r, i as u8, s, tap) {
                act = *mapped_act;
            }
        }

        draw_txt_centered(
            "Iron Front v1.3.0 (1215)",
            px + panel_w * 0.5,
            py + panel_h - 11.0 * s,
            10.5 * s,
            Color::from_rgba(186, 184, 170, 225),
            font,
        );

        match act {
            1 => {
                if let Some(sid) = latest_slot {
                    self.load_from_slot(sid);
                } else {
                    self.show_toast("Сохранений пока нет");
                }
            }
            2 => {
                self.reset_new_game();
                self.screen = AppScreen::CountrySelect;
                self.country_select_modal = true;
                self.menu_modal = MenuModal::None;
                self.started = false;
            }
            3 => {
                self.refresh_save_slots();
                self.modal_return_to_pause = false;
                self.menu_modal = MenuModal::LoadSave { can_save: false };
            }
            4 => {
                self.show_toast("Сетевой режим появится в будущих обновлениях");
            }
            5 => {
                self.modal_return_to_pause = false;
                self.menu_modal = MenuModal::Settings;
            }
            6 => {
                self.modal_return_to_pause = false;
                self.menu_modal = MenuModal::Credits;
            }
            7 => {
                let _ = save_settings(&self.settings);
                std::process::exit(0);
            }
            _ => {}
        }
    }

    fn draw_credits_modal(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let tap = self.tap_pos;

        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(6, 8, 6, 188));
        let ww = (sw - 36.0 * s).min(600.0 * s);
        let wh = (sh - 28.0 * s).min(388.0 * s);
        let wx = (sw - ww) * 0.5;
        let wy = (sh - wh) * 0.5;
        draw_hoi4_frame(wx, wy, ww, wh, s);

        draw_rectangle(wx + 4.0 * s, wy + 4.0 * s, ww - 8.0 * s, 28.0 * s, Color::from_rgba(28, 34, 26, 248));
        draw_line(wx + 4.0 * s, wy + 32.0 * s, wx + ww - 4.0 * s, wy + 32.0 * s, 1.3 * s, Color::from_rgba(168, 138, 72, 235));
        draw_txt_centered("АВТОРЫ И РАЗРАБОТЧИКИ", wx + ww * 0.5, wy + 23.0 * s, 14.5 * s, GOLD, font);

        let entries: [(&str, &str, Color); 6] = [
            (
                "Владислав Долгов",
                "Автор идеи, геймдизайнер и человек, который просит «ещё больше провинций».",
                Color::from_rgba(224, 178, 72, 255),
            ),
            (
                "Gemini",
                "Главный архитектор кода, карт, границ и ночных сборок APK.",
                Color::from_rgba(92, 178, 246, 255),
            ),
            (
                "Гидроген",
                "Отдел водородного ускорения и оптимизаций.",
                Color::from_rgba(116, 224, 232, 255),
            ),
            (
                "Гелиум",
                "Отвечает за то, чтобы FPS держался на лету и не падал на землю.",
                Color::from_rgba(162, 228, 128, 255),
            ),
            (
                "Неон",
                "Неоновая подсветка, интерфейсы и стиль кнопок.",
                Color::from_rgba(232, 128, 242, 255),
            ),
            (
                "Клод Сонет 5.5 («Сонет»)",
                "Лирический аудитор багов и поэт borrow checker.",
                Color::from_rgba(238, 146, 98, 255),
            ),
        ];

        let mut cy = wy + 40.0 * s;
        let row_h = ((wh - 108.0 * s) / 6.0).clamp(36.0 * s, 46.0 * s);
        for (name, role, col) in &entries {
            draw_rectangle(wx + 14.0 * s, cy, ww - 28.0 * s, row_h - 4.0 * s, Color::from_rgba(24, 30, 24, 238));
            draw_rectangle(wx + 14.0 * s, cy, 4.0 * s, row_h - 4.0 * s, *col);
            draw_rectangle_lines(wx + 14.0 * s, cy, ww - 28.0 * s, row_h - 4.0 * s, 1.0 * s, Color::from_rgba(78, 84, 70, 200));
            draw_txt(name, wx + 25.0 * s, cy + 15.0 * s, 12.6 * s, *col, font);
            let max_c = ((ww - 56.0 * s) / (5.8 * s)).floor().clamp(36.0, 92.0) as usize;
            let role_short = short_name(role, max_c);
            draw_txt(&role_short, wx + 25.0 * s, cy + 30.0 * s, 10.6 * s, Color::from_rgba(218, 216, 204, 240), font);
            cy += row_h;
        }

        draw_txt_centered(
            "Сделано для Android (Rust + macroquad). Отдельное спасибо GitHub Actions и терпению смартфона.",
            wx + ww * 0.5,
            wy + wh - 46.0 * s,
            10.0 * s,
            Color::from_rgba(176, 174, 158, 230),
            font,
        );

        let close = hoi4_menu_button(
            wx + ww * 0.5 - 78.0 * s,
            wy + wh - 36.0 * s,
            156.0 * s,
            26.0 * s,
            "ЗАКРЫТЬ",
            false,
            false,
            s,
            tap,
            font,
        );
        if close {
            self.close_modal_back();
        }
    }

    fn draw_settings_modal(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let tap = self.tap_pos;

        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(6, 8, 6, 188));
        let ww = (sw - 40.0 * s).min(520.0 * s);
        let wh = (sh - 32.0 * s).min(308.0 * s);
        let wx = (sw - ww) * 0.5;
        let wy = (sh - wh) * 0.5;
        draw_hoi4_frame(wx, wy, ww, wh, s);

        draw_rectangle(wx + 4.0 * s, wy + 4.0 * s, ww - 8.0 * s, 28.0 * s, Color::from_rgba(28, 34, 26, 248));
        draw_line(wx + 4.0 * s, wy + 32.0 * s, wx + ww - 4.0 * s, wy + 32.0 * s, 1.3 * s, Color::from_rgba(168, 138, 72, 235));
        draw_txt_centered("НАСТРОЙКИ", wx + ww * 0.5, wy + 23.0 * s, 14.5 * s, GOLD, font);

        let mut new_autosave: Option<u8> = None;
        let mut toggle_dn = false;
        let mut toggle_eco = false;

        let r1_y = wy + 48.0 * s;
        draw_txt("Автосохранение:", wx + 18.0 * s, r1_y + 18.0 * s, 12.6 * s, WHITE, font);
        let opts: [(u8, &str); 4] = [
            (0, "Выкл"),
            (1, "Месяц"),
            (2, "3 мес."),
            (3, "Год"),
        ];
        let bw = ((ww - 36.0 * s) - 18.0 * s) / 4.0;
        for (i, (mode, lbl)) in opts.iter().enumerate() {
            let bx = wx + 18.0 * s + i as f32 * (bw + 6.0 * s);
            if hoi4_menu_button(
                bx,
                r1_y + 28.0 * s,
                bw,
                28.0 * s,
                lbl,
                self.settings.autosave_mode == *mode,
                false,
                s,
                tap,
                font,
            ) {
                new_autosave = Some(*mode);
            }
        }

        let r2_y = r1_y + 72.0 * s;
        draw_txt("Цикл дня и ночи на карте:", wx + 18.0 * s, r2_y + 19.0 * s, 12.6 * s, WHITE, font);
        if hoi4_menu_button(
            wx + ww - 134.0 * s,
            r2_y,
            116.0 * s,
            28.0 * s,
            if self.settings.daynight_enabled { "ВКЛ" } else { "ВЫКЛ" },
            self.settings.daynight_enabled,
            false,
            s,
            tap,
            font,
        ) {
            toggle_dn = true;
        }

        let r3_y = r2_y + 42.0 * s;
        draw_txt("Экономный режим FPS (батарея):", wx + 18.0 * s, r3_y + 19.0 * s, 12.6 * s, WHITE, font);
        if hoi4_menu_button(
            wx + ww - 134.0 * s,
            r3_y,
            116.0 * s,
            28.0 * s,
            if self.settings.eco_fps { "ВКЛ" } else { "ВЫКЛ" },
            self.settings.eco_fps,
            false,
            s,
            tap,
            font,
        ) {
            toggle_eco = true;
        }

        let dir_hint = format!("Папка: {}", short_name(&self.save_dir_label, 52));
        draw_txt(
            &dir_hint,
            wx + 18.0 * s,
            wy + wh - 48.0 * s,
            10.2 * s,
            Color::from_rgba(168, 170, 158, 220),
            font,
        );

        let close = hoi4_menu_button(
            wx + ww * 0.5 - 78.0 * s,
            wy + wh - 36.0 * s,
            156.0 * s,
            26.0 * s,
            "НАЗАД",
            false,
            false,
            s,
            tap,
            font,
        );

        let mut changed = false;
        if let Some(m) = new_autosave {
            self.settings.autosave_mode = m;
            changed = true;
        }
        if toggle_dn {
            self.settings.daynight_enabled = !self.settings.daynight_enabled;
            changed = true;
        }
        if toggle_eco {
            self.settings.eco_fps = !self.settings.eco_fps;
            changed = true;
        }
        if changed {
            if let Err(e) = save_settings(&self.settings) {
                self.show_toast(format!("Настройки (в памяти): {e}"));
            } else {
                self.show_toast(format!("Сохранено (автосохр.: {})", self.settings.autosave_label()));
            }
        }
        if close {
            self.close_modal_back();
        }
    }

    fn draw_load_save_modal(&mut self, can_save: bool) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let tap = self.tap_pos;

        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(6, 8, 6, 188));
        let ww = (sw - 28.0 * s).min(640.0 * s);
        let wh = (sh - 24.0 * s).min(386.0 * s);
        let wx = (sw - ww) * 0.5;
        let wy = (sh - wh) * 0.5;
        draw_hoi4_frame(wx, wy, ww, wh, s);

        draw_rectangle(wx + 4.0 * s, wy + 4.0 * s, ww - 8.0 * s, 28.0 * s, Color::from_rgba(28, 34, 26, 248));
        draw_line(wx + 4.0 * s, wy + 32.0 * s, wx + ww - 4.0 * s, wy + 32.0 * s, 1.3 * s, Color::from_rgba(168, 138, 72, 235));
        let title = if can_save { "СОХРАНЕНИЕ И ЗАГРУЗКА" } else { "ЗАГРУЗИТЬ ИГРУ" };
        draw_txt_centered(title, wx + ww * 0.5, wy + 23.0 * s, 14.5 * s, GOLD, font);

        let mut do_load: Option<&'static str> = None;
        let mut do_save: Option<&'static str> = None;
        let mut do_del: Option<&'static str> = None;

        let card_h = ((wh - 102.0 * s) / 4.0).clamp(52.0 * s, 68.0 * s);
        let mut cy = wy + 40.0 * s;

        for info in &self.save_slots {
            draw_rectangle(wx + 12.0 * s, cy, ww - 24.0 * s, card_h - 6.0 * s, Color::from_rgba(24, 30, 24, 240));
            draw_rectangle_lines(
                wx + 12.0 * s,
                cy,
                ww - 24.0 * s,
                card_h - 6.0 * s,
                1.2 * s,
                if info.exists {
                    Color::from_rgba(156, 136, 82, 235)
                } else {
                    Color::from_rgba(74, 80, 68, 200)
                },
            );

            let fx = wx + 20.0 * s;
            let fy = cy + 9.0 * s;
            let fw = 52.0 * s;
            let fh = card_h - 24.0 * s;
            if info.exists && info.player_id < self.sim.countries.len() {
                let col = self.sim.countries[info.player_id].color;
                draw_country_flag_box(fx, fy, fw, fh, col, &info.tag, false, s, font);
            } else {
                draw_rectangle(fx, fy, fw, fh, Color::from_rgba(32, 36, 32, 220));
                draw_rectangle_lines(fx, fy, fw, fh, 1.0 * s, Color::from_rgba(88, 92, 82, 180));
                draw_txt_centered("—", fx + fw * 0.5, fy + fh * 0.65, 13.0 * s, GRAY, font);
            }

            let tx = fx + fw + 10.0 * s;
            draw_txt(info.label, tx, cy + 18.0 * s, 12.2 * s, GOLD, font);
            if info.exists {
                let line1 = format!(
                    "{}  •  {:04}-{:02}-{:02} {:02}:00",
                    short_name(&info.country_name, 20),
                    info.year,
                    info.month,
                    info.day,
                    info.hour
                );
                let line2 = format!("Рег.: {}   Див.: {}", info.owner_provs, info.owner_divs);
                draw_txt(&line1, tx, cy + 34.0 * s, 10.8 * s, WHITE, font);
                draw_txt(&line2, tx, cy + 48.0 * s, 10.2 * s, Color::from_rgba(182, 184, 170, 235), font);
            } else {
                draw_txt("Пустой слот", tx, cy + 36.0 * s, 11.2 * s, Color::from_rgba(138, 142, 132, 215), font);
            }

            let btn_h = 26.0 * s;
            let btn_y = cy + (card_h - 6.0 * s - btn_h) * 0.5;
            let mut rx = wx + ww - 20.0 * s;

            if info.exists {
                rx -= 28.0 * s;
                if hoi4_menu_button(rx, btn_y, 28.0 * s, btn_h, "✕", false, false, s, tap, font) {
                    do_del = Some(info.slot_id);
                }
                rx -= 6.0 * s;
                rx -= 88.0 * s;
                if hoi4_menu_button(rx, btn_y, 88.0 * s, btn_h, "ЗАГРУЗ.", true, false, s, tap, font) {
                    do_load = Some(info.slot_id);
                }
                rx -= 6.0 * s;
            }
            if can_save && info.slot_id != "autosave" {
                rx -= 88.0 * s;
                if hoi4_menu_button(rx, btn_y, 88.0 * s, btn_h, "СОХР.", false, false, s, tap, font) {
                    do_save = Some(info.slot_id);
                }
            }

            cy += card_h;
        }

        draw_txt_centered(
            "Автосохранение срабатывает 1-го числа месяца (настраивается в «Настройках»).",
            wx + ww * 0.5,
            wy + wh - 46.0 * s,
            10.0 * s,
            Color::from_rgba(176, 174, 158, 225),
            font,
        );

        let close = hoi4_menu_button(
            wx + ww * 0.5 - 78.0 * s,
            wy + wh - 36.0 * s,
            156.0 * s,
            26.0 * s,
            "НАЗАД",
            false,
            false,
            s,
            tap,
            font,
        );

        if let Some(sid) = do_save {
            self.save_to_slot(sid, false);
        } else if let Some(sid) = do_load {
            self.load_from_slot(sid);
        } else if let Some(sid) = do_del {
            match delete_save_slot(sid) {
                Ok(_) => {
                    self.refresh_save_slots();
                    self.show_toast("Сохранение удалено");
                }
                Err(e) => self.show_toast(format!("Не удалось удалить: {e}")),
            }
        } else if close {
            self.close_modal_back();
        }
    }

    fn draw_pause_menu(&mut self) {
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let font = self.font.as_ref();
        let tap = self.tap_pos;

        draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(6, 8, 6, 168));
        let pw = (sw * 0.30).clamp(242.0 * s, 282.0 * s);
        let ph = (sh - 28.0 * s).min(352.0 * s);
        let px = (sw - pw) * 0.5;
        let py = (sh - ph) * 0.5;
        draw_hoi4_frame(px, py, pw, ph, s);

        draw_txt_centered("ПАУЗА", px + pw * 0.5, py + 24.0 * s, 15.0 * s, GOLD, font);

        let bx = px + 14.0 * s;
        let bw = pw - 28.0 * s;
        let bh = ((ph - 98.0 * s) / 7.0).clamp(26.0 * s, 32.0 * s);
        let gap = 4.0 * s;
        let mut by = py + 34.0 * s;

        let mut act: u8 = 0;
        if hoi4_menu_button(bx, by, bw, bh, "Продолжить", true, false, s, tap, font) { act = 1; }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Сохранить игру", false, false, s, tap, font) { act = 2; }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Загрузить игру", false, false, s, tap, font) { act = 3; }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Настройки", false, false, s, tap, font) { act = 4; }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "Авторы", false, false, s, tap, font) { act = 5; }
        by += bh + gap;
        if hoi4_menu_button(bx, by, bw, bh, "В главное меню", false, false, s, tap, font) { act = 6; }
        by += bh + 12.0 * s;
        if hoi4_menu_button(bx, by, bw, bh, "Выход", false, false, s, tap, font) { act = 7; }

        match act {
            1 => {
                self.menu_modal = MenuModal::None;
                self.modal_return_to_pause = false;
            }
            2 => {
                self.refresh_save_slots();
                self.modal_return_to_pause = true;
                self.menu_modal = MenuModal::LoadSave { can_save: true };
            }
            3 => {
                self.refresh_save_slots();
                self.modal_return_to_pause = true;
                self.menu_modal = MenuModal::LoadSave { can_save: false };
            }
            4 => {
                self.modal_return_to_pause = true;
                self.menu_modal = MenuModal::Settings;
            }
            5 => {
                self.modal_return_to_pause = true;
                self.menu_modal = MenuModal::Credits;
            }
            6 => {
                self.screen = AppScreen::MainMenu;
                self.menu_modal = MenuModal::None;
                self.modal_return_to_pause = false;
                self.started = false;
                self.country_select_modal = false;
                self.paused = true;
                self.active_tab = 0;
                self.selected_prov = None;
                self.build_brush = None;
                self.order_mode = false;
                self.frontline_mode = false;
                self.editing_tpl = false;
                self.rebase_wing_idx = None;
                self.rebase_fleet_idx = None;
                self.selected_fleet_idx = 0;
                self.diplomacy_target = None;
                self.refresh_save_slots();
            }
            7 => {
                let _ = save_settings(&self.settings);
                std::process::exit(0);
            }
            _ => {}
        }
    }

    fn draw_hud_and_actions(&mut self) {
        if self.screen == AppScreen::MainMenu {
            self.draw_main_menu();
            match self.menu_modal {
                MenuModal::Credits => self.draw_credits_modal(),
                MenuModal::Settings => self.draw_settings_modal(),
                MenuModal::LoadSave { can_save } => self.draw_load_save_modal(can_save),
                _ => {}
            }
            self.draw_toast();
            return;
        }
        if !self.started && self.country_select_modal {
            self.draw_country_select_modal();
            self.draw_toast();
            return;
        }
        let sw = screen_width();
        let sh = screen_height();
        let s = ui_scale();
        let tap = if self.menu_modal == MenuModal::None { self.tap_pos } else { None };
        let font = self.font.as_ref();
        let mut ui_hit = false;

        if self.started && self.menu_modal == MenuModal::None {
            if is_key_pressed(KeyCode::Space) { self.paused = !self.paused; }
            if is_key_pressed(KeyCode::Key1) { self.speed = 1; }
            if is_key_pressed(KeyCode::Key2) { self.speed = 2; }
            if is_key_pressed(KeyCode::Key3) { self.speed = 3; }
            if is_key_pressed(KeyCode::Key4) { self.speed = 4; }
            if is_key_pressed(KeyCode::Key5) { self.speed = 5; }
        }

        // ===== ВЕРХНЯЯ ПАНЕЛЬ В СТИЛЕ HEARTS OF IRON IV =====
        let top_h = 62.0 * s;
        draw_rectangle(0.0, 0.0, sw, top_h, Color::from_rgba(22, 26, 32, 246));
        draw_rectangle(0.0, 0.0, sw, 29.0 * s, Color::from_rgba(16, 19, 24, 248));
        draw_line(0.0, 29.0 * s, sw, 29.0 * s, 1.0 * s, Color::from_rgba(62, 68, 78, 220));
        draw_line(0.0, top_h, sw, top_h, 2.0 * s, Color::from_rgba(168, 138, 72, 235));

        let (civ_f, mil_f) = self.sim.country_factories(self.player);
        let docks_f = self.sim.country_dockyards(self.player);
        let free_mil_top = self.sim.free_mil(self.player);
        let free_res_top = self.sim.countries[self.player].research.free_slots();
        let total_div = self.sim.divisions.iter().filter(|d| d.owner == self.player).count();
        let total_ships: u32 = self
            .sim
            .fleets
            .iter()
            .filter(|f| f.owner == self.player)
            .map(|f| f.total_ships())
            .sum();
        let pc = &self.sim.countries[self.player];

        // Флаг державы слева в бронзовой рамке HoI4 (на оба ряда)
        let fx = 5.0 * s;
        let fy = 4.0 * s;
        let fw = 64.0 * s;
        let fh = 53.0 * s;
        let c_main = Color::from_rgba(pc.color[0], pc.color[1], pc.color[2], 255);
        let c_dark = Color::from_rgba(
            (pc.color[0] as f32 * 0.55) as u8,
            (pc.color[1] as f32 * 0.55) as u8,
            (pc.color[2] as f32 * 0.55) as u8,
            255,
        );
        let c_light = Color::from_rgba(
            (pc.color[0] as u16 + 50).min(255) as u8,
            (pc.color[1] as u16 + 50).min(255) as u8,
            (pc.color[2] as u16 + 50).min(255) as u8,
            255,
        );
        draw_rectangle(fx, fy, fw, fh, c_main);
        draw_rectangle(fx, fy, fw, fh * 0.30, c_light);
        draw_rectangle(fx, fy + fh * 0.70, fw, fh * 0.30, c_dark);
        draw_rectangle(fx, fy + fh * 0.33, fw, fh * 0.34, Color::from_rgba(14, 17, 22, 165));
        draw_txt(pc.tag, fx + 15.0 * s, fy + fh * 0.57, 15.5 * s, WHITE, font);
        let flag_border = if self.active_tab == 5 { WHITE } else { Color::from_rgba(176, 144, 78, 255) };
        draw_rectangle_lines(fx, fy, fw, fh, if self.active_tab == 5 { 2.4 * s } else { 2.0 * s }, flag_border);
        if self.started {
            let flag_hit = tap
                .map(|p| p.x >= fx && p.x <= fx + fw && p.y >= fy && p.y <= fy + fh)
                .unwrap_or(false);
            if flag_hit {
                self.active_tab = if self.active_tab == 5 { 0 } else { 5 };
                self.build_brush = None;
                self.rebase_wing_idx = None;
                self.editing_tpl = false;
                ui_hit = true;
            }
        }

        // 1-й ряд HoI4: капсулы ПВ | Стабильность | Подд. войны | Люди | Фабрики | Флот | Опыт
        let mut px_cur = 74.0 * s;
        let py_top = 3.5 * s;
        let ph_top = 22.5 * s;
        let right_guard = sw - 332.0 * s;

        let pills: [(u8, f32, String, Color); 7] = [
            (0, 62.0, format!("{:.0}", pc.pp), WHITE),
            (1, 58.0, format!("{:.0}%", pc.stability), Color::from_rgba(165, 220, 255, 255)),
            (2, 58.0, format!("{:.0}%", pc.war_support), Color::from_rgba(248, 200, 112, 255)),
            (3, 72.0, format_manpower_hoi4(pc.manpower), Color::from_rgba(232, 232, 220, 255)),
            (4, 86.0, format!("{}/{}/{}", civ_f, mil_f, docks_f), Color::from_rgba(250, 198, 92, 255)),
            (5, 56.0, format!("{}", total_ships), Color::from_rgba(115, 232, 236, 255)),
            (6, 56.0, format!("{:.0}", pc.army_xp), Color::from_rgba(138, 238, 148, 255)),
        ];
        for (ik, pw_base, val_s, vcol) in &pills {
            let pw = *pw_base * s;
            if px_cur + pw <= right_guard {
                draw_hoi4_pill(px_cur, py_top, pw, ph_top, *ik, val_s, *vcol, s, font);
                px_cur += pw + 4.0 * s;
            }
        }
        // Компактный счётчик дивизий и складов, если хватает ширины экрана
        if px_cur + 115.0 * s <= right_guard {
            draw_txt(
                &format!("ДИВ:{}  ВИНТ:{:.0}", total_div, pc.rifles),
                px_cur + 4.0 * s,
                py_top + 15.5 * s,
                11.0 * s,
                LIGHTGRAY,
                font,
            );
        }

        // Правый блок HoI4: Мировая напряжённость + Дата + Пауза/Пуск + МЕНЮ + 5 полосок скорости
        let wt = self.sim.world_tension.clamp(0.0, 100.0);
        let wt_x = sw - 328.0 * s;
        let wt_w = 60.0 * s;
        let wt_col = if wt >= 75.0 {
            Color::from_rgba(232, 72, 62, 255)
        } else if wt >= 40.0 {
            Color::from_rgba(242, 168, 56, 255)
        } else if wt >= 15.0 {
            Color::from_rgba(222, 206, 86, 255)
        } else {
            Color::from_rgba(116, 198, 128, 255)
        };
        draw_rectangle(wt_x, 3.0 * s, wt_w, 55.0 * s, Color::from_rgba(14, 17, 22, 245));
        draw_rectangle_lines(wt_x, 3.0 * s, wt_w, 55.0 * s, 1.2 * s, wt_col);
        let gcx = wt_x + wt_w * 0.5;
        let gcy = 21.0 * s;
        let gr = 11.2 * s;
        // Пламя мировой напряжённости (как в HoI4!) — усиливается с ростом wt
        if wt >= 10.0 {
            let f_a = ((wt / 100.0).clamp(0.15, 1.0) * 230.0) as u8;
            let f_col = if wt >= 70.0 { Color::from_rgba(248, 86, 42, f_a) } else { Color::from_rgba(246, 174, 48, f_a) };
            draw_circle(gcx, gcy + 1.5 * s, gr + 2.6 * s, Color::from_rgba(f_col.r as u8, f_col.g as u8, f_col.b as u8, f_a / 3));
            draw_triangle(vec2(gcx - gr * 0.72, gcy + gr * 0.5), vec2(gcx - gr * 0.92, gcy - gr * 0.35), vec2(gcx - gr * 0.25, gcy + gr * 0.05), f_col);
            draw_triangle(vec2(gcx + gr * 0.72, gcy + gr * 0.5), vec2(gcx + gr * 0.92, gcy - gr * 0.35), vec2(gcx + gr * 0.25, gcy + gr * 0.05), f_col);
        }
        // Глобус: океан + континенты (без прицела!)
        draw_circle(gcx, gcy, gr, Color::from_rgba(32, 74, 118, 250));
        // Континенты
        draw_circle(gcx - 3.6 * s, gcy - 2.4 * s, 3.8 * s, Color::from_rgba(88, 152, 86, 240));
        draw_circle(gcx + 4.2 * s, gcy - 1.2 * s, 4.1 * s, Color::from_rgba(92, 158, 88, 240));
        draw_circle(gcx + 2.2 * s, gcy + 4.4 * s, 2.8 * s, Color::from_rgba(84, 146, 82, 235));
        draw_circle(gcx - 4.4 * s, gcy + 3.6 * s, 2.4 * s, Color::from_rgba(86, 148, 84, 235));
        // Лёгкий блик сверху слева и ободок
        draw_circle(gcx - 3.8 * s, gcy - 4.4 * s, 3.2 * s, Color::from_rgba(180, 224, 255, 65));
        draw_circle_lines(gcx, gcy, gr, 1.3 * s, wt_col);
        draw_txt_centered(&format!("{:.0}%", wt), gcx, 45.0 * s, 11.8 * s, wt_col, font);
        draw_txt_centered("НАПР.", gcx, 54.5 * s, 6.8 * s, LIGHTGRAY, font);

        let rx_top = sw - 262.0 * s;
        draw_rectangle(rx_top, 3.0 * s, 257.0 * s, 55.0 * s, Color::from_rgba(14, 17, 22, 245));
        draw_rectangle_lines(rx_top, 3.0 * s, 257.0 * s, 55.0 * s, 1.2 * s, Color::from_rgba(146, 122, 68, 235));
        let date_str = format!("{:04}-{:02}-{:02} {:02}:00", self.sim.year, self.sim.month, self.sim.day, self.sim.hour);
        draw_txt(&date_str, rx_top + 8.0 * s, 21.5 * s, 13.0 * s, GOLD, font);

        if self.started {
            if ui_button(
                rx_top + 136.0 * s,
                6.0 * s,
                66.0 * s,
                22.0 * s,
                if self.paused { "▶ ПУСК" } else { "❚❚ ПАУЗ" },
                !self.paused,
                s,
                tap,
                font,
            ) {
                self.paused = !self.paused;
                ui_hit = true;
            }
            // Кнопка МЕНЮ перенесена в правый верхний угол рядом с временем!
            let mx = rx_top + 206.0 * s;
            let mw = 46.0 * s;
            let m_clicked = tap
                .map(|p| p.x >= mx && p.x <= mx + mw && p.y >= 6.0 * s && p.y <= 28.0 * s)
                .unwrap_or(false);
            draw_rectangle(mx, 6.0 * s, mw, 22.0 * s, Color::from_rgba(40, 44, 38, 248));
            draw_rectangle_lines(mx, 6.0 * s, mw, 22.0 * s, 1.1 * s, Color::from_rgba(168, 138, 72, 235));
            draw_txt_centered("МЕНЮ", mx + mw * 0.5, 20.5 * s, 8.8 * s, GOLD, font);
            if m_clicked {
                self.menu_modal = MenuModal::PauseMenu;
                self.modal_return_to_pause = false;
                self.save_slots = list_save_slots();
                ui_hit = true;
            }
            for sp in 1..=5u8 {
                let bx = rx_top + 8.0 * s + (sp as f32 - 1.0) * 49.0 * s;
                let by = 33.0 * s;
                let bw = 45.0 * s;
                let bh = 20.0 * s;
                let active_bar = !self.paused && sp <= self.speed;
                let clicked = tap
                    .map(|p| p.x >= bx && p.x <= bx + bw && p.y >= by && p.y <= by + bh)
                    .unwrap_or(false);
                let bg = if active_bar {
                    Color::from_rgba(68, 176, 84, 245)
                } else if sp <= self.speed {
                    Color::from_rgba(162, 124, 46, 235)
                } else {
                    Color::from_rgba(32, 38, 46, 245)
                };
                draw_rectangle(bx, by, bw, bh, bg);
                draw_rectangle_lines(bx, by, bw, bh, 1.0 * s, if sp == self.speed { GOLD } else { GRAY });
                draw_txt(&format!("x{}", sp), bx + 14.0 * s, by + 14.5 * s, 11.2 * s, WHITE, font);
                if clicked {
                    self.speed = sp;
                    ui_hit = true;
                }
            }

            // 2-й ряд HoI4: металлические кнопки-вкладки с иконками (СТРОЙ | ЗАВОДЫ | АРМИЯ | ВМФ/ВВС | НАУКА | МЕНЮ)
            let tb_y = 32.0 * s;
            let tb_h = 26.0 * s;
            let draw_hoi4_tab = |x: f32, w: f32, label: &str, active: bool, icon_id: u8| -> bool {
                let clicked = tap
                    .map(|p| p.x >= x && p.x <= x + w && p.y >= tb_y && p.y <= tb_y + tb_h)
                    .unwrap_or(false);
                let bg = if active {
                    Color::from_rgba(132, 102, 42, 248)
                } else {
                    Color::from_rgba(34, 40, 50, 248)
                };
                draw_rectangle(x, tb_y, w, tb_h, bg);
                draw_rectangle(x, tb_y, w, 2.0 * s, if active { GOLD } else { Color::from_rgba(72, 80, 94, 255) });
                draw_rectangle_lines(x, tb_y, w, tb_h, 1.1 * s, if active { GOLD } else { Color::from_rgba(88, 96, 110, 240) });
                match icon_id {
                    1 => draw_build_icon(BuildKind::CivFactory, x + 12.0 * s, tb_y + tb_h * 0.5, 14.0 * s),
                    2 => draw_equip_icon(0, x + 12.0 * s, tb_y + tb_h * 0.5, 14.0 * s),
                    3 => draw_bat_icon(BattalionKind::Infantry, x + 12.0 * s, tb_y + tb_h * 0.5, 14.0 * s),
                    7 => draw_flask_icon(x + 12.0 * s, tb_y + tb_h * 0.5, 14.0 * s, Color::from_rgba(110, 238, 186, 255)),
                    _ => draw_topbar_icon(5, x + 12.0 * s, tb_y + tb_h * 0.5, 14.0 * s),
                }
                draw_txt(label, x + 22.0 * s, tb_y + 17.5 * s, 10.6 * s, WHITE, font);
                clicked
            };

            // Кнопка «РЕШЕНИЯ» прямо рядом с иконкой/флагом страны!
            {
                let d_x = 74.0 * s;
                let d_w = 72.0 * s;
                let d_act = self.active_tab == 8;
                draw_rectangle(d_x, tb_y, d_w, tb_h, if d_act { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(36, 40, 36, 248) });
                draw_rectangle(d_x, tb_y, d_w, 2.0 * s, if d_act { GOLD } else { Color::from_rgba(148, 128, 72, 225) });
                draw_rectangle_lines(d_x, tb_y, d_w, tb_h, if d_act { 1.4 * s } else { 1.0 * s }, if d_act { GOLD } else { Color::from_rgba(128, 118, 86, 240) });
                draw_txt_centered("РЕШЕНИЯ", d_x + d_w * 0.5, tb_y + 17.5 * s, 9.6 * s, if d_act { GOLD } else { WHITE }, font);
                if tap.map(|p| p.x >= d_x && p.x <= d_x + d_w && p.y >= tb_y && p.y <= tb_y + tb_h).unwrap_or(false) {
                    self.active_tab = if self.active_tab == 8 { 0 } else { 8 };
                    self.build_brush = None;
                    self.rebase_wing_idx = None;
                    self.editing_tpl = false;
                    ui_hit = true;
                }
            }

            if draw_hoi4_tab(150.0 * s, 72.0 * s, "СТРОЙ.", self.active_tab == 1, 1) {
                if self.active_tab == 1 && self.sim.peace_conf.is_none() {
                    self.active_tab = 0;
                    self.build_brush = None;
                } else {
                    self.active_tab = 1;
                    self.rebase_wing_idx = None;
                    if self.build_brush.is_none() {
                        self.build_brush = Some(BuildKind::CivFactory);
                    }
                }
                ui_hit = true;
            }
            let prod_lbl = if free_mil_top > 0 {
                format!("ЗАВ.+{}", free_mil_top)
            } else {
                "ЗАВОДЫ".to_string()
            };
            if draw_hoi4_tab(226.0 * s, 82.0 * s, &prod_lbl, self.active_tab == 2, 2) {
                self.active_tab = if self.active_tab == 2 { 0 } else { 2 };
                self.build_brush = None;
                self.rebase_wing_idx = None;
                ui_hit = true;
            }
            if draw_hoi4_tab(312.0 * s, 72.0 * s, "АРМИЯ", self.active_tab == 3, 3) {
                self.active_tab = if self.active_tab == 3 { 0 } else { 3 };
                self.build_brush = None;
                self.rebase_wing_idx = None;
                ui_hit = true;
            }
            if draw_hoi4_tab(388.0 * s, 84.0 * s, "ВМФ/ВВС", self.active_tab == 4, 4) {
                self.active_tab = if self.active_tab == 4 { 0 } else { 4 };
                self.build_brush = None;
                self.rebase_wing_idx = None;
                self.rebase_fleet_idx = None;
                ui_hit = true;
            }
            let res_lbl = if self.sim.tech_alert_count > 0 {
                format!("НАУКА !{}", self.sim.tech_alert_count)
            } else if free_res_top > 0 {
                format!("НАУКА {}", free_res_top)
            } else {
                "НАУКА".to_string()
            };
            if draw_hoi4_tab(476.0 * s, 88.0 * s, &res_lbl, self.active_tab == 7, 7) {
                self.active_tab = if self.active_tab == 7 { 0 } else { 7 };
                self.sim.tech_alert_count = 0;
                self.build_brush = None;
                self.rebase_wing_idx = None;
                self.editing_tpl = false;
                ui_hit = true;
            }
            // Отдельная вкладка «РЕСУРСЫ» (active_tab == 10)
            if 648.0 * s <= right_guard + 6.0 * s {
                let rx_tab = 568.0 * s;
                let rw_tab = 76.0 * s;
                let r_act = self.active_tab == 10;
                draw_rectangle(rx_tab, tb_y, rw_tab, tb_h, if r_act { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(32, 38, 42, 248) });
                draw_rectangle(rx_tab, tb_y, rw_tab, 2.0 * s, if r_act { GOLD } else { Color::from_rgba(112, 138, 120, 225) });
                draw_rectangle_lines(rx_tab, tb_y, rw_tab, tb_h, if r_act { 1.4 * s } else { 1.0 * s }, if r_act { GOLD } else { Color::from_rgba(92, 110, 102, 235) });
                draw_txt_centered("РЕСУРСЫ", rx_tab + rw_tab * 0.5, tb_y + 17.5 * s, 9.4 * s, if r_act { GOLD } else { Color::from_rgba(202, 232, 208, 255) }, font);
                if tap.map(|p| p.x >= rx_tab && p.x <= rx_tab + rw_tab && p.y >= tb_y && p.y <= tb_y + tb_h).unwrap_or(false) {
                    self.active_tab = if self.active_tab == 10 { 0 } else { 10 };
                    self.build_brush = None;
                    self.rebase_wing_idx = None;
                    self.editing_tpl = false;
                    ui_hit = true;
                }
            }
            if self.sim.tech_alert_count > 0 || free_res_top > 0 {
                let pulse_dot = 0.6 + 0.4 * (self.anim_time * 5.0).sin();
                let dot_col = if self.sim.tech_alert_count > 0 {
                    Color::from_rgba(255, 208, 72, (190.0 + 65.0 * pulse_dot) as u8)
                } else {
                    Color::from_rgba(92, 232, 132, 255)
                };
                draw_circle(557.0 * s, tb_y + 6.0 * s, 4.2 * s, dot_col);
            }
            // Всплывающее оповещение о завершении исследования (кликабельно!)
            if self.sim.tech_alert_count > 0 && self.active_tab != 7 && !self.sim.tech_alert_title.is_empty() {
                let ax = 74.0 * s;
                let ay = top_h + 6.0 * s;
                let aw = 264.0 * s;
                let ah = 24.0 * s;
                draw_rectangle(ax, ay, aw, ah, Color::from_rgba(22, 46, 34, 244));
                draw_rectangle_lines(ax, ay, aw, ah, 1.4 * s, GOLD);
                draw_txt(&format!("★ Изучено: {}", short_name(&self.sim.tech_alert_title, 26)), ax + 8.0 * s, ay + 16.0 * s, 9.6 * s, GOLD, font);
                if tap.map(|p| p.x >= ax && p.x <= ax + aw && p.y >= ay && p.y <= ay + ah).unwrap_or(false) {
                    self.active_tab = 7;
                    self.sim.tech_alert_count = 0;
                    ui_hit = true;
                }
            }

            // ===== КОМПАКТНАЯ НИЖНЯЯ ПАНЕЛЬ КОМАНДОВАНИЯ HoI4 (СВОРАЧИВАЕМЫЕ ФЕЛЬДМАРШАЛЫ) =====
            {
                let cmd_tap = if self.active_tab != 0 || self.sim.peace_conf.is_some() { None } else { tap };
                let (bar_x, bar_w) = self.commander_bar_rect(sw, s);
                let bar_r = bar_x + bar_w;
                let bar_y = sh - 66.0 * s;
                let bar_h = 58.0 * s;

                draw_rectangle(bar_x, bar_y, bar_w, bar_h, Color::from_rgba(16, 20, 26, 240));
                draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 1.3 * s, Color::from_rgba(148, 128, 76, 235));

                if ui_cmd_icon_button(
                    bar_x + 4.0 * s,
                    bar_y + 4.0 * s,
                    48.0 * s,
                    24.0 * s,
                    CmdBtnIcon::AddGeneral,
                    "ГЕН",
                    false,
                    false,
                    false,
                    s,
                    cmd_tap,
                    font,
                ) {
                    let aid = self.sim.create_army(self.player);
                    self.selected_army = Some(aid);
                    self.selected_marshal = None;
                    self.frontline_mode = false;
                    ui_hit = true;
                }
                if ui_cmd_icon_button(
                    bar_x + 4.0 * s,
                    bar_y + 30.0 * s,
                    48.0 * s,
                    24.0 * s,
                    CmdBtnIcon::AddMarshal,
                    "ФМ",
                    false,
                    false,
                    false,
                    s,
                    cmd_tap,
                    font,
                ) {
                    let mid = self.sim.create_marshal(self.player);
                    self.selected_marshal = Some(mid);
                    self.selected_army = None;
                    self.frontline_mode = false;
                    ui_hit = true;
                }
                if ui_cmd_icon_button(
                    bar_x + 55.0 * s,
                    bar_y + 4.0 * s,
                    48.0 * s,
                    50.0 * s,
                    CmdBtnIcon::AutoOrg,
                    "АВТО",
                    false,
                    false,
                    true,
                    s,
                    cmd_tap,
                    font,
                ) {
                    if let Some(mid) = self.sim.auto_organize_armies(self.player) {
                        self.selected_marshal = Some(mid);
                        self.selected_army = None;
                    }
                    ui_hit = true;
                }

                let mut cx = bar_x + 108.0 * s;
                let card_w = 56.0 * s;
                let card_h = 50.0 * s;

                let my_marshals: Vec<FieldMarshal> = self
                    .sim
                    .marshals
                    .iter()
                    .filter(|m| m.owner == self.player)
                    .cloned()
                    .collect();
                let my_armies: Vec<Army> = self
                    .sim
                    .armies
                    .iter()
                    .filter(|a| a.owner == self.player)
                    .cloned()
                    .collect();

                let mut toggle_collapse_mid: Option<u32> = None;

                // Сначала фельдмаршалы + их генералы (если фельдмаршал не свёрнут!)
                for fm in &my_marshals {
                    if cx + card_w > bar_r - 2.0 * s {
                        break;
                    }
                    let is_sel = self.selected_marshal == Some(fm.id);
                    let a_cnt = self.sim.marshal_army_count(fm.id);

                    // Кнопка сворачивания генералов прямо на карточке фельдмаршала (правый верхний угол)
                    let col_bx = cx + card_w - 14.5 * s;
                    let col_by = bar_y + 4.0 * s;
                    let col_bs = 14.5 * s;
                    let collapse_clicked = a_cnt > 0
                        && cmd_tap
                            .map(|p| p.x >= col_bx && p.x <= col_bx + col_bs && p.y >= col_by && p.y <= col_by + col_bs)
                            .unwrap_or(false);

                    let card_clicked = !collapse_clicked
                        && cmd_tap
                            .map(|p| p.x >= cx && p.x <= cx + card_w && p.y >= bar_y + 4.0 * s && p.y <= bar_y + 4.0 * s + card_h)
                            .unwrap_or(false);

                    draw_commander_portrait(&mut self.portraits, fm.id, cx, bar_y + 4.0 * s, card_w, card_h - 14.0 * s, fm.color, true, fm.skill);
                    draw_rectangle(cx, bar_y + 4.0 * s, card_w, 2.5 * s, GOLD);
                    draw_rectangle(cx, bar_y + 4.0 * s + card_h - 14.0 * s, card_w, 14.0 * s, Color::from_rgba(14, 16, 20, 245));
                    draw_star5(cx + 7.5 * s, bar_y + card_h - 3.0 * s, 3.8 * s, GOLD);
                    draw_txt(&format!("{}/5", a_cnt), cx + 14.5 * s, bar_y + card_h + 0.5 * s, 10.2 * s, GOLD, font);
                    if fm.execute_plan {
                        let px = cx + 2.5 * s;
                        let py = bar_y + 22.0 * s;
                        draw_rectangle(px, py, 11.5 * s, 11.5 * s, Color::from_rgba(40, 168, 72, 242));
                        draw_rectangle_lines(px, py, 11.5 * s, 11.5 * s, 0.9 * s, Color::from_rgba(168, 242, 178, 235));
                        draw_triangle(
                            vec2(px + 3.2 * s, py + 2.2 * s),
                            vec2(px + 3.2 * s, py + 9.3 * s),
                            vec2(px + 9.2 * s, py + 5.75 * s),
                            WHITE,
                        );
                    }
                    if a_cnt > 0 {
                        draw_rectangle(col_bx, col_by, col_bs, col_bs, Color::from_rgba(24, 28, 36, 242));
                        draw_rectangle_lines(col_bx, col_by, col_bs, col_bs, 1.0 * s, GOLD);
                        let mx = col_bx + col_bs * 0.5;
                        let my = col_by + col_bs * 0.5;
                        draw_line(mx - 3.5 * s, my, mx + 3.5 * s, my, 1.6 * s, GOLD);
                        if fm.collapsed {
                            draw_line(mx, my - 3.5 * s, mx, my + 3.5 * s, 1.6 * s, GOLD);
                        }
                    }
                    draw_rectangle_lines(cx, bar_y + 4.0 * s, card_w, card_h, if is_sel { 2.2 * s } else { 1.4 * s }, if is_sel { WHITE } else { GOLD });

                    if collapse_clicked {
                        toggle_collapse_mid = Some(fm.id);
                        ui_hit = true;
                    } else if card_clicked {
                        if is_sel {
                            self.selected_marshal = None;
                            self.frontline_mode = false;
                        } else {
                            self.selected_marshal = Some(fm.id);
                            self.selected_army = None;
                            self.frontline_mode = false;
                        }
                        ui_hit = true;
                    }
                    cx += card_w + 4.0 * s;

                    // Генералы этого фельдмаршала (скрываются при сворачивании!)
                    if !fm.collapsed {
                        for army in my_armies.iter().filter(|a| a.marshal_id == Some(fm.id)) {
                            if cx + card_w > bar_r - 2.0 * s {
                                break;
                            }
                            let is_a_sel = self.selected_army == Some(army.id);
                            let d_cnt = self.sim.army_division_count(army.id);
                            let acol = Color::from_rgba(army.color[0], army.color[1], army.color[2], 255);
                            let clicked = cmd_tap
                                .map(|p| p.x >= cx && p.x <= cx + card_w && p.y >= bar_y + 4.0 * s && p.y <= bar_y + 4.0 * s + card_h)
                                .unwrap_or(false);

                            draw_commander_portrait(&mut self.portraits, army.id, cx, bar_y + 4.0 * s, card_w, card_h - 14.0 * s, army.color, false, army.skill);
                            draw_rectangle(cx, bar_y + 4.0 * s, card_w, 3.0 * s, acol);
                            draw_rectangle(cx, bar_y + 4.0 * s + card_h - 14.0 * s, card_w, 14.0 * s, Color::from_rgba(14, 16, 20, 245));
                            draw_txt(&format!("{}/24", d_cnt), cx + 4.0 * s, bar_y + card_h + 0.5 * s, 10.2 * s, WHITE, font);
                            // Щиток со звездой — прикреплён к фельдмаршалу
                            draw_rectangle(cx + card_w - 13.0 * s, bar_y + card_h - 9.2 * s, 11.5 * s, 11.5 * s, Color::from_rgba(44, 34, 18, 245));
                            draw_rectangle_lines(cx + card_w - 13.0 * s, bar_y + card_h - 9.2 * s, 11.5 * s, 11.5 * s, 1.0 * s, GOLD);
                            draw_star5(cx + card_w - 7.25 * s, bar_y + card_h - 3.45 * s, 4.1 * s, GOLD);
                            if army.execute_plan {
                                let px = cx + card_w - 13.5 * s;
                                let py = bar_y + 8.0 * s;
                                draw_rectangle(px, py, 11.5 * s, 11.5 * s, Color::from_rgba(40, 168, 72, 242));
                                draw_rectangle_lines(px, py, 11.5 * s, 11.5 * s, 0.9 * s, Color::from_rgba(168, 242, 178, 235));
                                draw_triangle(
                                    vec2(px + 3.2 * s, py + 2.2 * s),
                                    vec2(px + 3.2 * s, py + 9.3 * s),
                                    vec2(px + 9.2 * s, py + 5.75 * s),
                                    WHITE,
                                );
                            } else if army.frontline_enemy.is_some() {
                                let px = cx + card_w - 12.0 * s;
                                let py = bar_y + 8.0 * s;
                                draw_rectangle(px, py, 10.0 * s, 10.0 * s, Color::from_rgba(18, 22, 28, 230));
                                draw_rectangle_lines(px, py, 10.0 * s, 10.0 * s, 1.0 * s, acol);
                                draw_line(px + 2.0 * s, py + 7.5 * s, px + 8.0 * s, py + 2.5 * s, 1.6 * s, acol);
                            }
                            draw_rectangle_lines(
                                cx,
                                bar_y + 4.0 * s,
                                card_w,
                                card_h,
                                if is_a_sel { 2.2 * s } else { 1.1 * s },
                                if is_a_sel { WHITE } else { acol },
                            );
                            if clicked {
                                if is_a_sel {
                                    self.selected_army = None;
                                    self.frontline_mode = false;
                                } else {
                                    self.selected_army = Some(army.id);
                                    self.selected_marshal = None;
                                    self.frontline_mode = false;
                                }
                                ui_hit = true;
                            }
                            cx += card_w + 4.0 * s;
                        }
                    }
                }

                // Неприкреплённые генералы
                for army in my_armies.iter().filter(|a| a.marshal_id.is_none()) {
                    if cx + card_w > bar_r - 2.0 * s {
                        break;
                    }
                    let is_sel = self.selected_army == Some(army.id);
                    let d_cnt = self.sim.army_division_count(army.id);
                    let col = Color::from_rgba(army.color[0], army.color[1], army.color[2], 255);
                    let clicked = cmd_tap
                        .map(|p| p.x >= cx && p.x <= cx + card_w && p.y >= bar_y + 4.0 * s && p.y <= bar_y + 4.0 * s + card_h)
                        .unwrap_or(false);

                    draw_commander_portrait(&mut self.portraits, army.id, cx, bar_y + 4.0 * s, card_w, card_h - 14.0 * s, army.color, false, army.skill);
                    draw_rectangle(cx, bar_y + 4.0 * s, card_w, 3.0 * s, col);
                    draw_rectangle(cx, bar_y + 4.0 * s + card_h - 14.0 * s, card_w, 14.0 * s, Color::from_rgba(14, 16, 20, 245));
                    draw_txt(&format!("{}/24", d_cnt), cx + 4.0 * s, bar_y + card_h + 0.5 * s, 10.2 * s, WHITE, font);
                    if army.execute_plan {
                        let px = cx + card_w - 13.5 * s;
                        let py = bar_y + 8.0 * s;
                        draw_rectangle(px, py, 11.5 * s, 11.5 * s, Color::from_rgba(40, 168, 72, 242));
                        draw_rectangle_lines(px, py, 11.5 * s, 11.5 * s, 0.9 * s, Color::from_rgba(168, 242, 178, 235));
                        draw_triangle(
                            vec2(px + 3.2 * s, py + 2.2 * s),
                            vec2(px + 3.2 * s, py + 9.3 * s),
                            vec2(px + 9.2 * s, py + 5.75 * s),
                            WHITE,
                        );
                    } else if army.frontline_enemy.is_some() {
                        let px = cx + card_w - 12.0 * s;
                        let py = bar_y + 8.0 * s;
                        draw_rectangle(px, py, 10.0 * s, 10.0 * s, Color::from_rgba(18, 22, 28, 230));
                        draw_rectangle_lines(px, py, 10.0 * s, 10.0 * s, 1.0 * s, col);
                        draw_line(px + 2.0 * s, py + 7.5 * s, px + 8.0 * s, py + 2.5 * s, 1.6 * s, col);
                    }
                    draw_rectangle_lines(
                        cx,
                        bar_y + 4.0 * s,
                        card_w,
                        card_h,
                        if is_sel { 2.2 * s } else { 1.1 * s },
                        if is_sel { WHITE } else { col },
                    );
                    if clicked {
                        if is_sel {
                            self.selected_army = None;
                            self.frontline_mode = false;
                        } else {
                            self.selected_army = Some(army.id);
                            self.selected_marshal = None;
                            self.frontline_mode = false;
                        }
                        ui_hit = true;
                    }
                    cx += card_w + 4.0 * s;
                }

                if let Some(mid) = toggle_collapse_mid {
                    self.sim.toggle_marshal_collapse(self.player, mid);
                }

                // Панель приказов над выбранным генералом или фельдмаршалом (иконки + автоподгонка текста!)
                let cmd_w = self.cmd_bar_width(sw, bar_x, bar_w, s);
                let cmd_r = bar_x + cmd_w;
                if let Some(aid) = self.selected_army {
                    if let Some(army) = self.sim.armies.iter().find(|a| a.id == aid && a.owner == self.player).cloned() {
                        let oy = bar_y - 38.0 * s;
                        draw_rectangle(bar_x, oy, cmd_w, 34.0 * s, Color::from_rgba(20, 26, 34, 244));
                        draw_rectangle_lines(bar_x, oy, cmd_w, 34.0 * s, 1.2 * s, Color::from_rgba(army.color[0], army.color[1], army.color[2], 255));

                        let front_lbl = army
                            .frontline_enemy
                            .map(|ec| format!("ФР.:{}", self.sim.countries[ec].tag))
                            .unwrap_or_else(|| "ФРОНТ".to_string());
                        let mut ox = bar_x + 4.0 * s;
                        if ui_cmd_icon_button(ox, oy + 4.0 * s, 76.0 * s, 26.0 * s, CmdBtnIcon::Frontline, &front_lbl, self.frontline_mode, false, false, s, cmd_tap, font) {
                            self.frontline_mode = !self.frontline_mode;
                            self.order_mode = false;
                            ui_hit = true;
                        }
                        ox += 79.0 * s;
                        if ui_cmd_icon_button(
                            ox,
                            oy + 4.0 * s,
                            56.0 * s,
                            26.0 * s,
                            if army.execute_plan { CmdBtnIcon::PlanStop } else { CmdBtnIcon::PlanPlay },
                            if army.execute_plan { "СТОП" } else { "ПЛАН" },
                            army.execute_plan,
                            false,
                            false,
                            s,
                            cmd_tap,
                            font,
                        ) {
                            self.sim.toggle_army_plan(self.player, aid);
                            ui_hit = true;
                        }
                        ox += 59.0 * s;
                        if ui_cmd_icon_button(ox, oy + 4.0 * s, 56.0 * s, 26.0 * s, CmdBtnIcon::AddFreeDivs, "СВОБ", false, false, false, s, cmd_tap, font) {
                            self.sim.assign_unassigned_to_army(self.player, aid);
                            ui_hit = true;
                        }
                        ox += 59.0 * s;
                        if let Some(spid) = self.selected_prov.filter(|&pid| self.sim.provinces[pid].owner == self.player) {
                            if ox + 48.0 * s <= cmd_r - 62.0 * s {
                                if ui_cmd_icon_button(ox, oy + 4.0 * s, 48.0 * s, 26.0 * s, CmdBtnIcon::AddRegDivs, "РЕГ", false, false, false, s, cmd_tap, font) {
                                    self.sim.assign_province_divs_to_army(self.player, spid, aid);
                                    ui_hit = true;
                                }
                                ox += 51.0 * s;
                            }
                        }
                        let (grp_ic, grp_lbl) = if army.marshal_id.is_some() {
                            (CmdBtnIcon::FromMarshal, "ИЗ ФМ")
                        } else {
                            (CmdBtnIcon::ToMarshal, "В ФМ")
                        };
                        if ox + 58.0 * s <= cmd_r - 62.0 * s {
                            if ui_cmd_icon_button(ox, oy + 4.0 * s, 58.0 * s, 26.0 * s, grp_ic, grp_lbl, army.marshal_id.is_some(), false, false, s, cmd_tap, font) {
                                if army.marshal_id.is_some() {
                                    self.sim.attach_army_to_marshal(self.player, aid, None);
                                } else {
                                    let target_fm = self
                                        .sim
                                        .marshals
                                        .iter()
                                        .find(|m| m.owner == self.player && self.sim.marshal_army_count(m.id) < MAX_MARSHAL_ARMIES)
                                        .map(|m| m.id)
                                        .unwrap_or_else(|| self.sim.create_marshal(self.player));
                                    self.sim.attach_army_to_marshal(self.player, aid, Some(target_fm));
                                }
                                ui_hit = true;
                            }
                            ox += 61.0 * s;
                        }
                        if army.frontline_enemy.is_some() && ox + 56.0 * s <= cmd_r - 62.0 * s {
                            if ui_cmd_icon_button(ox, oy + 4.0 * s, 56.0 * s, 26.0 * s, CmdBtnIcon::ClearFront, "СНЯТЬ", false, false, false, s, cmd_tap, font) {
                                self.sim.set_army_frontline(self.player, aid, None, None);
                                ui_hit = true;
                            }
                        }
                        if ui_cmd_icon_button(cmd_r - 58.0 * s, oy + 4.0 * s, 54.0 * s, 26.0 * s, CmdBtnIcon::Delete, "УДАЛ.", false, true, false, s, cmd_tap, font) {
                            self.sim.delete_army(self.player, aid);
                            self.selected_army = None;
                            self.frontline_mode = false;
                            ui_hit = true;
                        }
                    } else {
                        self.selected_army = None;
                    }
                } else if let Some(mid) = self.selected_marshal {
                    if let Some(fm) = self.sim.marshals.iter().find(|m| m.id == mid && m.owner == self.player).cloned() {
                        let oy = bar_y - 38.0 * s;
                        draw_rectangle(bar_x, oy, cmd_w, 34.0 * s, Color::from_rgba(24, 22, 18, 244));
                        draw_rectangle_lines(bar_x, oy, cmd_w, 34.0 * s, 1.3 * s, GOLD);

                        let front_lbl = fm
                            .frontline_enemy
                            .map(|ec| format!("ГР.:{}", self.sim.countries[ec].tag))
                            .unwrap_or_else(|| "ФРОНТ ГР.".to_string());
                        let mut ox = bar_x + 4.0 * s;
                        if ui_cmd_icon_button(ox, oy + 4.0 * s, 80.0 * s, 26.0 * s, CmdBtnIcon::FrontlineGroup, &front_lbl, self.frontline_mode, false, false, s, cmd_tap, font) {
                            self.frontline_mode = !self.frontline_mode;
                            self.order_mode = false;
                            ui_hit = true;
                        }
                        ox += 83.0 * s;
                        if ui_cmd_icon_button(
                            ox,
                            oy + 4.0 * s,
                            58.0 * s,
                            26.0 * s,
                            if fm.execute_plan { CmdBtnIcon::PlanStop } else { CmdBtnIcon::PlanPlay },
                            if fm.execute_plan { "СТОП" } else { "ПЛАН" },
                            fm.execute_plan,
                            false,
                            false,
                            s,
                            cmd_tap,
                            font,
                        ) {
                            self.sim.toggle_marshal_plan(self.player, mid);
                            ui_hit = true;
                        }
                        ox += 61.0 * s;
                        if ui_cmd_icon_button(
                            ox,
                            oy + 4.0 * s,
                            64.0 * s,
                            26.0 * s,
                            if fm.collapsed { CmdBtnIcon::Expand } else { CmdBtnIcon::Collapse },
                            if fm.collapsed { "РАЗВ." } else { "СВЕРН." },
                            fm.collapsed,
                            false,
                            false,
                            s,
                            cmd_tap,
                            font,
                        ) {
                            self.sim.toggle_marshal_collapse(self.player, mid);
                            ui_hit = true;
                        }
                        ox += 67.0 * s;
                        if fm.frontline_enemy.is_some() && ox + 56.0 * s <= cmd_r - 62.0 * s {
                            if ui_cmd_icon_button(ox, oy + 4.0 * s, 56.0 * s, 26.0 * s, CmdBtnIcon::ClearFront, "СНЯТЬ", false, false, false, s, cmd_tap, font) {
                                self.sim.set_marshal_frontline(self.player, mid, None, None);
                                ui_hit = true;
                            }
                        }
                        if ui_cmd_icon_button(cmd_r - 58.0 * s, oy + 4.0 * s, 54.0 * s, 26.0 * s, CmdBtnIcon::Delete, "УДАЛ.", false, true, false, s, cmd_tap, font) {
                            self.sim.delete_marshal(self.player, mid);
                            self.selected_marshal = None;
                            self.frontline_mode = false;
                            ui_hit = true;
                        }
                    } else {
                        self.selected_marshal = None;
                    }
                }
            }

            // ===== ВКЛАДКА 9: НАЦИОНАЛЬНЫЕ ФОКУСЫ (2D-ХОЛСТ HoI4 · 56 ФОКУСОВ НА ДЕРЖАВУ) =====
            if self.active_tab == 9 && self.sim.peace_conf.is_none() {
                let f_act = draw_focus_panel(
                    self.player,
                    &self.sim.countries[self.player],
                    &mut self.focus_scroll,
                    &mut self.selected_focus,
                    s,
                    sw,
                    sh,
                    tap,
                    font,
                );
                if tap.map(|p| p.x >= 8.0 * s && p.x <= sw - 8.0 * s && p.y >= 64.0 * s && p.y <= sh - 10.0 * s).unwrap_or(false) {
                    ui_hit = true;
                }
                match f_act {
                    FocusUiAction::Close => {
                        self.active_tab = 5;
                        ui_hit = true;
                    }
                    FocusUiAction::Start(fi) => {
                        self.sim.start_focus(self.player, fi);
                        ui_hit = true;
                    }
                    FocusUiAction::None => {}
                }
            }

            // ===== ВКЛАДКА 10: ОТДЕЛЬНАЯ ПАНЕЛЬ РЕСУРСОВ 1910 =====
            if self.active_tab == 10 && self.sim.peace_conf.is_none() {
                let dx = 10.0 * s;
                let dy = 84.0 * s;
                let dw = 412.0 * s;
                let dh = 304.0 * s;
                draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 128));
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 24, 248));
                draw_rectangle_lines(dx, dy, dw, dh, 1.6 * s, Color::from_rgba(136, 168, 128, 240));
                draw_txt("РЕСУРСЫ СТРАНЫ (1910)", dx + 12.0 * s, dy + 20.0 * s, 13.6 * s, GOLD, font);
                if ui_button(dx + dw - 34.0 * s, dy + 4.0 * s, 26.0 * s, 20.0 * s, "X", false, s, tap, font) {
                    self.active_tab = 0;
                    ui_hit = true;
                }
                let rtot = self.sim.country_resources(self.player);
                let rrows: [(&str, u32, &str, Color); 6] = [
                    ("Уголь", rtot.0, "энергия, заводы и железные дороги", Color::from_rgba(176, 184, 196, 255)),
                    ("Нефть", rtot.1, "флот, бронетехника и авиация", Color::from_rgba(222, 168, 86, 255)),
                    ("Железо", rtot.2, "сталь, пушки, винтовки и корабли", Color::from_rgba(136, 186, 228, 255)),
                    ("Каучук", rtot.3, "шины, техника и изоляция", Color::from_rgba(128, 212, 132, 255)),
                    ("Вольфрам", rtot.4, "тяжёлая артиллерия и бронебойные", Color::from_rgba(226, 132, 108, 255)),
                    ("Алюминий", rtot.5, "бокситы, дирижабли и аэропланы", Color::from_rgba(168, 224, 242, 255)),
                ];
                for (i, (rn, val, rdesc, rcol)) in rrows.iter().enumerate() {
                    let ry = dy + 32.0 * s + i as f32 * 38.0 * s;
                    draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 33.0 * s, Color::from_rgba(22, 28, 36, 244));
                    draw_rectangle(dx + 8.0 * s, ry, 4.0 * s, 33.0 * s, *rcol);
                    draw_rectangle_lines(dx + 8.0 * s, ry, dw - 16.0 * s, 33.0 * s, 0.9 * s, Color::from_rgba(64, 74, 88, 210));
                    draw_txt(rn, dx + 18.0 * s, ry + 15.0 * s, 11.4 * s, *rcol, font);
                    draw_txt(rdesc, dx + 18.0 * s, ry + 27.5 * s, 8.6 * s, LIGHTGRAY, font);
                    draw_txt(&format!("{:>5}", val), dx + dw - 62.0 * s, ry + 21.0 * s, 13.8 * s, WHITE, font);
                }
                if ui_button(dx + 10.0 * s, dy + dh - 34.0 * s, dw - 20.0 * s, 26.0 * s, "ГЕОЛОГОРАЗВЕДКА В РЕШЕНИЯХ →", false, s, tap, font) {
                    self.active_tab = 8;
                    self.decision_cat = DecisionCategory::Exploration;
                    ui_hit = true;
                }
                if tap.map(|p| p.x >= dx && p.x <= dx + dw && p.y >= dy && p.y <= dy + dh).unwrap_or(false) {
                    ui_hit = true;
                }
            }

            // ===== ВКЛАДКА 8: РЕШЕНИЯ (ПОЛИТИКА И ГЕОЛОГОРАЗВЕДКА 1910) =====
            if self.active_tab == 8 && self.sim.peace_conf.is_none() {
                let res_tot = self.sim.country_resources(self.player);
                let d_act = draw_decisions_panel(
                    &self.sim.countries[self.player],
                    res_tot,
                    self.decision_cat,
                    s,
                    tap,
                    font,
                );
                if tap.map(|p| p.x >= 10.0 * s && p.x <= 478.0 * s && p.y >= 66.0 * s && p.y <= 434.0 * s).unwrap_or(false) {
                    ui_hit = true;
                }
                match d_act {
                    DecisionUiAction::Close => {
                        self.active_tab = 0;
                        ui_hit = true;
                    }
                    DecisionUiAction::SelectCategory(cat) => {
                        self.decision_cat = cat;
                        ui_hit = true;
                    }
                    DecisionUiAction::Execute(did) => {
                        self.sim.execute_decision(self.player, did);
                        ui_hit = true;
                    }
                    DecisionUiAction::None => {}
                }
            }

            // ===== ВКЛАДКА 7: НАУКА И ИССЛЕДОВАНИЯ =====
            if self.active_tab == 7 && self.sim.peace_conf.is_none() {
                let action = draw_research_panel(
                    &self.sim.countries[self.player].research,
                    self.sim.year,
                    self.research_branch,
                    self.research_subtab,
                    &mut self.research_scroll,
                    self.research_selected,
                    s,
                    tap,
                    font,
                );
                if tap
                    .map(|p| p.x >= 10.0 * s && p.x <= 482.0 * s && p.y >= 66.0 * s && p.y <= 454.0 * s)
                    .unwrap_or(false)
                {
                    ui_hit = true;
                }
                match action {
                    ResearchUiAction::Close => {
                        self.active_tab = 0;
                        ui_hit = true;
                    }
                    ResearchUiAction::SelectBranch(b) => {
                        self.research_branch = b;
                        self.research_subtab = 0;
                        self.research_scroll = Vec2::ZERO;
                        self.research_selected = first_tech_in_branch(b);
                        ui_hit = true;
                    }
                    ResearchUiAction::SelectSubtab(st) => {
                        self.research_subtab = st;
                        self.research_scroll = Vec2::ZERO;
                        self.research_selected = ALL_TECHS
                            .iter()
                            .find(|t| {
                                t.branch == self.research_branch
                                    && if st == 1 { t.row >= 5 } else { t.row < 5 }
                            })
                            .map(|t| t.id);
                        ui_hit = true;
                    }
                    ResearchUiAction::SelectModPage(_) => {
                        ui_hit = true;
                    }
                    ResearchUiAction::SelectTech(tid) => {
                        let td = tech_def(tid);
                        self.research_selected = Some(tid);
                        self.research_branch = td.branch;
                        self.research_subtab = if td.branch.has_modules_subtab() && td.row >= 5 { 1 } else { 0 };
                        ui_hit = true;
                    }
                    ResearchUiAction::Start(tid) => {
                        self.sim.start_research(self.player, tid);
                        self.research_selected = Some(tid);
                        ui_hit = true;
                    }
                    ResearchUiAction::Cancel(tid) => {
                        self.sim.cancel_research(self.player, tid);
                        ui_hit = true;
                    }
                    ResearchUiAction::None => {}
                }
            }

            // ===== ВКЛАДКА 1: СТРОИТЕЛЬСТВО =====
            if self.active_tab == 1 {
                let dx = 10.0 * s;
                let dy = 84.0 * s;
                let dw = 432.0 * s;
                let dh = 382.0 * s;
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
                    &format!("Гражд.: {}  |  Ширпотреб: {}  |  На стройку: {}", civ_f, cg, avail),
                    dx + 10.0 * s,
                    dy + 38.0 * s,
                    12.5 * s,
                    LIGHTGRAY,
                    font,
                );

                let kinds = [
                    (BuildKind::CivFactory, "Фабр."),
                    (BuildKind::MilFactory, "Воен."),
                    (BuildKind::Dockyard, "Верфь"),
                    (BuildKind::Infrastructure, "Инфр."),
                    (BuildKind::Airbase, "Аэро"),
                    (BuildKind::Fort, "Бунк."),
                ];
                for (k_i, (kind, label_s)) in kinds.iter().enumerate() {
                    let bx = dx + 6.0 * s + k_i as f32 * 70.5 * s;
                    let by = dy + 45.0 * s;
                    let bw = 67.5 * s;
                    let bh = 44.0 * s;
                    let is_act = self.build_brush == Some(*kind);
                    let accent = build_kind_color(*kind);
                    let clicked = tap
                        .map(|p| p.x >= bx && p.x <= bx + bw && p.y >= by && p.y <= by + bh)
                        .unwrap_or(false);
                    let bg = if is_act {
                        Color::from_rgba(52, 64, 78, 250)
                    } else {
                        Color::from_rgba(30, 36, 46, 245)
                    };
                    draw_rectangle(bx, by, bw, bh, bg);
                    draw_rectangle(bx, by, bw, 3.0 * s, accent);
                    draw_rectangle_lines(bx, by, bw, bh, if is_act { 2.0 * s } else { 1.0 * s }, if is_act { accent } else { GRAY });
                    draw_build_icon(*kind, bx + bw * 0.5, by + 18.0 * s, 20.0 * s);
                    draw_txt(label_s, bx + 14.0 * s, by + 40.0 * s, 11.0 * s, WHITE, font);

                    if clicked {
                        self.build_brush = if is_act { None } else { Some(*kind) };
                        ui_hit = true;
                    }
                }

                if let Some(bk) = self.build_brush {
                    let accent = build_kind_color(bk);
                    let hint = if bk == BuildKind::Dockyard {
                        "Военная верфь — только в регионах с выходом к морю"
                    } else {
                        "Кликайте по своим провинциям на карте для постройки"
                    };
                    draw_rectangle(dx + 8.0 * s, dy + 94.0 * s, dw - 16.0 * s, 22.0 * s, Color::from_rgba(24, 34, 44, 245));
                    draw_rectangle(dx + 8.0 * s, dy + 94.0 * s, 4.0 * s, 22.0 * s, accent);
                    draw_txt(
                        &format!("{}: {}", bk.short_label(), hint),
                        dx + 16.0 * s,
                        dy + 109.0 * s,
                        11.3 * s,
                        accent,
                        font,
                    );
                } else {
                    draw_txt(
                        "Выберите значок постройки выше и кликайте по карте",
                        dx + 10.0 * s,
                        dy + 109.0 * s,
                        11.8 * s,
                        GRAY,
                        font,
                    );
                }

                let q_len = self.sim.countries[self.player].build_queue.len();
                let visible = 4usize;
                if self.queue_scroll > q_len.saturating_sub(visible) {
                    self.queue_scroll = q_len.saturating_sub(visible);
                }

                draw_line(dx + 8.0 * s, dy + 121.0 * s, dx + dw - 8.0 * s, dy + 121.0 * s, 1.0 * s, DARKGRAY);
                draw_txt(
                    &format!("ОЧЕРЕДЬ ({}/{})", q_len, MAX_BUILD_QUEUE),
                    dx + 10.0 * s,
                    dy + 135.0 * s,
                    12.5 * s,
                    GOLD,
                    font,
                );
                if q_len > visible {
                    if ui_button(dx + dw - 134.0 * s, dy + 123.0 * s, 28.0 * s, 18.0 * s, "<<", false, s, tap, font) {
                        self.queue_scroll = self.queue_scroll.saturating_sub(4);
                        ui_hit = true;
                    }
                    if ui_button(dx + dw - 102.0 * s, dy + 123.0 * s, 28.0 * s, 18.0 * s, " ^", false, s, tap, font) {
                        self.queue_scroll = self.queue_scroll.saturating_sub(1);
                        ui_hit = true;
                    }
                    if ui_button(dx + dw - 70.0 * s, dy + 123.0 * s, 28.0 * s, 18.0 * s, " v", false, s, tap, font) {
                        if self.queue_scroll + visible < q_len {
                            self.queue_scroll += 1;
                        }
                        ui_hit = true;
                    }
                    if ui_button(dx + dw - 38.0 * s, dy + 123.0 * s, 28.0 * s, 18.0 * s, ">>", false, s, tap, font) {
                        self.queue_scroll = (self.queue_scroll + 4).min(q_len.saturating_sub(visible));
                        ui_hit = true;
                    }
                }

                if q_len == 0 {
                    draw_txt("Очередь пуста — фабрики простаивают.", dx + 10.0 * s, dy + 164.0 * s, 13.0 * s, GRAY, font);
                } else {
                    let mut used_vec = Vec::with_capacity(q_len);
                    let mut rem_civ = avail;
                    for _ in 0..q_len {
                        let u = rem_civ.min(15);
                        rem_civ = rem_civ.saturating_sub(u);
                        used_vec.push(u);
                    }

                    let mut count_cmd: Option<(usize, i32)> = None;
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
                        let pname = short_name(self.sim.provinces[order.province].name, 20);
                        let rx0 = dx + 6.0 * s;
                        let rw = dw - 12.0 * s;
                        let ry = dy + 144.0 * s + row_i as f32 * 56.0 * s;

                        draw_rectangle(rx0, ry, rw, 52.0 * s, Color::from_rgba(26, 32, 42, 235));
                        draw_rectangle_lines(rx0, ry, rw, 52.0 * s, 1.0 * s, Color::from_rgba(70, 78, 92, 255));

                        let ibx = rx0 + 4.0 * s;
                        let iby = ry + 6.0 * s;
                        draw_rectangle(ibx, iby, 34.0 * s, 40.0 * s, Color::from_rgba(16, 20, 26, 255));
                        draw_rectangle_lines(ibx, iby, 34.0 * s, 40.0 * s, 1.0 * s, build_kind_color(order.kind));
                        draw_build_icon(order.kind, ibx + 16.0 * s, iby + 18.0 * s, 23.0 * s);
                        let cnt_s = format!("{}", order.count);
                        let badge_w = if order.count >= 10 { 19.0 * s } else { 14.0 * s };
                        draw_rectangle(ibx + 34.0 * s - badge_w, iby + 25.0 * s, badge_w, 15.0 * s, Color::from_rgba(10, 12, 16, 235));
                        draw_txt(&cnt_s, ibx + 36.0 * s - badge_w, iby + 37.0 * s, 12.5 * s, WHITE, font);

                        let pmx = rx0 + 41.0 * s;
                        if ui_button(pmx, ry + 5.0 * s, 20.0 * s, 20.0 * s, "+", false, s, tap, font) {
                            count_cmd = Some((idx, 1));
                            ui_hit = true;
                        }
                        if ui_button(pmx, ry + 27.0 * s, 20.0 * s, 20.0 * s, "-", false, s, tap, font) {
                            count_cmd = Some((idx, -1));
                            ui_hit = true;
                        }

                        let mx = rx0 + 66.0 * s;
                        draw_txt(&format!("{}. {}", idx + 1, pname), mx, ry + 15.0 * s, 11.8 * s, WHITE, font);
                        draw_txt(
                            &days_txt,
                            mx + 198.0 * s,
                            ry + 15.0 * s,
                            11.2 * s,
                            if used > 0 { Color::from_rgba(145, 240, 155, 255) } else { ORANGE },
                            font,
                        );

                        for slot in 0..15u32 {
                            let sx = mx + slot as f32 * 11.5 * s;
                            let sy = ry + 20.0 * s;
                            let col = if slot < used {
                                Color::from_rgba(244, 158, 42, 255)
                            } else {
                                Color::from_rgba(45, 52, 64, 255)
                            };
                            draw_rectangle(sx, sy, 9.0 * s, 10.5 * s, col);
                        }
                        draw_txt(&format!("{}/15", used), mx + 178.0 * s, ry + 29.5 * s, 11.2 * s, GOLD, font);

                        draw_rectangle(mx, ry + 36.0 * s, 254.0 * s, 11.0 * s, Color::from_rgba(38, 44, 54, 255));
                        draw_rectangle(mx, ry + 36.0 * s, 254.0 * s * (pct / 100.0), 11.0 * s, Color::from_rgba(78, 175, 96, 255));
                        draw_txt(&format!("{:.0}%", pct), mx + 226.0 * s, ry + 45.5 * s, 10.5 * s, WHITE, font);

                        if ui_button(rx0 + 332.0 * s, ry + 6.0 * s, 26.0 * s, 40.0 * s, "^", false, s, tap, font) {
                            move_cmd = Some((idx, -1));
                            ui_hit = true;
                        }
                        if ui_button(rx0 + 361.0 * s, ry + 6.0 * s, 26.0 * s, 40.0 * s, "v", false, s, tap, font) {
                            move_cmd = Some((idx, 1));
                            ui_hit = true;
                        }
                        if ui_button(rx0 + 390.0 * s, ry + 6.0 * s, 26.0 * s, 40.0 * s, "X", false, s, tap, font) {
                            cancel_idx = Some(idx);
                            ui_hit = true;
                        }
                    }

                    if let Some((ci, dlt)) = count_cmd {
                        self.sim.adjust_building_count(self.player, ci, dlt);
                    }
                    if let Some((mi, dlt)) = move_cmd {
                        self.sim.move_building(self.player, mi, dlt);
                    }
                    if let Some(ci) = cancel_idx {
                        self.sim.cancel_building(self.player, ci);
                    }
                }
            }
            // ===== ВКЛАДКА 2: ПРОИЗВОДСТВО (ТОЧНАЯ ДВУХПАНЕЛЬНАЯ СХЕМА HoI4) =====
            else if self.active_tab == 2 && self.sim.peace_conf.is_none() {
                let dx = 8.0 * s;
                let dy = 66.0 * s;
                let dw = 398.0 * s;
                let dh = (sh - 76.0 * s).clamp(320.0 * s, 520.0 * s);

                // Левая панель «Производство» (тёмная бронза/графит HoI4)
                draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 155));
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(18, 20, 18, 250));
                draw_rectangle(dx, dy, dw, 26.0 * s, Color::from_rgba(28, 30, 26, 252));
                draw_line(dx, dy + 26.0 * s, dx + dw, dy + 26.0 * s, 1.4 * s, Color::from_rgba(148, 126, 76, 240));
                draw_rectangle_lines(dx, dy, dw, dh, 1.6 * s, Color::from_rgba(128, 108, 66, 240));
                draw_txt("Производство", dx + 12.0 * s, dy + 18.0 * s, 14.0 * s, Color::from_rgba(242, 232, 206, 255), font);
                if ui_button(dx + dw - 30.0 * s, dy + 4.0 * s, 24.0 * s, 19.0 * s, "X", false, s, tap, font) {
                    self.active_tab = 0;
                    self.prod_picker_cat = 0;
                    ui_hit = true;
                }

                // Верхняя полоска 6 ресурсов (как в HoI4!)
                let rtot = self.sim.country_resources(self.player);
                let res_bar_y = dy + 28.0 * s;
                draw_rectangle(dx + 2.0 * s, res_bar_y, dw - 4.0 * s, 22.0 * s, Color::from_rgba(12, 14, 13, 248));
                let r_items: [(&str, u32, Color); 6] = [
                    ("УГ", rtot.0, Color::from_rgba(176, 184, 196, 255)),
                    ("НФ", rtot.1, Color::from_rgba(222, 168, 86, 255)),
                    ("ЖЛ", rtot.2, Color::from_rgba(136, 186, 228, 255)),
                    ("КЧ", rtot.3, Color::from_rgba(128, 212, 132, 255)),
                    ("ВЛ", rtot.4, Color::from_rgba(226, 132, 108, 255)),
                    ("АЛ", rtot.5, Color::from_rgba(168, 224, 242, 255)),
                ];
                let rw_item = (dw - 12.0 * s) / 6.0;
                for (ri, (rtag, rval, rcol)) in r_items.iter().enumerate() {
                    let rx = dx + 6.0 * s + ri as f32 * rw_item;
                    draw_circle(rx + 6.0 * s, res_bar_y + 11.0 * s, 3.8 * s, *rcol);
                    draw_txt(&format!("{} {}", rtag, rval), rx + 12.0 * s, res_bar_y + 15.0 * s, 9.0 * s, Color::from_rgba(168, 232, 158, 255), font);
                }

                // Два блока заголовков HoI4: «Военные заводы» (с [+]) и «Верфи» (с [⚓+])
                let free_m = self.sim.free_mil(self.player);
                let assigned_m = self.sim.assigned_mil(self.player);
                let hdr_y = res_bar_y + 24.0 * s;
                let left_grp_w = 248.0 * s;
                draw_rectangle(dx + 4.0 * s, hdr_y, left_grp_w, 48.0 * s, Color::from_rgba(26, 28, 24, 248));
                draw_rectangle_lines(dx + 4.0 * s, hdr_y, left_grp_w, 48.0 * s, 1.0 * s, Color::from_rgba(88, 86, 68, 220));
                draw_txt(
                    &format!("Военные заводы  {}/{}", assigned_m, mil_f),
                    dx + 10.0 * s,
                    hdr_y + 14.0 * s,
                    10.2 * s,
                    if free_m > 0 { Color::from_rgba(154, 234, 128, 255) } else { GOLD },
                    font,
                );
                // Кнопки [+] категорий (Винтовки/Арт/Подд | Броня | Самолёты) — открывают правую панель!
                let mil_btns: [(u8, &str); 3] = [(1, "Винт +"), (2, "Арт/Подд +"), (4, "Авиа +")];
                for (bi, (cid_b, blbl)) in mil_btns.iter().enumerate() {
                    let bx = dx + 8.0 * s + bi as f32 * 80.0 * s;
                    let act = self.prod_picker_cat == *cid_b;
                    let bbg = if act { Color::from_rgba(82, 84, 42, 252) } else { Color::from_rgba(44, 48, 38, 248) };
                    draw_rectangle(bx, hdr_y + 19.0 * s, 76.0 * s, 25.0 * s, bbg);
                    draw_rectangle_lines(bx, hdr_y + 19.0 * s, 76.0 * s, 25.0 * s, if act { 1.6 * s } else { 1.0 * s }, if act { GOLD } else { Color::from_rgba(116, 114, 86, 225) });
                    draw_txt_centered(blbl, bx + 38.0 * s, hdr_y + 35.5 * s, 9.0 * s, if act { GOLD } else { Color::from_rgba(220, 232, 198, 255) }, font);
                    if tap.map(|p| p.x >= bx && p.x <= bx + 76.0 * s && p.y >= hdr_y + 19.0 * s && p.y <= hdr_y + 44.0 * s).unwrap_or(false) {
                        self.prod_picker_cat = if act { 0 } else { *cid_b };
                        ui_hit = true;
                    }
                }

                // Блок «Верфи» (⚓+)
                let ngrp_x = dx + left_grp_w + 8.0 * s;
                let ngrp_w = dw - left_grp_w - 12.0 * s;
                draw_rectangle(ngrp_x, hdr_y, ngrp_w, 48.0 * s, Color::from_rgba(20, 28, 36, 248));
                draw_rectangle_lines(ngrp_x, hdr_y, ngrp_w, 48.0 * s, 1.0 * s, Color::from_rgba(68, 124, 148, 225));
                draw_txt(&format!("Верфи  {}", docks_f), ngrp_x + 8.0 * s, hdr_y + 14.0 * s, 10.2 * s, Color::from_rgba(128, 228, 242, 255), font);
                let act_nav = self.prod_picker_cat == 5;
                let nb_bg = if act_nav { Color::from_rgba(44, 78, 98, 252) } else { Color::from_rgba(28, 46, 62, 248) };
                draw_rectangle(ngrp_x + 6.0 * s, hdr_y + 19.0 * s, ngrp_w - 12.0 * s, 25.0 * s, nb_bg);
                draw_rectangle_lines(ngrp_x + 6.0 * s, hdr_y + 19.0 * s, ngrp_w - 12.0 * s, 25.0 * s, if act_nav { 1.6 * s } else { 1.0 * s }, if act_nav { GOLD } else { Color::from_rgba(92, 174, 202, 230) });
                draw_txt_centered("⚓ Корабли +", ngrp_x + ngrp_w * 0.5, hdr_y + 35.5 * s, 9.2 * s, if act_nav { GOLD } else { Color::from_rgba(156, 234, 248, 255) }, font);
                if tap.map(|p| p.x >= ngrp_x + 6.0 * s && p.x <= ngrp_x + ngrp_w - 6.0 * s && p.y >= hdr_y + 19.0 * s && p.y <= hdr_y + 44.0 * s).unwrap_or(false) {
                    self.prod_picker_cat = if act_nav { 0 } else { 5 };
                    ui_hit = true;
                }

                // Область прокрутки активных линий производства слева
                let vp_x = dx + 5.0 * s;
                let vp_y = hdr_y + 52.0 * s;
                let vp_w = dw - 14.0 * s;
                let vp_h = (dy + dh - 6.0 * s) - vp_y;
                let q_len = self.sim.countries[self.player].naval_queue.len();
                let card_h = 74.0 * s;
                let total_cards = 4 + 1 + q_len; // 4 воен. линии + конвой + все корабли
                let content_h = total_cards as f32 * (card_h + 4.0 * s);
                let max_sc = (content_h - vp_h).max(0.0);

                let mp_pr = Vec2::from(mouse_position());
                let in_left = mp_pr.x >= vp_x && mp_pr.x <= vp_x + vp_w + 8.0 * s && mp_pr.y >= vp_y && mp_pr.y <= vp_y + vp_h;
                if in_left {
                    let wy = mouse_wheel().1;
                    if wy.abs() > 0.01 {
                        self.prod_scroll = (self.prod_scroll - wy * 30.0 * s).clamp(0.0, max_sc);
                    }
                    if is_mouse_button_down(MouseButton::Left) {
                        let dy_px = mouse_delta_position().y * sh * 0.5;
                        if dy_px.abs() > 0.5 {
                            self.prod_scroll = (self.prod_scroll + dy_px).clamp(0.0, max_sc);
                        }
                    }
                }
                self.prod_scroll = self.prod_scroll.clamp(0.0, max_sc);

                let dpi_pr = screen_dpi_scale().max(1.0);
                {
                    let mut gl = unsafe { get_internal_gl() };
                    gl.flush();
                    gl.quad_gl.scissor(Some((
                        (vp_x * dpi_pr).round() as i32,
                        (vp_y * dpi_pr).round() as i32,
                        (vp_w * dpi_pr).round().max(1.0) as i32,
                        (vp_h * dpi_pr).round().max(1.0) as i32,
                    )));
                }

                // 4 военные линии (оливковые карточки как на скриншотах HoI4!)
                let c = &self.sim.countries[self.player];
                let model_names: [[&str; 4]; 4] = [
                    ["Винтовки обр. 1891", "Винтовки 1910", "Винтовки 1915", "Пулемёты 1918"],
                    ["Бронз. пушки 1898", "Полев. арт. 1910", "Гаубицы 1915", "Тяж. орудия 1918"],
                    ["Базовый обоз", "Инж. набор 1912", "Радио и госпиталь", "Полн. поддержка"],
                    ["Этажерка 1909", "Биплан 1912", "Истребитель 1915", "Бомбер 1917"],
                ];
                let rows: [(u8, &str, u32, f32, f32, f32, &str); 4] = [
                    (0, model_names[0][self.prod_selected_model[0].min(3) as usize], c.line_rifles, c.eff_rifles, c.line_rifles as f32 * 4.5 * c.eff_rifles, c.rifles, "Пехотное снаряжение"),
                    (1, model_names[1][self.prod_selected_model[1].min(3) as usize], c.line_artillery, c.eff_artillery, c.line_artillery as f32 * 0.85 * c.eff_artillery, c.artillery, "Артиллерия"),
                    (2, model_names[2][self.prod_selected_model[2].min(3) as usize], c.line_support, c.eff_support, c.line_support as f32 * 1.4 * c.eff_support, c.support, "Доп. оснащение"),
                    (3, model_names[3][self.prod_selected_model[3].min(3) as usize], c.line_planes, c.eff_planes, c.line_planes as f32 * 0.45 * c.eff_planes, c.planes, "Авиация"),
                ];

                let mut adj_cmd: Option<(u8, i32)> = None;
                for (idx, (line_id, mname, assigned, eff, daily, stock, sub_cat)) in rows.iter().enumerate() {
                    let ry = vp_y + idx as f32 * (card_h + 4.0 * s) - self.prod_scroll;
                    // Верхняя чёрно-бронзовая плашка карточки
                    draw_rectangle(vp_x, ry, vp_w, 21.0 * s, Color::from_rgba(24, 24, 20, 252));
                    draw_rectangle(vp_x, ry + 21.0 * s, vp_w, card_h - 21.0 * s, Color::from_rgba(52, 62, 32, 248));
                    draw_rectangle_lines(vp_x, ry, vp_w, card_h, 1.1 * s, Color::from_rgba(116, 108, 72, 235));

                    draw_txt(mname, vp_x + 8.0 * s, ry + 14.5 * s, 10.6 * s, Color::from_rgba(244, 238, 216, 255), font);
                    // Компактная полоса эффективности в шапке
                    let ex = vp_x + 152.0 * s;
                    draw_rectangle(ex, ry + 5.5 * s, 82.0 * s, 10.0 * s, Color::from_rgba(12, 14, 12, 255));
                    let eff_col = if *eff >= 0.75 { Color::from_rgba(88, 198, 86, 255) } else { Color::from_rgba(216, 168, 52, 255) };
                    draw_rectangle(ex, ry + 5.5 * s, 82.0 * s * eff.clamp(0.0, 1.0), 10.0 * s, eff_col);
                    draw_txt_centered(&format!("{:.0}%", eff * 100.0), ex + 41.0 * s, ry + 13.5 * s, 7.6 * s, WHITE, font);

                    // Кнопки - / count / + прямо в шапке карточки (как на скриншоте HoI4!)
                    // Кнопки - / count / + и красный крестик X (удалить линию, как в HoI4!)
                    if ui_button(vp_x + vp_w - 130.0 * s, ry + 2.5 * s, 20.0 * s, 16.0 * s, "-", false, s, tap, font) {
                        adj_cmd = Some((*line_id, -1));
                        ui_hit = true;
                    }
                    draw_txt_centered(&format!("{}", assigned), vp_x + vp_w - 98.0 * s, ry + 14.5 * s, 10.6 * s, WHITE, font);
                    if ui_button(vp_x + vp_w - 86.0 * s, ry + 2.5 * s, 20.0 * s, 16.0 * s, "+", false, s, tap, font) {
                        adj_cmd = Some((*line_id, 1));
                        ui_hit = true;
                    }
                    if ui_button(vp_x + vp_w - 62.0 * s, ry + 2.5 * s, 24.0 * s, 16.0 * s, "+5", false, s, tap, font) {
                        adj_cmd = Some((*line_id, 5));
                        ui_hit = true;
                    }
                    let rx_del = vp_x + vp_w - 32.0 * s;
                    draw_rectangle(rx_del, ry + 2.5 * s, 24.0 * s, 16.0 * s, Color::from_rgba(118, 34, 34, 248));
                    draw_rectangle_lines(rx_del, ry + 2.5 * s, 24.0 * s, 16.0 * s, 1.0 * s, Color::from_rgba(222, 86, 82, 240));
                    draw_txt_centered("X", rx_del + 12.0 * s, ry + 14.0 * s, 9.8 * s, WHITE, font);
                    if tap.map(|p| p.x >= rx_del && p.x <= rx_del + 24.0 * s && p.y >= ry + 2.5 * s && p.y <= ry + 18.5 * s).unwrap_or(false) {
                        adj_cmd = Some((*line_id, -(*assigned as i32)));
                        ui_hit = true;
                    }

                    // Тело карточки: зелёная плашка X.XX/день + крупная иконка + склад
                    draw_txt(sub_cat, vp_x + 8.0 * s, ry + 32.0 * s, 8.0 * s, Color::from_rgba(218, 224, 198, 235), font);
                    draw_rectangle(vp_x + 114.0 * s, ry + 22.0 * s, 68.0 * s, 14.0 * s, Color::from_rgba(52, 148, 56, 250));
                    draw_txt_centered(&format!("{:.2}/д", daily), vp_x + 148.0 * s, ry + 32.0 * s, 8.4 * s, WHITE, font);
                    draw_equip_icon(*line_id, vp_x + 48.0 * s, ry + 51.0 * s, 30.0 * s);
                    draw_txt(&format!("Склад: {:.0}", stock), vp_x + 118.0 * s, ry + 64.0 * s, 8.8 * s, Color::from_rgba(248, 212, 92, 255), font);

                    // Сетка слотов военных заводов (2×5, как в HoI4!)
                    let shown_slots = (*assigned).min(10);
                    let gx0 = vp_x + 194.0 * s;
                    for slot in 0..10u32 {
                        let sx = gx0 + (slot % 5) as f32 * 26.0 * s;
                        let sy = ry + 25.0 * s + (slot / 5) as f32 * 23.0 * s;
                        let is_on = slot < shown_slots;
                        draw_rectangle(sx, sy, 23.0 * s, 20.0 * s, if is_on { Color::from_rgba(44, 72, 34, 252) } else { Color::from_rgba(22, 24, 20, 245) });
                        draw_rectangle_lines(sx, sy, 23.0 * s, 20.0 * s, 0.9 * s, if is_on { Color::from_rgba(116, 212, 92, 230) } else { Color::from_rgba(74, 76, 58, 200) });
                        if is_on {
                            draw_build_icon(BuildKind::MilFactory, sx + 11.5 * s, sy + 10.0 * s, 14.0 * s);
                        }
                    }

                    // Справа: иконка стали/ресурса
                    draw_circle(vp_x + vp_w - 22.0 * s, ry + 48.0 * s, 5.0 * s, Color::from_rgba(136, 186, 228, 245));
                    draw_txt(&format!("{}", (*assigned).max(1)), vp_x + vp_w - 14.0 * s, ry + 51.5 * s, 8.6 * s, WHITE, font);
                }
                if let Some((lid, dlt)) = adj_cmd {
                    self.sim.adjust_prod_line(self.player, lid, dlt);
                }

                // Карточка «⚓ Конвой» (красный крестик X вместо ВКЛ/ВЫКЛ — как у кораблей!)
                let conv_on = self.sim.countries[self.player].convoy_prod_on;
                let my_conv = self.sim.countries[self.player].convoys;
                if conv_on {
                    let cy_conv = vp_y + 4.0 * (card_h + 4.0 * s) - self.prod_scroll;
                    draw_rectangle(vp_x, cy_conv, vp_w, 21.0 * s, Color::from_rgba(20, 26, 34, 252));
                    draw_rectangle(vp_x, cy_conv + 21.0 * s, vp_w, card_h - 21.0 * s, Color::from_rgba(28, 44, 58, 248));
                    draw_rectangle_lines(vp_x, cy_conv, vp_w, card_h, 1.1 * s, Color::from_rgba(86, 168, 198, 235));
                    draw_txt("⚓ Конвой (транспорт)", vp_x + 8.0 * s, cy_conv + 14.5 * s, 10.6 * s, Color::from_rgba(164, 232, 248, 255), font);
                    let cx_del = vp_x + vp_w - 32.0 * s;
                    draw_rectangle(cx_del, cy_conv + 2.5 * s, 24.0 * s, 16.0 * s, Color::from_rgba(118, 34, 34, 248));
                    draw_rectangle_lines(cx_del, cy_conv + 2.5 * s, 24.0 * s, 16.0 * s, 1.0 * s, Color::from_rgba(222, 86, 82, 240));
                    draw_txt_centered("X", cx_del + 12.0 * s, cy_conv + 14.0 * s, 9.8 * s, WHITE, font);
                    if tap.map(|p| p.x >= cx_del && p.x <= cx_del + 24.0 * s && p.y >= cy_conv + 2.5 * s && p.y <= cy_conv + 18.5 * s).unwrap_or(false) {
                        self.sim.toggle_convoy_prod(self.player);
                        ui_hit = true;
                    }
                    draw_txt(&format!("В наличии: {} шт.", my_conv), vp_x + 10.0 * s, cy_conv + 42.0 * s, 10.4 * s, WHITE, font);
                    draw_txt(if docks_f > 0 { "+0.55/д на каждую верфь" } else { "Постройте верфь у моря" }, vp_x + 10.0 * s, cy_conv + 60.0 * s, 8.8 * s, Color::from_rgba(146, 224, 238, 240), font);
                    for slot in 0..docks_f.min(5) {
                        let sx = vp_x + 194.0 * s + slot as f32 * 26.0 * s;
                        draw_rectangle(sx, cy_conv + 32.0 * s, 23.0 * s, 22.0 * s, Color::from_rgba(38, 96, 128, 250));
                        draw_rectangle_lines(sx, cy_conv + 32.0 * s, 23.0 * s, 22.0 * s, 0.9 * s, Color::from_rgba(108, 206, 232, 235));
                        draw_txt_centered("⚓", sx + 11.5 * s, cy_conv + 47.0 * s, 10.0 * s, WHITE, font);
                    }
                }

                // Все корабли в очереди верфей (как Elli Class / Suffren Class на скриншоте HoI4!)
                let q_snap: Vec<(usize, String, u32, f32, f32)> = self.sim.countries[self.player]
                    .naval_queue
                    .iter()
                    .enumerate()
                    .map(|(qi, o)| {
                        let nm = self.sim.countries[self.player]
                            .ship_templates
                            .get(o.template_idx)
                            .map(|t| t.name.clone())
                            .unwrap_or_else(|| o.kind.label().to_string());
                        (qi, nm, o.count, o.progress, o.cost)
                    })
                    .collect();
                let mut cancel_nav: Option<usize> = None;
                for (qi, nm, cnt, prog, cost) in q_snap {
                    let sy = vp_y + (if conv_on { 5 } else { 4 } + qi) as f32 * (card_h + 4.0 * s) - self.prod_scroll;
                    let pct = (prog / cost * 100.0).clamp(0.0, 100.0);
                    draw_rectangle(vp_x, sy, vp_w, 21.0 * s, Color::from_rgba(20, 26, 34, 252));
                    draw_rectangle(vp_x, sy + 21.0 * s, vp_w, card_h - 21.0 * s, Color::from_rgba(32, 46, 62, 248));
                    draw_rectangle_lines(vp_x, sy, vp_w, card_h, 1.1 * s, Color::from_rgba(92, 148, 178, 235));
                    draw_txt(&format!("{} x{}", short_name(&nm, 20), cnt), vp_x + 8.0 * s, sy + 14.5 * s, 10.6 * s, WHITE, font);
                    if ui_button(vp_x + vp_w - 30.0 * s, sy + 2.5 * s, 24.0 * s, 16.0 * s, "X", false, s, tap, font) {
                        cancel_nav = Some(qi);
                        ui_hit = true;
                    }
                    draw_txt(&format!("Постройка: {:.0}%", pct), vp_x + 12.0 * s, sy + 42.0 * s, 10.0 * s, Color::from_rgba(140, 232, 242, 255), font);
                    draw_rectangle(vp_x + 12.0 * s, sy + 50.0 * s, vp_w - 28.0 * s, 12.0 * s, Color::from_rgba(16, 22, 30, 255));
                    draw_rectangle(vp_x + 12.0 * s, sy + 50.0 * s, (vp_w - 28.0 * s) * (pct / 100.0), 12.0 * s, Color::from_rgba(52, 204, 196, 255));
                }
                if let Some(qi) = cancel_nav {
                    self.sim.cancel_ship(self.player, qi);
                }

                {
                    let mut gl = unsafe { get_internal_gl() };
                    gl.flush();
                    gl.quad_gl.scissor(None);
                }
                if max_sc > 1.0 {
                    let sb_x = dx + dw - 6.0 * s;
                    draw_rectangle(sb_x, vp_y, 3.5 * s, vp_h, Color::from_rgba(28, 30, 26, 220));
                    let th = (vp_h * (vp_h / content_h)).clamp(24.0 * s, vp_h);
                    let ty = vp_y + (self.prod_scroll / max_sc) * (vp_h - th);
                    draw_rectangle(sb_x, ty, 3.5 * s, th, GOLD);
                }

                // ===== ПРАВАЯ БОКОВАЯ ПАНЕЛЬ КАТАЛОГА (ТОЧНО КАК НА СКРИНШОТАХ HoI4!) =====
                if self.prod_picker_cat > 0 {
                    let rx = dx + dw + 6.0 * s;
                    let rw = (sw - rx - 8.0 * s).clamp(240.0 * s, 360.0 * s);
                    let rh = dh;
                    draw_rectangle(rx + 3.0 * s, dy + 4.0 * s, rw, rh, Color::from_rgba(0, 0, 0, 155));
                    draw_rectangle(rx, dy, rw, rh, Color::from_rgba(16, 18, 16, 252));
                    draw_rectangle(rx, dy, rw, 28.0 * s, Color::from_rgba(28, 30, 24, 252));
                    draw_rectangle_lines(rx, dy, rw, rh, 1.6 * s, Color::from_rgba(148, 126, 76, 240));

                    // Чекбокс «Показать устаревшее об...» + закрыть
                    if ui_button(rx + 8.0 * s, dy + 4.0 * s, rw - 44.0 * s, 20.0 * s, if self.prod_show_outdated { "☑ Показать устаревшее об." } else { "☐ Показать устаревшее об." }, self.prod_show_outdated, s, tap, font) {
                        self.prod_show_outdated = !self.prod_show_outdated;
                        ui_hit = true;
                    }
                    if ui_button(rx + rw - 30.0 * s, dy + 4.0 * s, 24.0 * s, 20.0 * s, "X", false, s, tap, font) {
                        self.prod_picker_cat = 0;
                        ui_hit = true;
                    }

                    let mut cy_cat = dy + 34.0 * s;
                    if self.prod_picker_cat == 5 {
                        // Каталог кораблей и конвоев (⚓)
                        let conv_on2 = self.sim.countries[self.player].convoy_prod_on;
                        draw_rectangle(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, Color::from_rgba(32, 48, 62, 248));
                        draw_rectangle_lines(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, 1.1 * s, Color::from_rgba(96, 188, 214, 235));
                        draw_txt("⚓ Конвой (транспорт)", rx + 14.0 * s, cy_cat + 18.0 * s, 11.2 * s, Color::from_rgba(164, 236, 248, 255), font);
                        draw_txt("Торговый флот · +0.55/д на верфь", rx + 14.0 * s, cy_cat + 34.0 * s, 8.6 * s, LIGHTGRAY, font);
                        if ui_button(rx + rw - 92.0 * s, cy_cat + 14.0 * s, 78.0 * s, 26.0 * s, if conv_on2 { "В ОЧЕР." } else { "+ В ОЧЕР." }, conv_on2, s, tap, font) {
                            if !conv_on2 {
                                self.sim.countries[self.player].convoy_prod_on = true;
                            }
                            ui_hit = true;
                        }
                        cy_cat += 60.0 * s;

                        let templates: Vec<(usize, String, f32, bool)> = self.sim.countries[self.player]
                            .ship_templates
                            .iter()
                            .enumerate()
                            .map(|(i, t)| (i, t.name.clone(), t.cost, i == 0 && self.sim.countries[self.player].ship_templates.len() > 2))
                            .collect();
                        for (ti, tname, tcost, is_old) in templates {
                            if is_old && !self.prod_show_outdated { continue; }
                            let bg = if is_old { Color::from_rgba(92, 86, 44, 244) } else { Color::from_rgba(44, 58, 34, 248) };
                            draw_rectangle(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, bg);
                            draw_rectangle_lines(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, 1.0 * s, Color::from_rgba(148, 138, 92, 225));
                            draw_txt(&format!("{}{}", short_name(&tname, 22), if is_old { " [УСТАР.]" } else { "" }), rx + 14.0 * s, cy_cat + 18.0 * s, 11.0 * s, WHITE, font);
                            draw_txt(&format!("Стоимость: {:.0} произв.", tcost), rx + 14.0 * s, cy_cat + 36.0 * s, 8.8 * s, Color::from_rgba(220, 224, 198, 235), font);
                            if ui_button(rx + rw - 92.0 * s, cy_cat + 14.0 * s, 78.0 * s, 26.0 * s, "+ В ОЧЕР.", false, s, tap, font) {
                                self.sim.queue_ship_template(self.player, ti);
                                ui_hit = true;
                            }
                            cy_cat += 60.0 * s;
                            if cy_cat + 54.0 * s > dy + rh - 6.0 * s { break; }
                        }
                    } else {
                        // Каталог пехоты/артиллерии/поддержки/авиации (оливковые + жёлтые устаревшие карточки HoI4!)
                        let items: Vec<(usize, u8, &str, &str, &str, bool)> = if self.prod_picker_cat == 4 {
                            vec![
                                (3, 0, "Этажерка 1909", "Ранний разведчик", "14.7", true),
                                (3, 1, "Биплан 1912", "Базовый корпус", "18.0", false),
                                (3, 2, "Истребитель 1915", "Превосходство в небе", "23.5", false),
                                (3, 3, "Бомбардировщик 1917", "Удар по войскам", "38.0", false),
                            ]
                        } else if self.prod_picker_cat == 2 {
                            vec![
                                (1, 0, "Бронзовые пушки 1898", "Дешёвая артиллерия", "2.50", true),
                                (1, 1, "Полевая арт. 1910", "Стандартная пушка", "3.50", false),
                                (1, 2, "Гаубицы 1915", "Усиленная софт-атака", "4.12", false),
                                (2, 0, "Базовый обоз и связь", "Доп. оснащение", "3.00", true),
                                (2, 1, "Инж. набор 1912", "Бонус к окапыванию", "4.00", false),
                                (2, 2, "Радио и госпиталь", "Снижение потерь", "5.00", false),
                            ]
                        } else {
                            vec![
                                (0, 0, "Винтовки обр. 1891", "Базовое пехотное (дёшево)", "0.43", true),
                                (0, 1, "Винтовки 1910", "Пехотное снаряжение I", "0.50", false),
                                (0, 2, "Винтовки 1915", "Пехотное снаряжение II", "0.60", false),
                                (0, 3, "Пулемёты / ПП 1918", "Пехотное снаряжение III", "0.74", false),
                            ]
                        };
                        for (li, mi, mname, msub, mcost, is_old) in items {
                            if is_old && !self.prod_show_outdated { continue; }
                            let is_cur = self.prod_selected_model[li] == mi;
                            let bg = if is_old {
                                Color::from_rgba(94, 88, 44, 246)
                            } else {
                                Color::from_rgba(48, 62, 32, 250)
                            };
                            draw_rectangle(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, bg);
                            draw_rectangle_lines(rx + 6.0 * s, cy_cat, rw - 12.0 * s, 54.0 * s, if is_cur { 1.8 * s } else { 1.0 * s }, if is_cur { GOLD } else { Color::from_rgba(148, 138, 92, 225) });
                            draw_equip_icon(li as u8, rx + 30.0 * s, cy_cat + 30.0 * s, 26.0 * s);
                            draw_txt(&format!("{}{}", mname, if is_old { " [УСТАР.]" } else { "" }), rx + 54.0 * s, cy_cat + 17.0 * s, 10.6 * s, WHITE, font);
                            draw_txt(msub, rx + 54.0 * s, cy_cat + 31.0 * s, 8.2 * s, Color::from_rgba(220, 224, 198, 235), font);
                            draw_txt(&format!("Стоим. {}", mcost), rx + 54.0 * s, cy_cat + 45.0 * s, 8.6 * s, Color::from_rgba(146, 238, 128, 255), font);
                            if ui_button(rx + rw - 88.0 * s, cy_cat + 14.0 * s, 74.0 * s, 26.0 * s, if is_cur { "ВЫБРАНО" } else { "ВЫБРАТЬ" }, is_cur, s, tap, font) {
                                self.prod_selected_model[li] = mi;
                                ui_hit = true;
                            }
                            cy_cat += 59.0 * s;
                            if cy_cat + 54.0 * s > dy + rh - 6.0 * s { break; }
                        }
                    }

                    if tap.map(|p| p.x >= rx && p.x <= rx + rw && p.y >= dy && p.y <= dy + rh).unwrap_or(false) {
                        ui_hit = true;
                    }
                }
            }
            // ===== ВКЛАДКА 3: АРМИЯ И КОНСТРУКТОР ШАБЛОНОВ HoI4 (КАСКИ, ПОЛКИ, ШИРИНА ФРОНТА) =====
            else if self.active_tab == 3 && self.sim.peace_conf.is_none() {
                let dx = 10.0 * s;
                let dy = 84.0 * s;
                let dw = if self.army_subtab == 0 && self.editing_tpl { 548.0 * s } else { 434.0 * s };
                let dh = 406.0 * s;
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(18, 22, 28, 246));
                draw_rectangle_lines(dx, dy, dw, dh, 1.5 * s, GOLD);

                let axp = self.sim.countries[self.player].army_xp;
                let (occ_cnt, occ_res, occ_comp, occ_gar) = self.sim.country_occupation_stats(self.player);
                draw_txt("АРМИЯ И ОККУПАЦИЯ", dx + 10.0 * s, dy + 19.0 * s, 14.2 * s, GOLD, font);
                if ui_button(
                    dx + 162.0 * s,
                    dy + 4.0 * s,
                    90.0 * s,
                    22.0 * s,
                    "ДИВИЗИИ",
                    self.army_subtab == 0,
                    s,
                    tap,
                    font,
                ) {
                    self.army_subtab = 0;
                    ui_hit = true;
                }
                let occ_btn_lbl = if occ_cnt > 0 {
                    format!("ГАРНИЗОН ({})", occ_cnt)
                } else {
                    "ГАРНИЗОН".to_string()
                };
                if ui_button(
                    dx + 256.0 * s,
                    dy + 4.0 * s,
                    108.0 * s,
                    22.0 * s,
                    &occ_btn_lbl,
                    self.army_subtab == 1,
                    s,
                    tap,
                    font,
                ) {
                    self.army_subtab = 1;
                    self.editing_tpl = false;
                    ui_hit = true;
                }
                if dw > 460.0 * s {
                    draw_txt(
                        &format!("Опыт: {:.1}", axp),
                        dx + dw - 118.0 * s,
                        dy + 19.0 * s,
                        12.5 * s,
                        Color::from_rgba(120, 235, 145, 255),
                        font,
                    );
                }
                if ui_button(dx + dw - 34.0 * s, dy + 4.0 * s, 28.0 * s, 22.0 * s, " X", false, s, tap, font) {
                    self.active_tab = 0;
                    self.editing_tpl = false;
                    ui_hit = true;
                }

                if self.army_subtab == 1 {
                    // ===== ОККУПИРОВАННЫЕ ТЕРРИТОРИИ, СОПРОТИВЛЕНИЕ, ПОДЧИНЕНИЕ И ГАРНИЗОН =====
                    let cur_law = self.sim.countries[self.player].occupation_law;
                    draw_txt("ЗАКОН ОККУПАЦИИ (ГАРНИЗОНЫ HoI4)", dx + 10.0 * s, dy + 42.0 * s, 12.0 * s, GOLD, font);
                    let laws = OccupationLaw::all();
                    for (li, law) in laws.iter().enumerate() {
                        let col_i = li % 3;
                        let row_i = li / 3;
                        let lx = dx + 8.0 * s + col_i as f32 * 140.0 * s;
                        let ly = dy + 48.0 * s + row_i as f32 * 28.0 * s;
                        if ui_button(lx, ly, 136.0 * s, 24.0 * s, law.label(), cur_law == *law, s, tap, font) {
                            self.sim.set_occupation_law(self.player, *law);
                            ui_hit = true;
                        }
                    }
                    draw_txt(
                        &format!(
                            "Закон: {} | Гарн: x{:.2} | Подавл: -{:.0}% | Подч: +{:.2}/д",
                            cur_law.label(),
                            cur_law.garrison_mult(),
                            cur_law.resistance_reduction(),
                            cur_law.compliance_gain()
                        ),
                        dx + 10.0 * s,
                        dy + 118.0 * s,
                        11.0 * s,
                        Color::from_rgba(130, 225, 245, 255),
                        font,
                    );
                    draw_line(dx + 8.0 * s, dy + 126.0 * s, dx + dw - 8.0 * s, dy + 126.0 * s, 1.0 * s, DARKGRAY);
                    draw_txt(
                        &format!(
                            "Ненац. регионов: {} | Ср. сопр: {:.0}% | Ср. подч: {:.0}% | Гарн: {:.0}%",
                            occ_cnt,
                            occ_res,
                            occ_comp,
                            occ_gar * 100.0
                        ),
                        dx + 10.0 * s,
                        dy + 142.0 * s,
                        11.5 * s,
                        if occ_res >= 40.0 { ORANGE } else { WHITE },
                        font,
                    );

                    let mut occ_list: Vec<(usize, String, f32, f32, f32)> = self
                        .sim
                        .provinces
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.owner == self.player && !p.is_core(self.player))
                        .map(|(pid, p)| (pid, short_name(p.name, 18), p.resistance, p.compliance, p.garrison_fill))
                        .collect();
                    occ_list.sort_by(|a, b| {
                        let a_ready = a.3 >= 80.0 && a.2 <= 20.0;
                        let b_ready = b.3 >= 80.0 && b.2 <= 20.0;
                        b_ready
                            .cmp(&a_ready)
                            .then_with(|| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal))
                    });

                    if occ_list.is_empty() {
                        draw_txt("Все ваши регионы являются национальными территориями.", dx + 10.0 * s, dy + 174.0 * s, 12.0 * s, Color::from_rgba(120, 235, 145, 255), font);
                        draw_txt("После захвата чужих регионов здесь появятся их гарнизоны,", dx + 10.0 * s, dy + 194.0 * s, 11.4 * s, LIGHTGRAY, font);
                        draw_txt("уровень сопротивления и шкала подчинения.", dx + 10.0 * s, dy + 210.0 * s, 11.4 * s, LIGHTGRAY, font);
                    } else {
                        let mut integ_pid: Option<usize> = None;
                        for (row_i, (pid, pname, res, comp, gfill)) in occ_list.iter().take(4).enumerate() {
                            let ry = dy + 152.0 * s + row_i as f32 * 54.0 * s;
                            draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 49.0 * s, Color::from_rgba(26, 32, 42, 238));
                            draw_rectangle_lines(dx + 8.0 * s, ry, dw - 16.0 * s, 49.0 * s, 1.0 * s, Color::from_rgba(78, 86, 100, 255));
                            draw_txt(pname, dx + 14.0 * s, ry + 15.0 * s, 12.0 * s, WHITE, font);
                            draw_txt(
                                &format!("Гарн: {:.0}%", gfill * 100.0),
                                dx + 210.0 * s,
                                ry + 15.0 * s,
                                11.2 * s,
                                if *gfill >= 0.85 { Color::from_rgba(120, 235, 145, 255) } else { ORANGE },
                                font,
                            );

                            // Полосы сопротивления (красная) и подчинения (голубая)
                            draw_txt(&format!("Сопр: {:.0}%", res), dx + 14.0 * s, ry + 31.0 * s, 10.5 * s, Color::from_rgba(245, 120, 110, 255), font);
                            draw_rectangle(dx + 84.0 * s, ry + 23.0 * s, 110.0 * s, 8.0 * s, Color::from_rgba(40, 44, 52, 255));
                            draw_rectangle(dx + 84.0 * s, ry + 23.0 * s, 110.0 * s * (res / 100.0).clamp(0.0, 1.0), 8.0 * s, Color::from_rgba(225, 72, 68, 255));

                            draw_txt(&format!("Подч: {:.0}%", comp), dx + 14.0 * s, ry + 44.0 * s, 10.5 * s, Color::from_rgba(105, 220, 245, 255), font);
                            draw_rectangle(dx + 84.0 * s, ry + 36.0 * s, 110.0 * s, 8.0 * s, Color::from_rgba(40, 44, 52, 255));
                            draw_rectangle(dx + 84.0 * s, ry + 36.0 * s, 110.0 * s * (comp / 100.0).clamp(0.0, 1.0), 8.0 * s, Color::from_rgba(68, 200, 238, 255));

                            let can_core = *comp >= 80.0 && *res <= 20.0;
                            if ui_button(
                                dx + 292.0 * s,
                                ry + 10.0 * s,
                                126.0 * s,
                                28.0 * s,
                                if can_core { "НАЦИОН. (50 ПВ)" } else { "НУЖНО 80% ПОДЧ." },
                                can_core,
                                s,
                                tap,
                                font,
                            ) {
                                integ_pid = Some(*pid);
                                ui_hit = true;
                            }
                        }
                        if let Some(ipid) = integ_pid {
                            self.sim.integrate_province(self.player, ipid);
                        }
                    }
                } else {
                // Полоса выбора шаблонов + кнопка "+ НОВЫЙ (10)"
                let tpl_count = self.sim.countries[self.player].templates.len();
                if self.selected_tpl >= tpl_count {
                    self.selected_tpl = 0;
                }
                let tab_w = ((dw - 96.0 * s) / tpl_count.max(1) as f32).min(126.0 * s);
                for ti in 0..tpl_count {
                    let tname = short_name(&self.sim.countries[self.player].templates[ti].name, 12);
                    let bx = dx + 8.0 * s + ti as f32 * (tab_w + 4.0 * s);
                    if ui_button(bx, dy + 28.0 * s, tab_w, 25.0 * s, &tname, self.selected_tpl == ti, s, tap, font) {
                        self.selected_tpl = ti;
                        ui_hit = true;
                    }
                }
                if ui_button(dx + dw - 84.0 * s, dy + 28.0 * s, 76.0 * s, 25.0 * s, "+ НОВЫЙ", false, s, tap, font) {
                    if let Some(new_i) = self.sim.create_new_template(self.player) {
                        self.selected_tpl = new_i;
                        self.editing_tpl = true;
                    }
                    ui_hit = true;
                }

                if self.editing_tpl {
                    // ===== ПОЛНЫЙ РЕДАКТОР ШАБЛОНА HoI4 (СЕТКА 4x4 + ПОДДЕРЖКА + ХАРАКТЕРИСТИКИ) =====
                    let palette: [(DesignerBrush, &str); 9] = [
                        (DesignerBrush::Bat(BattalionKind::Infantry), "Каска"),
                        (DesignerBrush::Bat(BattalionKind::Cavalry), "Кав."),
                        (DesignerBrush::Bat(BattalionKind::Artillery), "Пушка"),
                        (DesignerBrush::Bat(BattalionKind::ArmoredCar), "Броня"),
                        (DesignerBrush::Sup(SupportKind::Engineers), "Сап."),
                        (DesignerBrush::Sup(SupportKind::Recon), "Разв."),
                        (DesignerBrush::Sup(SupportKind::FieldHospital), "Госп."),
                        (DesignerBrush::Sup(SupportKind::Logistics), "Снаб."),
                        (DesignerBrush::Erase, "Убрать"),
                    ];
                    let pw = (dw - 16.0 * s) / 9.0;
                    for (pi, (br, blbl)) in palette.iter().enumerate() {
                        let bx = dx + 8.0 * s + pi as f32 * pw;
                        let by = dy + 58.0 * s;
                        let bw = pw - 2.5 * s;
                        let bh = 38.0 * s;
                        let is_sel = self.designer_brush == *br;
                        let clicked = tap
                            .map(|p| p.x >= bx && p.x <= bx + bw && p.y >= by && p.y <= by + bh)
                            .unwrap_or(false);
                        let bg = if is_sel {
                            Color::from_rgba(68, 92, 62, 250)
                        } else {
                            Color::from_rgba(30, 36, 46, 245)
                        };
                        draw_rectangle(bx, by, bw, bh, bg);
                        draw_rectangle_lines(bx, by, bw, bh, if is_sel { 1.8 * s } else { 1.0 * s }, if is_sel { GOLD } else { GRAY });
                        match *br {
                            DesignerBrush::Bat(bk) => draw_bat_icon(bk, bx + bw * 0.5, by + 14.0 * s, 17.0 * s),
                            DesignerBrush::Sup(sk) => draw_sup_icon(sk, bx + bw * 0.5, by + 14.0 * s, 17.0 * s),
                            DesignerBrush::Erase => {
                                draw_txt(" X", bx + bw * 0.28, by + 18.0 * s, 14.0 * s, RED, font);
                            }
                        }
                        draw_txt(blbl, bx + 5.0 * s, by + 34.0 * s, 10.0 * s, WHITE, font);
                        if clicked {
                            self.designer_brush = *br;
                            ui_hit = true;
                        }
                    }

                    // Левая колонка: 4 слота рот поддержки
                    let tpl_snap = self.sim.countries[self.player].templates[self.selected_tpl].clone();
                    draw_txt("ПОДД.", dx + 14.0 * s, dy + 111.0 * s, 10.5 * s, GOLD, font);
                    let mut sup_click: Option<usize> = None;
                    for si in 0..4usize {
                        let sx = dx + 10.0 * s;
                        let sy = dy + 116.0 * s + si as f32 * 48.0 * s;
                        let sw_box = 54.0 * s;
                        let sh_box = 44.0 * s;
                        let clicked = tap
                            .map(|p| p.x >= sx && p.x <= sx + sw_box && p.y >= sy && p.y <= sy + sh_box)
                            .unwrap_or(false);
                        draw_rectangle(sx, sy, sw_box, sh_box, Color::from_rgba(26, 34, 44, 240));
                        draw_rectangle_lines(sx, sy, sw_box, sh_box, 1.1 * s, Color::from_rgba(92, 132, 168, 255));
                        if let Some(sk) = tpl_snap.support[si] {
                            draw_sup_icon(sk, sx + sw_box * 0.5, sy + 17.0 * s, 19.0 * s);
                            draw_txt(sk.short_label(), sx + 12.0 * s, sy + 39.0 * s, 10.0 * s, WHITE, font);
                        } else {
                            draw_txt("+", sx + 21.0 * s, sy + 27.0 * s, 16.0 * s, GRAY, font);
                        }
                        if clicked {
                            sup_click = Some(si);
                            ui_hit = true;
                        }
                    }

                    // Центральная сетка 4x4: боевые полки
                    draw_txt("БОЕВЫЕ БАТАЛЬОНЫ (4x4) — НАЖМИТЕ НА ЯЧЕЙКУ", dx + 74.0 * s, dy + 111.0 * s, 10.5 * s, GOLD, font);
                    let mut grid_click: Option<usize> = None;
                    for gi in 0..16usize {
                        let col_i = gi % 4;
                        let row_i = gi / 4;
                        let gx = dx + 74.0 * s + col_i as f32 * 64.0 * s;
                        let gy = dy + 116.0 * s + row_i as f32 * 48.0 * s;
                        let gw_box = 60.0 * s;
                        let gh_box = 44.0 * s;
                        let clicked = tap
                            .map(|p| p.x >= gx && p.x <= gx + gw_box && p.y >= gy && p.y <= gy + gh_box)
                            .unwrap_or(false);
                        let filled = tpl_snap.grid[gi].is_some();
                        draw_rectangle(
                            gx,
                            gy,
                            gw_box,
                            gh_box,
                            if filled { Color::from_rgba(32, 42, 36, 245) } else { Color::from_rgba(24, 28, 36, 220) },
                        );
                        draw_rectangle_lines(
                            gx,
                            gy,
                            gw_box,
                            gh_box,
                            1.1 * s,
                            if filled { Color::from_rgba(120, 175, 115, 255) } else { Color::from_rgba(65, 72, 85, 255) },
                        );
                        if let Some(bk) = tpl_snap.grid[gi] {
                            draw_bat_icon(bk, gx + gw_box * 0.5, gy + 16.0 * s, 21.0 * s);
                            draw_txt(
                                &format!("{} ш.{}", bk.short_label(), bk.width()),
                                gx + 7.0 * s,
                                gy + 39.0 * s,
                                9.8 * s,
                                WHITE,
                                font,
                            );
                        } else {
                            draw_txt("+", gx + 24.0 * s, gy + 27.0 * s, 16.0 * s, DARKGRAY, font);
                        }
                        if clicked {
                            grid_click = Some(gi);
                            ui_hit = true;
                        }
                    }

                    if let Some(si) = sup_click {
                        match self.designer_brush {
                            DesignerBrush::Sup(sk) => {
                                self.sim.set_template_support_slot(self.player, self.selected_tpl, si, Some(sk));
                            }
                            DesignerBrush::Erase => {
                                self.sim.set_template_support_slot(self.player, self.selected_tpl, si, None);
                            }
                            DesignerBrush::Bat(_) => {
                                self.sim.push_log("Слева слоты рот поддержки (Сапёры, Разведка, Госпиталь, Снабжение)!".to_string());
                            }
                        }
                    }
                    if let Some(gi) = grid_click {
                        match self.designer_brush {
                            DesignerBrush::Bat(bk) => {
                                self.sim.set_template_grid_slot(self.player, self.selected_tpl, gi, Some(bk));
                            }
                            DesignerBrush::Erase => {
                                self.sim.set_template_grid_slot(self.player, self.selected_tpl, gi, None);
                            }
                            DesignerBrush::Sup(_) => {
                                self.sim.push_log("Роты поддержки ставятся в левую колонку!".to_string());
                            }
                        }
                    }

                    // Правая панель характеристик шаблона
                    let t_now = &self.sim.countries[self.player].templates[self.selected_tpl];
                    let sx0 = dx + 336.0 * s;
                    let sy0 = dy + 104.0 * s;
                    let sw0 = dw - 344.0 * s;
                    draw_rectangle(sx0, sy0, sw0, 204.0 * s, Color::from_rgba(24, 30, 40, 240));
                    draw_rectangle_lines(sx0, sy0, sw0, 204.0 * s, 1.0 * s, GRAY);

                    draw_txt(
                        &format!("Ширина фронта: {}", t_now.combat_width),
                        sx0 + 8.0 * s,
                        sy0 + 20.0 * s,
                        13.0 * s,
                        Color::from_rgba(95, 225, 245, 255),
                        font,
                    );
                    draw_txt(&format!("Организация: {:.0}", t_now.max_org), sx0 + 8.0 * s, sy0 + 40.0 * s, 12.0 * s, WHITE, font);
                    draw_txt(&format!("Мягк. атака: {:.1}", t_now.soft_attack), sx0 + 8.0 * s, sy0 + 58.0 * s, 12.0 * s, Color::from_rgba(245, 190, 95, 255), font);
                    draw_txt(&format!("Защита: {:.1}", t_now.defense), sx0 + 8.0 * s, sy0 + 76.0 * s, 12.0 * s, Color::from_rgba(130, 235, 150, 255), font);
                    draw_txt(&format!("Прорыв: {:.1}", t_now.breakthrough), sx0 + 8.0 * s, sy0 + 94.0 * s, 12.0 * s, LIGHTGRAY, font);
                    draw_txt(&format!("Скорость: {:.1} км/ч", t_now.speed), sx0 + 8.0 * s, sy0 + 112.0 * s, 12.0 * s, LIGHTGRAY, font);

                    draw_line(sx0 + 6.0 * s, sy0 + 122.0 * s, sx0 + sw0 - 6.0 * s, sy0 + 122.0 * s, 1.0 * s, DARKGRAY);
                    draw_txt(&format!("Люди: {:.1}к  |  Срок: {:.0}д", t_now.req_manpower, t_now.train_days), sx0 + 8.0 * s, sy0 + 138.0 * s, 11.2 * s, WHITE, font);
                    draw_txt(&format!("Винт.: {:.0}  Арт.: {:.0}", t_now.req_rifles, t_now.req_artillery), sx0 + 8.0 * s, sy0 + 155.0 * s, 11.2 * s, LIGHTGRAY, font);
                    draw_txt(&format!("Поддержка: {:.0}", t_now.req_support), sx0 + 8.0 * s, sy0 + 172.0 * s, 11.2 * s, LIGHTGRAY, font);
                    draw_txt("5 оп. за бат. / +2 за снятие", sx0 + 8.0 * s, sy0 + 194.0 * s, 10.2 * s, GOLD, font);

                    if ui_button(dx + 10.0 * s, dy + 318.0 * s, 150.0 * s, 44.0 * s, "ГОТОВО (СОХР.)", true, s, tap, font) {
                        self.editing_tpl = false;
                        ui_hit = true;
                    }
                    let deploy_target = self
                        .selected_prov
                        .filter(|&pid| self.sim.provinces[pid].owner == self.player)
                        .or_else(|| self.sim.provinces.iter().position(|p| p.owner == self.player));
                    let target_name = deploy_target
                        .map(|pid| short_name(self.sim.provinces[pid].name, 16))
                        .unwrap_or_else(|| "нет региона".to_string());
                    if ui_button(
                        dx + 168.0 * s,
                        dy + 318.0 * s,
                        dw - 178.0 * s,
                        44.0 * s,
                        &format!("ОБУЧИТЬ -> {}", target_name),
                        false,
                        s,
                        tap,
                        font,
                    ) {
                        if let Some(pid) = deploy_target {
                            self.sim.queue_division_training(self.player, self.selected_tpl, pid);
                        }
                        ui_hit = true;
                    }
                } else {
                    // Обычный вид вкладки Армия: обзор шаблона + кнопка ИЗМЕНИТЬ ШАБЛОН + очередь обучения
                    let t_now = &self.sim.countries[self.player].templates[self.selected_tpl];
                    draw_rectangle(dx + 8.0 * s, dy + 58.0 * s, dw - 16.0 * s, 146.0 * s, Color::from_rgba(26, 32, 42, 235));
                    draw_rectangle_lines(dx + 8.0 * s, dy + 58.0 * s, dw - 16.0 * s, 146.0 * s, 1.0 * s, GRAY);

                    draw_txt(
                        &format!("{}  |  Ширина фронта: {}", t_now.name, t_now.combat_width),
                        dx + 14.0 * s,
                        dy + 76.0 * s,
                        13.0 * s,
                        Color::from_rgba(95, 225, 245, 255),
                        font,
                    );
                    if ui_button(dx + dw - 156.0 * s, dy + 62.0 * s, 142.0 * s, 26.0 * s, "ИЗМЕНИТЬ ШАБЛОН", true, s, tap, font) {
                        self.editing_tpl = true;
                        ui_hit = true;
                    }

                    let mut preview_x = dx + 14.0 * s;
                    for slot in &t_now.grid {
                        if let Some(bk) = slot {
                            if preview_x <= dx + dw - 34.0 * s {
                                draw_bat_icon(*bk, preview_x + 9.0 * s, dy + 98.0 * s, 16.0 * s);
                                preview_x += 20.0 * s;
                            }
                        }
                    }

                    draw_txt(
                        &format!(
                            "Атака: {:.0}  |  Защита: {:.0}  |  Прорыв: {:.0}  |  Орг: {:.0}  |  Скор: {:.1}",
                            t_now.soft_attack, t_now.defense, t_now.breakthrough, t_now.max_org, t_now.speed
                        ),
                        dx + 14.0 * s,
                        dy + 124.0 * s,
                        11.5 * s,
                        Color::from_rgba(145, 235, 165, 255),
                        font,
                    );
                    draw_txt(
                        &format!(
                            "Цена: {:.1}к люд., {:.0} винт., {:.0} арт., {:.0} подд. | Срок: {:.0} дн.",
                            t_now.req_manpower, t_now.req_rifles, t_now.req_artillery, t_now.req_support, t_now.train_days
                        ),
                        dx + 14.0 * s,
                        dy + 142.0 * s,
                        11.2 * s,
                        LIGHTGRAY,
                        font,
                    );

                    let deploy_target = self
                        .selected_prov
                        .filter(|&pid| self.sim.provinces[pid].owner == self.player)
                        .or_else(|| self.sim.provinces.iter().position(|p| p.owner == self.player));
                    let target_name = deploy_target
                        .map(|pid| short_name(self.sim.provinces[pid].name, 18))
                        .unwrap_or_else(|| "нет региона".to_string());
                    if ui_button(
                        dx + 14.0 * s,
                        dy + 158.0 * s,
                        dw - 28.0 * s,
                        36.0 * s,
                        &format!("ОБУЧИТЬ ДИВИЗИЮ -> {}", target_name),
                        false,
                        s,
                        tap,
                        font,
                    ) {
                        if let Some(pid) = deploy_target {
                            self.sim.queue_division_training(self.player, self.selected_tpl, pid);
                        }
                        ui_hit = true;
                    }

                    let tq_len = self.sim.countries[self.player].train_queue.len();
                    draw_txt(&format!("ОЧЕРЕДЬ ОБУЧЕНИЯ ({}/12)", tq_len), dx + 10.0 * s, dy + 224.0 * s, 12.5 * s, GOLD, font);
                    if tq_len == 0 {
                        draw_txt("Нет обучаемых дивизий. Выберите шаблон и нажмите «Обучить».", dx + 10.0 * s, dy + 246.0 * s, 12.0 * s, GRAY, font);
                    } else {
                        let mut cancel_tr = None;
                        for (ti, ord) in self.sim.countries[self.player].train_queue.iter().take(3).enumerate() {
                            let ry = dy + 234.0 * s + ti as f32 * 46.0 * s;
                            let t_ref = &self.sim.countries[self.player].templates[ord.template_idx];
                            let pct = (ord.progress / t_ref.train_days * 100.0).clamp(0.0, 100.0);
                            let pname = short_name(self.sim.provinces[ord.deploy_province].name, 15);
                            draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 42.0 * s, Color::from_rgba(26, 32, 42, 235));
                            draw_txt(
                                &format!("{} x{} -> {}", short_name(&t_ref.name, 16), ord.count, pname),
                                dx + 14.0 * s,
                                ry + 15.0 * s,
                                11.8 * s,
                                WHITE,
                                font,
                            );
                            let st_txt = if ord.equipped { format!("{:.0}%", pct) } else { "Ждёт склад".to_string() };
                            draw_txt(
                                &st_txt,
                                dx + 312.0 * s,
                                ry + 15.0 * s,
                                11.2 * s,
                                if ord.equipped { Color::from_rgba(140, 240, 155, 255) } else { ORANGE },
                                font,
                            );
                            draw_rectangle(dx + 14.0 * s, ry + 23.0 * s, 366.0 * s, 10.0 * s, Color::from_rgba(38, 44, 54, 255));
                            draw_rectangle(dx + 14.0 * s, ry + 23.0 * s, 366.0 * s * (pct / 100.0), 10.0 * s, Color::from_rgba(84, 198, 96, 255));
                            if ui_button(dx + 388.0 * s, ry + 6.0 * s, 28.0 * s, 28.0 * s, "X", false, s, tap, font) {
                                cancel_tr = Some(ti);
                                ui_hit = true;
                            }
                        }
                        if let Some(ci) = cancel_tr {
                            self.sim.cancel_training(self.player, ci);
                        }
                    }
                }
                }
            }
            // ===== ВКЛАДКА 4: ФЛОТ (HoI4), ВЕРФЬ, АВИАБАЗЫ И САМОЛЁТЫ =====
            else if self.active_tab == 4 && self.sim.peace_conf.is_none() {
                let dx = 10.0 * s;
                let dy = 66.0 * s;
                let dw = if self.nav_air_mode == 1 || self.nav_air_mode == 3 { 530.0 * s } else { 464.0 * s };
                let dh = 388.0 * s;
                draw_rectangle(dx, dy, dw, dh, Color::from_rgba(16, 20, 26, 248));
                draw_rectangle_lines(dx, dy, dw, dh, 1.5 * s, GOLD);

                let nav_sup = self.sim.country_naval_supremacy(self.player);
                let my_conv = self.sim.countries[self.player].convoys;
                let busy_conv = self.sim.convoys_in_use(self.player);
                let free_conv = my_conv.saturating_sub(busy_conv);
                let conv_on = self.sim.countries[self.player].convoy_prod_on;
                draw_txt("ВМФ И ВВС", dx + 10.0 * s, dy + 18.0 * s, 12.8 * s, GOLD, font);
                draw_txt(
                    &format!("Мощь:{:.0} | Верфи:{} | Конв:{}/{}", nav_sup, docks_f, free_conv, my_conv),
                    dx + 96.0 * s,
                    dy + 18.0 * s,
                    10.2 * s,
                    Color::from_rgba(90, 225, 215, 255),
                    font,
                );
                let conv_lbl = if conv_on { "КОНВ: ВКЛ" } else { "КОНВ: ВЫКЛ" };
                if ui_button(dx + dw - 118.0 * s, dy + 4.0 * s, 80.0 * s, 19.0 * s, conv_lbl, conv_on, s, tap, font) {
                    self.sim.toggle_convoy_prod(self.player);
                    ui_hit = true;
                }
                if ui_button(dx + dw - 34.0 * s, dy + 4.0 * s, 28.0 * s, 19.0 * s, " X", false, s, tap, font) {
                    self.active_tab = 0;
                    self.rebase_wing_idx = None;
                    self.rebase_fleet_idx = None;
                    ui_hit = true;
                }

                // 4 подвкладки HoI4: ФЛОТ | ВЕРФЬ | АВИАБАЗЫ | САМОЛЁТЫ
                let sub_w = (dw - 28.0 * s) / 4.0;
                for (mi, mlbl, ic_id) in [(0u8, "ФЛОТ", 1u8), (1u8, "ВЕРФЬ", 1u8), (2u8, "АВИАБАЗЫ", 2u8), (3u8, "САМОЛЁТЫ", 2u8)] {
                    let tx = dx + 8.0 * s + mi as f32 * (sub_w + 4.0 * s);
                    let ty_m = dy + 26.0 * s;
                    let th_m = 24.0 * s;
                    let is_act = self.nav_air_mode == mi;
                    draw_rectangle(
                        tx,
                        ty_m,
                        sub_w,
                        th_m,
                        if is_act { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(24, 30, 38, 245) },
                    );
                    if is_act {
                        draw_rectangle(tx, ty_m + th_m - 2.2 * s, sub_w, 2.2 * s, GOLD);
                    }
                    draw_rectangle_lines(
                        tx,
                        ty_m,
                        sub_w,
                        th_m,
                        if is_act { 1.4 * s } else { 1.0 * s },
                        if is_act { GOLD } else { Color::from_rgba(74, 86, 98, 220) },
                    );
                    let ic_col = if is_act { GOLD } else { Color::from_rgba(200, 214, 228, 245) };
                    draw_designer_mode_icon(ic_id, tx + 13.0 * s, ty_m + th_m * 0.5, 14.0 * s, ic_col);
                    draw_txt(mlbl, tx + 24.0 * s, ty_m + 16.0 * s, 9.8 * s, if is_act { GOLD } else { LIGHTGRAY }, font);
                    if tap.map(|p| p.x >= tx && p.x <= tx + sub_w && p.y >= ty_m && p.y <= ty_m + th_m).unwrap_or(false) {
                        self.nav_air_mode = mi;
                        self.rebase_wing_idx = None;
                        self.rebase_fleet_idx = None;
                        ui_hit = true;
                    }
                }

                if self.nav_air_mode == 0 {
                    // ----- РЕЖИМ 0: КОМАНДОВАНИЕ ВМФ HoI4 -----
                    let fl_snap: Vec<(usize, String, String, u8, NavalMission, u32, u32, u32, f32, u32)> = self
                        .sim
                        .fleets
                        .iter()
                        .filter(|f| f.owner == self.player)
                        .enumerate()
                        .map(|(i, f)| {
                            (
                                i,
                                f.name.clone(),
                                short_name(self.sim.provinces[f.port_province].name, 12).to_string(),
                                f.sea_zone,
                                f.mission,
                                f.destroyers,
                                f.cruisers,
                                f.battleships,
                                f.damage,
                                f.screening_pct(),
                            )
                        })
                        .collect();
                    if self.selected_fleet_idx >= fl_snap.len() {
                        self.selected_fleet_idx = 0;
                    }

                    draw_txt("ЭСКАДРЫ И БАЗИРОВАНИЕ", dx + 10.0 * s, dy + 67.0 * s, 10.6 * s, GOLD, font);
                    if ui_button(dx + dw - 108.0 * s, dy + 54.0 * s, 100.0 * s, 19.0 * s, "В ЗАВОДЫ →", false, s, tap, font) {
                        self.active_tab = 2;
                        self.rebase_fleet_idx = None;
                        ui_hit = true;
                    }

                    if fl_snap.is_empty() {
                        draw_rectangle(dx + 8.0 * s, dy + 75.0 * s, dw - 16.0 * s, 100.0 * s, Color::from_rgba(22, 28, 38, 240));
                        draw_txt("Нет боевых эскадр. Постройте верфь у моря и заложите корабли.", dx + 16.0 * s, dy + 116.0 * s, 10.8 * s, GRAY, font);
                    } else {
                        let mut act_rebase: Option<usize> = None;
                        let mut act_split: Option<usize> = None;
                        let mut act_merge: Option<usize> = None;
                        let mut row_y = dy + 76.0 * s;
                        for (fi, fname, port_n, _zone, mission, dd, ca, bb, dmg, scr) in fl_snap.iter().take(4) {
                            let is_sel = self.selected_fleet_idx == *fi;
                            let is_reb = self.rebase_fleet_idx == Some(*fi);
                            let rh = 33.0 * s;
                            draw_rectangle(
                                dx + 8.0 * s,
                                row_y,
                                dw - 16.0 * s,
                                rh,
                                if is_sel { Color::from_rgba(32, 54, 72, 248) } else { Color::from_rgba(22, 30, 40, 238) },
                            );
                            draw_rectangle_lines(
                                dx + 8.0 * s,
                                row_y,
                                dw - 16.0 * s,
                                rh,
                                if is_sel { 1.4 * s } else { 0.9 * s },
                                if is_sel { GOLD } else { Color::from_rgba(68, 92, 114, 220) },
                            );
                            if tap
                                .map(|p| p.x >= dx + 8.0 * s && p.x <= dx + dw - 156.0 * s && p.y >= row_y && p.y <= row_y + rh)
                                .unwrap_or(false)
                            {
                                self.selected_fleet_idx = *fi;
                                ui_hit = true;
                            }
                            draw_txt(
                                &format!("{} · {} ({})", short_name(fname, 17), port_n, mission.label()),
                                dx + 13.0 * s,
                                row_y + 13.0 * s,
                                9.8 * s,
                                if is_sel { GOLD } else { WHITE },
                                font,
                            );
                            let hp_pct = (100.0 - dmg).clamp(5.0, 100.0);
                            draw_txt(
                                &format!("{}Э {}К {}Л · Охр:{}% · Цел:{:.0}%", dd, ca, bb, scr, hp_pct),
                                dx + 13.0 * s,
                                row_y + 26.5 * s,
                                8.8 * s,
                                if *scr < 75 { Color::from_rgba(248, 176, 86, 255) } else { Color::from_rgba(128, 226, 232, 245) },
                                font,
                            );
                            if ui_button(dx + dw - 152.0 * s, row_y + 6.0 * s, 46.0 * s, 21.0 * s, "БАЗА", is_reb, s, tap, font) {
                                act_rebase = Some(*fi);
                                ui_hit = true;
                            }
                            if ui_button(dx + dw - 103.0 * s, row_y + 6.0 * s, 46.0 * s, 21.0 * s, "РАЗД.", false, s, tap, font) {
                                act_split = Some(*fi);
                                ui_hit = true;
                            }
                            if ui_button(dx + dw - 54.0 * s, row_y + 6.0 * s, 44.0 * s, 21.0 * s, "СЛИТЬ", false, s, tap, font) {
                                act_merge = Some(*fi);
                                ui_hit = true;
                            }
                            row_y += rh + 3.0 * s;
                        }
                        if let Some(fi) = act_rebase {
                            self.selected_fleet_idx = fi;
                            self.rebase_fleet_idx = if self.rebase_fleet_idx == Some(fi) { None } else { Some(fi) };
                        }
                        if let Some(fi) = act_split {
                            self.sim.split_fleet(self.player, fi);
                        }
                        if let Some(fi) = act_merge {
                            self.sim.merge_fleets_in_port(self.player, fi);
                            self.selected_fleet_idx = 0;
                        }

                        // Панель оперативного моря и миссии выбранной эскадры
                        let sel = &fl_snap[self.selected_fleet_idx];
                        let sel_z = sel.3;
                        let sel_m = sel.4;
                        let (my_z, en_z) = self.sim.sea_zone_supremacy_pair(self.player, sel_z);
                        let z_pct = self.sim.sea_zone_supremacy_pct(self.player, sel_z);

                        let oy = dy + 220.0 * s;
                        draw_rectangle(dx + 8.0 * s, oy, dw - 16.0 * s, 90.0 * s, Color::from_rgba(18, 28, 40, 245));
                        draw_rectangle_lines(dx + 8.0 * s, oy, dw - 16.0 * s, 90.0 * s, 1.1 * s, Color::from_rgba(78, 174, 214, 225));
                        if self.rebase_fleet_idx.is_some() {
                            draw_txt("РЕЖИМ ПЕРЕБАЗИРОВАНИЯ: кликните по своему порту на карте!", dx + 14.0 * s, oy + 14.0 * s, 9.6 * s, Color::from_rgba(98, 232, 248, 255), font);
                        } else {
                            draw_txt(&format!("ОПЕРАТИВНОЕ МОРЕ: {} (клик по морю на карте)", short_name(&sel.1, 18)), dx + 14.0 * s, oy + 14.0 * s, 9.4 * s, GOLD, font);
                        }
                        if ui_button(dx + 14.0 * s, oy + 20.0 * s, 28.0 * s, 22.0 * s, "◄", false, s, tap, font) {
                            let nz = if sel_z == 0 { (SEA_ZONE_COUNT - 1) as u8 } else { sel_z - 1 };
                            self.sim.set_fleet_sea_zone(self.player, self.selected_fleet_idx, nz);
                            ui_hit = true;
                        }
                        draw_rectangle(dx + 46.0 * s, oy + 20.0 * s, dw - 104.0 * s, 22.0 * s, Color::from_rgba(24, 38, 54, 250));
                        draw_rectangle_lines(dx + 46.0 * s, oy + 20.0 * s, dw - 104.0 * s, 22.0 * s, 1.0 * s, Color::from_rgba(96, 178, 214, 220));
                        draw_txt_centered(
                            &format!("{} · {}% ({:.0}/{:.0})", sea_zone_name(sel_z), z_pct, my_z, en_z),
                            dx + dw * 0.5,
                            oy + 35.0 * s,
                            9.6 * s,
                            if z_pct >= 50 { Color::from_rgba(116, 242, 162, 255) } else { Color::from_rgba(248, 176, 86, 255) },
                            font,
                        );
                        if ui_button(dx + dw - 54.0 * s, oy + 20.0 * s, 28.0 * s, 22.0 * s, "►", false, s, tap, font) {
                            let nz = (sel_z + 1) % SEA_ZONE_COUNT as u8;
                            self.sim.set_fleet_sea_zone(self.player, self.selected_fleet_idx, nz);
                            ui_hit = true;
                        }

                        // Полоса морского господства (порог десанта 50%)
                        let bx = dx + 14.0 * s;
                        let bw_bar = dw - 28.0 * s;
                        draw_rectangle(bx, oy + 46.0 * s, bw_bar, 7.0 * s, Color::from_rgba(78, 26, 26, 245));
                        draw_rectangle(bx, oy + 46.0 * s, bw_bar * (z_pct as f32 / 100.0), 7.0 * s, if z_pct >= 50 { Color::from_rgba(72, 218, 132, 255) } else { Color::from_rgba(242, 182, 68, 255) });
                        draw_line(bx + bw_bar * 0.5, oy + 45.0 * s, bx + bw_bar * 0.5, oy + 54.0 * s, 1.4 * s, WHITE);

                        // 5 кнопок миссий HoI4
                        let m_w = (dw - 36.0 * s) / 5.0;
                        let mut set_m = None;
                        for (mi, mm) in NavalMission::all().iter().enumerate() {
                            let mx = dx + 12.0 * s + mi as f32 * (m_w + 3.0 * s);
                            if ui_button(mx, oy + 58.0 * s, m_w, 25.0 * s, mm.label(), sel_m == *mm, s, tap, font) {
                                set_m = Some(*mm);
                                ui_hit = true;
                            }
                        }
                        if let Some(mm) = set_m {
                            self.sim.set_fleet_mission(self.player, self.selected_fleet_idx, mm);
                        }
                    }

                    // Сводка последнего морского сражения / перехвата конвоев
                    let by = dy + 316.0 * s;
                    draw_rectangle(dx + 8.0 * s, by, dw - 16.0 * s, 64.0 * s, Color::from_rgba(22, 24, 30, 245));
                    draw_rectangle_lines(dx + 8.0 * s, by, dw - 16.0 * s, 64.0 * s, 1.0 * s, Color::from_rgba(128, 114, 78, 220));
                    draw_txt("ПОСЛЕДНЕЕ МОРСКОЕ СРАЖЕНИЕ / РЕЙД", dx + 14.0 * s, by + 15.0 * s, 9.6 * s, GOLD, font);
                    if let Some(ref rep) = self.sim.last_naval_battle {
                        draw_txt(&format!("{} · {} (побед. {})", rep.date, sea_zone_name(rep.sea_zone), rep.winner_tag), dx + 14.0 * s, by + 32.0 * s, 9.8 * s, Color::from_rgba(176, 228, 242, 255), font);
                        draw_txt(&short_name(&rep.summary, 64), dx + 14.0 * s, by + 50.0 * s, 9.6 * s, WHITE, font);
                    } else {
                        draw_txt("Крупных столкновений на море пока не было.", dx + 14.0 * s, by + 33.0 * s, 9.8 * s, LIGHTGRAY, font);
                        draw_txt("Правило HoI4: 3 ЭСМ/КР прикрывают 1 ЛК; десант требует >=50% моря.", dx + 14.0 * s, by + 50.0 * s, 9.0 * s, GRAY, font);
                    }
                } else if self.nav_air_mode == 2 {
                    // ----- РЕЖИМ 2: АЭРОДРОМЫ И АВИАЗВЕНЬЯ -----
                    let planes_stock = self.sim.countries[self.player].planes;
                    let at_len = self.sim.countries[self.player].air_templates.len();
                    if self.selected_air_tpl >= at_len {
                        self.selected_air_tpl = 0;
                    }
                    let (at_name, at_cost) = {
                        let t = &self.sim.countries[self.player].air_templates[self.selected_air_tpl];
                        (short_name(&t.name, 14), t.cost_planes)
                    };
                    draw_txt(
                        &format!("АЭРОДРОМЫ И АВИАЦИЯ  |  Склад: {:.0} сам.", planes_stock),
                        dx + 10.0 * s,
                        dy + 72.0 * s,
                        11.2 * s,
                        GOLD,
                        font,
                    );
                    if ui_button(dx + dw - 104.0 * s, dy + 58.0 * s, 96.0 * s, 21.0 * s, "+ АЭРОДРОМ", false, s, tap, font) {
                        self.active_tab = 1;
                        self.build_brush = Some(BuildKind::Airbase);
                        self.rebase_wing_idx = None;
                        ui_hit = true;
                    }

                    let my_airbases: Vec<(usize, String, u8, u8)> = self
                        .sim
                        .provinces
                        .iter()
                        .enumerate()
                        .filter(|(_, p)| p.owner == self.player && p.airbase > 0)
                        .map(|(pid, p)| {
                            let used = self.sim.air_wings.iter().filter(|w| w.province == pid).count() as u8;
                            (pid, short_name(p.name, 11), used, p.airbase)
                        })
                        .collect();
                    let air_target = self
                        .selected_prov
                        .filter(|&pid| self.sim.provinces[pid].owner == self.player && self.sim.provinces[pid].airbase > 0)
                        .or_else(|| my_airbases.first().map(|a| a.0));

                    if my_airbases.is_empty() {
                        draw_txt("Нет аэродромов — нажмите «+ АЭРОДРОМ» и постройте в регионе.", dx + 10.0 * s, dy + 100.0 * s, 10.0 * s, ORANGE, font);
                    } else {
                        let shown_ab = my_airbases.len().min(3);
                        let ab_w = (dw - 20.0 * s - (shown_ab.saturating_sub(1) as f32 * 4.0 * s)) / shown_ab as f32;
                        for (ai, (pid, aname, used, cap)) in my_airbases.iter().take(3).enumerate() {
                            let abx = dx + 10.0 * s + ai as f32 * (ab_w + 4.0 * s);
                            let sel_ab = air_target == Some(*pid);
                            let lbl_ab = format!("✈ {} {}/{}", aname, used, cap);
                            if ui_button(abx, dy + 86.0 * s, ab_w, 24.0 * s, &lbl_ab, sel_ab, s, tap, font) {
                                self.selected_prov = Some(*pid);
                                ui_hit = true;
                            }
                        }
                    }

                    let air_tname = air_target
                        .map(|pid| short_name(self.sim.provinces[pid].name, 12))
                        .unwrap_or_else(|| "нет базы".to_string());
                    if ui_button(dx + 8.0 * s, dy + 118.0 * s, 26.0 * s, 26.0 * s, "◄", false, s, tap, font) {
                        self.selected_air_tpl = if self.selected_air_tpl == 0 { at_len.saturating_sub(1) } else { self.selected_air_tpl - 1 };
                        ui_hit = true;
                    }
                    if ui_button(
                        dx + 37.0 * s,
                        dy + 118.0 * s,
                        dw - 74.0 * s,
                        26.0 * s,
                        &format!("+ «{}» ({:.0}) → {}", at_name, at_cost, air_tname),
                        false,
                        s,
                        tap,
                        font,
                    ) {
                        if let Some(pid) = air_target {
                            self.sim.deploy_air_wing_template(self.player, pid, self.selected_air_tpl);
                        } else {
                            self.sim.push_log("Сначала постройте аэродром в любом своём регионе!".to_string());
                        }
                        ui_hit = true;
                    }
                    if ui_button(dx + dw - 34.0 * s, dy + 118.0 * s, 26.0 * s, 26.0 * s, "►", false, s, tap, font) {
                        self.selected_air_tpl = (self.selected_air_tpl + 1) % at_len.max(1);
                        ui_hit = true;
                    }

                    if self.rebase_wing_idx.is_some() {
                        draw_txt("Кликните на свой регион с аэродромом на карте для перебазирования!", dx + 10.0 * s, dy + 160.0 * s, 10.0 * s, Color::from_rgba(195, 155, 255, 255), font);
                    }

                    let player_wings: Vec<(usize, String, AirMission, String)> = self
                        .sim
                        .air_wings
                        .iter()
                        .filter(|w| w.owner == self.player)
                        .enumerate()
                        .map(|(i, w)| {
                            let tn = self.sim.countries[self.player]
                                .air_templates
                                .get(w.template_idx)
                                .map(|t| short_name(&t.name, 10))
                                .unwrap_or_else(|| "Биплан".to_string());
                            (i, short_name(self.sim.provinces[w.province].name, 11), w.mission, tn)
                        })
                        .collect();
                    if player_wings.is_empty() {
                        draw_txt("Нет прикреплённых звеньев — выберите аэропорт выше.", dx + 10.0 * s, dy + 184.0 * s, 10.8 * s, GRAY, font);
                    } else {
                        let mut cycle_w = None;
                        for (row_i, (wi, base_n, mission, tn)) in player_wings.iter().take(6).enumerate() {
                            let ry = dy + 168.0 * s + row_i as f32 * 33.0 * s;
                            draw_rectangle(dx + 8.0 * s, ry, dw - 16.0 * s, 29.0 * s, Color::from_rgba(26, 32, 42, 235));
                            draw_txt(&format!("{} ({})", tn, base_n), dx + 14.0 * s, ry + 19.0 * s, 11.0 * s, WHITE, font);
                            if ui_button(
                                dx + dw - 200.0 * s,
                                ry + 3.0 * s,
                                104.0 * s,
                                23.0 * s,
                                mission.label(),
                                *mission != AirMission::Standby,
                                s,
                                tap,
                                font,
                            ) {
                                cycle_w = Some(*wi);
                                ui_hit = true;
                            }
                            let is_reb = self.rebase_wing_idx == Some(*wi);
                            if ui_button(dx + dw - 92.0 * s, ry + 3.0 * s, 78.0 * s, 23.0 * s, "БАЗА", is_reb, s, tap, font) {
                                self.rebase_wing_idx = if is_reb { None } else { Some(*wi) };
                                ui_hit = true;
                            }
                        }
                        if let Some(wi) = cycle_w {
                            self.sim.cycle_air_mission(self.player, wi);
                        }
                    }
                } else if self.nav_air_mode == 1 {
                    // ----- РЕЖИМ 1: КОНСТРУКТОР КОРАБЛЕЙ HoI4 (MAN THE GUNS) -----
                    let st_len = self.sim.countries[self.player].ship_templates.len();
                    if self.selected_ship_tpl >= st_len {
                        self.selected_ship_tpl = 0;
                    }
                    let tab_w = ((dw - 102.0 * s) / st_len.max(1) as f32).min(126.0 * s);
                    for ti in 0..st_len {
                        let tname = short_name(&self.sim.countries[self.player].ship_templates[ti].name, 11);
                        let bx = dx + 8.0 * s + ti as f32 * (tab_w + 4.0 * s);
                        if ui_button(bx, dy + 58.0 * s, tab_w, 24.0 * s, &tname, self.selected_ship_tpl == ti, s, tap, font) {
                            self.selected_ship_tpl = ti;
                            ui_hit = true;
                        }
                    }
                    if ui_button(dx + dw - 88.0 * s, dy + 58.0 * s, 80.0 * s, 24.0 * s, "+ ПРОЕКТ", false, s, tap, font) {
                        if let Some(ni) = self.sim.create_ship_template(self.player, ShipKind::Cruiser) {
                            self.selected_ship_tpl = ni;
                        }
                        ui_hit = true;
                    }

                    let st_snap = self.sim.countries[self.player].ship_templates[self.selected_ship_tpl].clone();
                    // Чертёж корабля
                    draw_ship_blueprint(dx + 10.0 * s, dy + 88.0 * s, 326.0 * s, 96.0 * s, &st_snap);

                    // 6 кликабельных слотов модулей (как в HoI4 Man the Guns)
                    let slots: [(u8, &str, &str); 6] = [
                        (0, "КОРПУС", st_snap.hull.label()),
                        (1, "ГЛ. КАЛИБР", st_snap.gun.label()),
                        (2, "ДОП. ОРУЖ.", st_snap.aux.label()),
                        (3, "БРОНЕПОЯС", st_snap.armor.label()),
                        (4, "ДВИГАТЕЛЬ", st_snap.engine.label()),
                        (5, "СПЕЦ. МОДУЛЬ", st_snap.spec.label()),
                    ];
                    let mut mod_click: Option<u8> = None;
                    for (idx, (slot_id, title, val)) in slots.iter().enumerate() {
                        let col_i = idx % 3;
                        let row_i = idx / 3;
                        let sx = dx + 10.0 * s + col_i as f32 * 110.0 * s;
                        let sy = dy + 190.0 * s + row_i as f32 * 64.0 * s;
                        let sw_b = 106.0 * s;
                        let sh_b = 58.0 * s;
                        let clicked = tap
                            .map(|p| p.x >= sx && p.x <= sx + sw_b && p.y >= sy && p.y <= sy + sh_b)
                            .unwrap_or(false);
                        draw_rectangle(sx, sy, sw_b, sh_b, Color::from_rgba(20, 30, 42, 246));
                        draw_rectangle(sx, sy, sw_b, 16.0 * s, Color::from_rgba(28, 48, 68, 248));
                        draw_rectangle_lines(sx, sy, sw_b, sh_b, 1.1 * s, Color::from_rgba(78, 174, 214, 235));
                        draw_txt(title, sx + 5.0 * s, sy + 12.0 * s, 9.2 * s, Color::from_rgba(128, 226, 244, 255), font);
                        draw_mod_slot_icon(true, *slot_id, sx + 15.0 * s, sy + 36.0 * s, 21.0 * s, GOLD);
                        draw_txt(val, sx + 29.0 * s, sy + 35.0 * s, 10.6 * s, WHITE, font);
                        let (unl, tot) = self.sim.countries[self.player].research.ship_module_unlocked_count(*slot_id);
                        draw_txt(&format!("{}/{} откр.", unl, tot), sx + 29.0 * s, sy + 51.0 * s, 8.8 * s, GOLD, font);
                        if clicked {
                            mod_click = Some(*slot_id);
                            ui_hit = true;
                        }
                    }
                    if let Some(sid) = mod_click {
                        self.sim.cycle_ship_module(self.player, self.selected_ship_tpl, sid);
                    }

                    // Правая карточка характеристик корабля
                    let st_now = &self.sim.countries[self.player].ship_templates[self.selected_ship_tpl];
                    let rx0 = dx + 344.0 * s;
                    let ry0 = dy + 88.0 * s;
                    let rw0 = dw - 354.0 * s;
                    draw_rectangle(rx0, ry0, rw0, 224.0 * s, Color::from_rgba(22, 30, 42, 242));
                    draw_rectangle_lines(rx0, ry0, rw0, 224.0 * s, 1.1 * s, Color::from_rgba(46, 214, 198, 220));
                    draw_txt(&short_name(&st_now.name, 16), rx0 + 8.0 * s, ry0 + 18.0 * s, 12.5 * s, GOLD, font);
                    draw_txt(&format!("Огневая мощь: {:.1}", st_now.power), rx0 + 8.0 * s, ry0 + 42.0 * s, 12.0 * s, Color::from_rgba(245, 195, 90, 255), font);
                    draw_txt(&format!("Броня / Жив.: {:.0}", st_now.armor_val), rx0 + 8.0 * s, ry0 + 62.0 * s, 12.0 * s, Color::from_rgba(120, 235, 160, 255), font);
                    draw_txt(&format!("Скорость: {:.1} узл.", st_now.speed), rx0 + 8.0 * s, ry0 + 82.0 * s, 12.0 * s, Color::from_rgba(110, 225, 245, 255), font);
                    draw_line(rx0 + 6.0 * s, ry0 + 96.0 * s, rx0 + rw0 - 6.0 * s, ry0 + 96.0 * s, 1.0 * s, DARKGRAY);
                    draw_txt(&format!("Цена верфи: {:.0}", st_now.cost), rx0 + 8.0 * s, ry0 + 116.0 * s, 11.8 * s, WHITE, font);
                    draw_txt(&format!("Экипаж: {:.1}к люд.", st_now.manpower), rx0 + 8.0 * s, ry0 + 136.0 * s, 11.5 * s, LIGHTGRAY, font);
                    draw_txt("Улучшение проекта", rx0 + 8.0 * s, ry0 + 168.0 * s, 10.2 * s, GRAY, font);
                    draw_txt("усиливает весь ваш", rx0 + 8.0 * s, ry0 + 183.0 * s, 10.2 * s, GRAY, font);
                    draw_txt("флот этого класса!", rx0 + 8.0 * s, ry0 + 198.0 * s, 10.2 * s, Color::from_rgba(120, 235, 225, 255), font);

                    if ui_button(
                        dx + 10.0 * s,
                        dy + 324.0 * s,
                        dw - 20.0 * s,
                        46.0 * s,
                        &format!("ЗАЛОЖИТЬ НА ВЕРФЬ: {} (цена {:.0})", st_now.name, st_now.cost),
                        true,
                        s,
                        tap,
                        font,
                    ) {
                        self.sim.queue_ship_template(self.player, self.selected_ship_tpl);
                        ui_hit = true;
                    }
                } else {
                    // ----- РЕЖИМ 3: КОНСТРУКТОР САМОЛЁТОВ HoI4 (BY BLOOD ALONE) -----
                    let at_len = self.sim.countries[self.player].air_templates.len();
                    if self.selected_air_tpl >= at_len {
                        self.selected_air_tpl = 0;
                    }
                    let tab_w = ((dw - 102.0 * s) / at_len.max(1) as f32).min(126.0 * s);
                    for ti in 0..at_len {
                        let tname = short_name(&self.sim.countries[self.player].air_templates[ti].name, 11);
                        let bx = dx + 8.0 * s + ti as f32 * (tab_w + 4.0 * s);
                        if ui_button(bx, dy + 58.0 * s, tab_w, 24.0 * s, &tname, self.selected_air_tpl == ti, s, tap, font) {
                            self.selected_air_tpl = ti;
                            ui_hit = true;
                        }
                    }
                    if ui_button(dx + dw - 88.0 * s, dy + 58.0 * s, 80.0 * s, 24.0 * s, "+ ПРОЕКТ", false, s, tap, font) {
                        if let Some(ni) = self.sim.create_air_template(self.player, AirframeKind::Biplane) {
                            self.selected_air_tpl = ni;
                        }
                        ui_hit = true;
                    }

                    let at_snap = self.sim.countries[self.player].air_templates[self.selected_air_tpl].clone();
                    draw_air_blueprint(dx + 10.0 * s, dy + 88.0 * s, 326.0 * s, 102.0 * s, &at_snap);

                    // 4 кликабельных слота модулей самолёта
                    let slots: [(u8, &str, &str); 4] = [
                        (0, "ПЛАНЕР", at_snap.frame.label()),
                        (1, "ВООРУЖЕНИЕ", at_snap.weapon.label()),
                        (2, "ДВИГАТЕЛЬ", at_snap.engine.label()),
                        (3, "ЗАЩИТА / БАКИ", at_snap.defense.label()),
                    ];
                    let mut mod_click: Option<u8> = None;
                    for (idx, (slot_id, title, val)) in slots.iter().enumerate() {
                        let col_i = idx % 2;
                        let row_i = idx / 2;
                        let sx = dx + 10.0 * s + col_i as f32 * 165.0 * s;
                        let sy = dy + 196.0 * s + row_i as f32 * 60.0 * s;
                        let sw_b = 161.0 * s;
                        let sh_b = 54.0 * s;
                        let clicked = tap
                            .map(|p| p.x >= sx && p.x <= sx + sw_b && p.y >= sy && p.y <= sy + sh_b)
                            .unwrap_or(false);
                        draw_rectangle(sx, sy, sw_b, sh_b, Color::from_rgba(24, 24, 42, 246));
                        draw_rectangle(sx, sy, sw_b, 16.0 * s, Color::from_rgba(44, 36, 74, 248));
                        draw_rectangle_lines(sx, sy, sw_b, sh_b, 1.1 * s, Color::from_rgba(176, 134, 242, 235));
                        draw_txt(title, sx + 6.0 * s, sy + 12.0 * s, 9.4 * s, Color::from_rgba(210, 182, 255, 255), font);
                        draw_mod_slot_icon(false, *slot_id, sx + 17.0 * s, sy + 35.0 * s, 21.0 * s, GOLD);
                        draw_txt(val, sx + 32.0 * s, sy + 33.0 * s, 11.4 * s, WHITE, font);
                        let (unl, tot) = self.sim.countries[self.player].research.air_module_unlocked_count(*slot_id);
                        draw_txt(&format!("{}/{} откр. (5 оп.)", unl, tot), sx + 32.0 * s, sy + 48.0 * s, 8.8 * s, GOLD, font);
                        if clicked {
                            mod_click = Some(*slot_id);
                            ui_hit = true;
                        }
                    }
                    if let Some(sid) = mod_click {
                        self.sim.cycle_air_module(self.player, self.selected_air_tpl, sid);
                    }

                    // Правая карточка характеристик самолёта
                    let at_now = &self.sim.countries[self.player].air_templates[self.selected_air_tpl];
                    let rx0 = dx + 344.0 * s;
                    let ry0 = dy + 88.0 * s;
                    let rw0 = dw - 354.0 * s;
                    draw_rectangle(rx0, ry0, rw0, 224.0 * s, Color::from_rgba(24, 24, 42, 242));
                    draw_rectangle_lines(rx0, ry0, rw0, 224.0 * s, 1.1 * s, Color::from_rgba(186, 138, 248, 220));
                    draw_txt(&short_name(&at_now.name, 16), rx0 + 8.0 * s, ry0 + 18.0 * s, 12.5 * s, GOLD, font);
                    draw_txt(&format!("Возд. атака: {:.0}", at_now.air_attack), rx0 + 8.0 * s, ry0 + 42.0 * s, 12.0 * s, Color::from_rgba(110, 225, 245, 255), font);
                    draw_txt(&format!("Штурмовка: {:.0}", at_now.ground_attack), rx0 + 8.0 * s, ry0 + 62.0 * s, 12.0 * s, Color::from_rgba(245, 195, 90, 255), font);
                    draw_txt(&format!("Манёврен.: {:.0}", at_now.agility), rx0 + 8.0 * s, ry0 + 82.0 * s, 12.0 * s, Color::from_rgba(130, 235, 155, 255), font);
                    draw_txt(&format!("Радиус: {} пров.", at_now.range), rx0 + 8.0 * s, ry0 + 102.0 * s, 12.0 * s, Color::from_rgba(215, 175, 255, 255), font);
                    draw_line(rx0 + 6.0 * s, ry0 + 116.0 * s, rx0 + rw0 - 6.0 * s, ry0 + 116.0 * s, 1.0 * s, DARKGRAY);
                    draw_txt(&format!("На звено: {:.0} сам.", at_now.cost_planes), rx0 + 8.0 * s, ry0 + 136.0 * s, 11.8 * s, WHITE, font);
                    draw_txt(&format!("Склад: {:.0} сам.", self.sim.countries[self.player].planes), rx0 + 8.0 * s, ry0 + 156.0 * s, 11.5 * s, LIGHTGRAY, font);
                    draw_txt("Радиус 2 достаёт", rx0 + 8.0 * s, ry0 + 184.0 * s, 10.2 * s, GRAY, font);
                    draw_txt("через 2 провинции!", rx0 + 8.0 * s, ry0 + 199.0 * s, 10.2 * s, Color::from_rgba(205, 165, 255, 255), font);

                    let air_target = self
                        .selected_prov
                        .filter(|&pid| self.sim.provinces[pid].owner == self.player && self.sim.provinces[pid].airbase > 0)
                        .or_else(|| self.sim.provinces.iter().position(|p| p.owner == self.player && p.airbase > 0));
                    let air_tname = air_target
                        .map(|pid| short_name(self.sim.provinces[pid].name, 14))
                        .unwrap_or_else(|| "нет аэродрома".to_string());
                    if ui_button(
                        dx + 10.0 * s,
                        dy + 324.0 * s,
                        dw - 20.0 * s,
                        46.0 * s,
                        &format!("РАЗВЕРНУТЬ ЗВЕНО ({:.0} сам.) -> {}", at_now.cost_planes, air_tname),
                        true,
                        s,
                        tap,
                        font,
                    ) {
                        if let Some(pid) = air_target {
                            self.sim.deploy_air_wing_template(self.player, pid, self.selected_air_tpl);
                        } else {
                            self.sim.push_log("Сначала постройте аэродром в любом своём регионе!".to_string());
                        }
                        ui_hit = true;
                    }
                }
            }
            // ===== ВКЛАДКА 5: МЕНЮ СТРАНЫ HoI4 (ДЕТАЛЬНЫЙ ПОРТРЕТ, ФОКУС, ИКОНОЧНЫЕ ЗАКОНЫ) =====
            else if self.active_tab == 5 && self.sim.peace_conf.is_none() {
                let dx = 10.0 * s;
                let dy = 68.0 * s;
                let dw = 446.0 * s;
                let dh = 434.0 * s;
                draw_hoi4_frame(dx, dy, dw, dh, s);

                let (c_tag, c_name, c_col, c_pp, c_stab, c_ws, c_con, c_eco, c_tr, c_ov, c_aut, c_aut_pts) = {
                    let c = &self.sim.countries[self.player];
                    (
                        c.tag,
                        c.name,
                        c.color,
                        c.pp,
                        c.stability,
                        c.war_support,
                        c.conscription_law,
                        c.economy_law,
                        c.trade_law,
                        c.overlord,
                        c.autonomy,
                        c.autonomy_pts,
                    )
                };
                let my_subs_cnt = self.sim.subjects_of(self.player).len();
                let (trib_rec_c, trib_rec_m) = self.sim.factory_tribute_received(self.player);
                let (trib_paid_c, trib_paid_m) = self.sim.factory_tribute_to_overlord(self.player);
                let (leader_name, ideology, spirit_title) = country_leader_info(c_tag, c_name);
                let (occ_cnt, _, _, _) = self.sim.country_occupation_stats(self.player);
                let (cf, mf) = self.sim.country_factories(self.player);
                let df = self.sim.country_dockyards(self.player);
                let my_divs = self.sim.divisions.iter().filter(|d| d.owner == self.player).count();

                // Шапка державы с флагом и кнопкой закрытия
                draw_rectangle(dx + 3.0 * s, dy + 3.0 * s, dw - 6.0 * s, 28.0 * s, Color::from_rgba(26, 32, 26, 250));
                draw_line(dx + 3.0 * s, dy + 31.0 * s, dx + dw - 3.0 * s, dy + 31.0 * s, 1.4 * s, Color::from_rgba(168, 138, 72, 235));
                draw_country_flag_box(dx + 8.0 * s, dy + 7.5 * s, 32.0 * s, 19.0 * s, c_col, c_tag, false, s, font);
                draw_txt(&format!("{} [{}]", short_name(c_name, 26), c_tag), dx + 46.0 * s, dy + 21.5 * s, 14.0 * s, GOLD, font);
                if ui_button(dx + dw - 33.0 * s, dy + 6.5 * s, 25.0 * s, 20.0 * s, "✕", false, s, tap, font) {
                    self.active_tab = 0;
                    ui_hit = true;
                }

                // Портрет лидера (слева) в духе HoI4
                let port_x = dx + 10.0 * s;
                let port_y = dy + 36.0 * s;
                let port_w = 108.0 * s;
                let port_h = 126.0 * s;
                draw_leader_portrait(&mut self.portraits, port_x, port_y, port_w, port_h, c_col, c_tag);
                draw_rectangle(port_x + 2.0 * s, port_y + port_h - 19.0 * s, port_w - 4.0 * s, 17.0 * s, Color::from_rgba(12, 15, 14, 238));
                draw_txt_centered(&short_name(leader_name, 15), port_x + port_w * 0.5, port_y + port_h - 6.5 * s, 9.8 * s, WHITE, font);

                // Справа от портрета: Политический фокус
                let fx0 = dx + 126.0 * s;
                let fy0 = dy + 36.0 * s;
                let fw0 = dw - 136.0 * s;
                draw_rectangle(fx0, fy0, fw0, 56.0 * s, Color::from_rgba(24, 29, 25, 245));
                draw_rectangle(fx0, fy0, fw0, 17.0 * s, Color::from_rgba(44, 38, 26, 248));
                draw_rectangle_lines(fx0, fy0, fw0, 56.0 * s, 1.3 * s, Color::from_rgba(176, 144, 78, 235));
                draw_txt("ПОЛИТИЧЕСКИЙ ФОКУС", fx0 + 8.0 * s, fy0 + 12.8 * s, 10.0 * s, GOLD, font);
                // Значок фокуса слева
                draw_circle(fx0 + 22.0 * s, fy0 + 36.5 * s, 13.0 * s, Color::from_rgba(36, 42, 34, 245));
                draw_circle_lines(fx0 + 22.0 * s, fy0 + 36.5 * s, 13.0 * s, 1.3 * s, Color::from_rgba(168, 138, 72, 220));
                draw_topbar_icon(0, fx0 + 22.0 * s, fy0 + 36.5 * s, 15.0 * s);
                if let Some(afi) = self.sim.countries[self.player].active_focus {
                    let fdef = &focuses_for_country(self.player)[afi as usize];
                    let pct = (self.sim.countries[self.player].focus_progress / fdef.days as f32).clamp(0.0, 1.0);
                    let left = (fdef.days as f32 - self.sim.countries[self.player].focus_progress).max(0.0).ceil() as u32;
                    draw_txt(fdef.title, fx0 + 42.0 * s, fy0 + 33.0 * s, 11.4 * s, GOLD, font);
                    draw_txt(&format!("Осталось {} дн. · нажмите для списка", left), fx0 + 42.0 * s, fy0 + 46.0 * s, 9.0 * s, WHITE, font);
                    draw_rectangle(fx0 + 42.0 * s, fy0 + 50.0 * s, fw0 - 50.0 * s, 3.0 * s, Color::from_rgba(16, 22, 26, 255));
                    draw_rectangle(fx0 + 42.0 * s, fy0 + 50.0 * s, (fw0 - 50.0 * s) * pct, 3.0 * s, GOLD);
                } else {
                    draw_txt("Фокус не выбран", fx0 + 42.0 * s, fy0 + 33.5 * s, 11.8 * s, WHITE, font);
                    draw_txt("Нажмите, чтобы выбрать нац. фокус", fx0 + 42.0 * s, fy0 + 48.0 * s, 9.4 * s, GOLD, font);
                }
                if tap.map(|p| p.x >= fx0 && p.x <= fx0 + fw0 && p.y >= fy0 && p.y <= fy0 + 56.0 * s).unwrap_or(false) {
                    self.active_tab = 9;
                    ui_hit = true;
                }

                // Блок: строй, 4-цветная диаграмма популярности партий (1910) + правящая и альт. партии
                let (c_ideo, c_gov, c_pop, c_parties, econ_sp, army_sp, econ_lvl, army_lvl) = {
                    let c = &self.sim.countries[self.player];
                    (c.ideology, c.gov_type, c.party_pop, c.party_names, c.econ_spirit_label(), c.army_spirit_label(), c.econ_spirit_lvl, c.army_spirit_lvl)
                };
                let sy0 = dy + 98.0 * s;
                draw_rectangle(fx0, sy0, fw0, 96.0 * s, Color::from_rgba(22, 27, 23, 242));
                draw_rectangle_lines(fx0, sy0, fw0, 96.0 * s, 1.0 * s, Color::from_rgba(88, 92, 76, 220));
                draw_txt(&format!("{} · {}", c_gov, c_parties[c_ideo.idx()]), fx0 + 8.0 * s, sy0 + 13.5 * s, 10.2 * s, Color::from_rgba(160, 215, 250, 255), font);
                // 4-цветная полоса популярности партий (как в HoI4)
                let bar_x = fx0 + 8.0 * s;
                let bar_y = sy0 + 18.0 * s;
                let bar_w = fw0 - 16.0 * s;
                let bar_h = 8.0 * s;
                let mut bx_cur = bar_x;
                let ideo_cols = [
                    Color::from_rgba(196, 174, 118, 255), // Монархизм
                    Color::from_rgba(76, 152, 228, 255),  // Демократия
                    Color::from_rgba(212, 72, 68, 255),   // Коммунизм
                    Color::from_rgba(218, 132, 54, 255),  // Национализм
                ];
                for i in 0..4 {
                    let seg_w = bar_w * (c_pop[i] / 100.0).clamp(0.0, 1.0);
                    draw_rectangle(bx_cur, bar_y, seg_w, bar_h, ideo_cols[i]);
                    bx_cur += seg_w;
                }
                draw_rectangle_lines(bar_x, bar_y, bar_w, bar_h, 0.8 * s, Color::from_rgba(120, 120, 108, 220));
                // Короткая легенда 4 партий (2×2) — без перекрытия!
                for i in 0..4 {
                    let lx = fx0 + 8.0 * s + (i % 2) as f32 * (fw0 * 0.49);
                    let ly = sy0 + 36.5 * s + (i / 2) as f32 * 11.0 * s;
                    draw_rectangle(lx, ly - 6.5 * s, 6.0 * s, 6.0 * s, ideo_cols[i]);
                    let lbl = format!("{} {:.0}%", short_name(c_parties[i], 13), c_pop[i]);
                    draw_txt(&lbl, lx + 8.5 * s, ly, 8.2 * s, if i == c_ideo.idx() { GOLD } else { LIGHTGRAY }, font);
                }
                // Строка альянса/духа/автономии ниже легенды
                if let Some(ov) = c_ov {
                    let ov_tag = self.sim.countries[ov].tag;
                    draw_txt(
                        &format!("{}: {} ({:.0}) | Дань -{}/-{}", c_aut.label(), ov_tag, c_aut_pts, trib_paid_c, trib_paid_m),
                        fx0 + 8.0 * s,
                        sy0 + 63.0 * s,
                        9.4 * s,
                        Color::from_rgba(245, 205, 115, 255),
                        font,
                    );
                    let up_lbl = if c_aut.raise().is_some() { "ПОВЫС. (80)" } else { "СВОБ. (80)" };
                    if ui_button(fx0 + fw0 - 80.0 * s, sy0 + 4.0 * s, 74.0 * s, 18.0 * s, up_lbl, c_pp >= 80.0, s, tap, font) {
                        self.sim.request_autonomy_up(self.player);
                        ui_hit = true;
                    }
                } else {
                    let base_al = self
                        .sim
                        .country_alliance(self.player)
                        .map(|ia| short_name(&self.sim.alliances[ia].name, 16))
                        .unwrap_or_else(|| format!("«{}»", short_name(spirit_title, 18)));
                    let my_al_str = if my_subs_cnt > 0 {
                        format!("{} | {} суб. (+{}/{})", base_al, my_subs_cnt, trib_rec_c, trib_rec_m)
                    } else {
                        format!("Альянс/дух: {}", base_al)
                    };
                    draw_txt(&short_name(&my_al_str, 40), fx0 + 8.0 * s, sy0 + 63.0 * s, 9.6 * s, Color::from_rgba(245, 205, 115, 255), font);
                }
                // 3 мини-капсулы ПВ | Стаб | Поддержка войны + Д/Ф в отдельном нижнем ряду!
                draw_hoi4_pill(fx0 + 6.0 * s, sy0 + 70.5 * s, 58.0 * s, 19.5 * s, 0, &format!("{:.0}", c_pp), WHITE, s, font);
                draw_hoi4_pill(fx0 + 68.0 * s, sy0 + 70.5 * s, 60.0 * s, 19.5 * s, 1, &format!("{:.0}%", c_stab), Color::from_rgba(165, 220, 255, 255), s, font);
                draw_hoi4_pill(fx0 + 132.0 * s, sy0 + 70.5 * s, 60.0 * s, 19.5 * s, 2, &format!("{:.0}%", c_ws), Color::from_rgba(248, 200, 112, 255), s, font);
                draw_txt(&format!("Д:{}", my_divs), fx0 + 198.0 * s, sy0 + 84.0 * s, 9.6 * s, Color::from_rgba(208, 220, 198, 240), font);
                draw_txt(&format!("Ф:{}/{}/{}", cf, mf, df), fx0 + 231.0 * s, sy0 + 84.0 * s, 9.4 * s, GOLD, font);

                // Кнопка оккупированных территорий + нац. духи в виде иконок с подсказкой при наведении (как в HoI4!)
                let occ_lbl = format!("ОККУП. ({})", occ_cnt);
                if ui_button(dx + 10.0 * s, dy + 200.0 * s, 108.0 * s, 24.0 * s, &occ_lbl, occ_cnt > 0, s, tap, font) {
                    self.active_tab = 3;
                    self.army_subtab = 1;
                    self.editing_tpl = false;
                    ui_hit = true;
                }
                let ec_col = if econ_lvl < 0 { Color::from_rgba(232, 108, 102, 255) } else if econ_lvl == 0 { LIGHTGRAY } else { Color::from_rgba(116, 224, 130, 255) };
                let ar_col = if army_lvl < 0 { Color::from_rgba(232, 108, 102, 255) } else if army_lvl == 0 { LIGHTGRAY } else { Color::from_rgba(116, 224, 130, 255) };
                let mp_ui = Vec2::from(mouse_position());

                // Иконка духа экономики
                let eix = dx + 132.0 * s;
                let eiy = dy + 199.0 * s;
                let eiz = 26.0 * s;
                draw_rectangle(eix, eiy, eiz, eiz, Color::from_rgba(22, 26, 32, 248));
                draw_rectangle_lines(eix, eiy, eiz, eiz, 1.5 * s, ec_col);
                draw_build_icon(BuildKind::CivFactory, eix + eiz * 0.5, eiy + eiz * 0.5, 17.0 * s);
                draw_txt(if econ_lvl < 0 { "▼" } else if econ_lvl > 0 { "▲" } else { "•" }, eix + eiz - 7.0 * s, eiy + 9.0 * s, 8.0 * s, ec_col, font);
                let hover_ec = mp_ui.x >= eix && mp_ui.x <= eix + eiz && mp_ui.y >= eiy && mp_ui.y <= eiy + eiz;

                // Иконка духа армии
                let aix = dx + 166.0 * s;
                let aiy = dy + 199.0 * s;
                let aiz = 26.0 * s;
                draw_rectangle(aix, aiy, aiz, aiz, Color::from_rgba(22, 26, 32, 248));
                draw_rectangle_lines(aix, aiy, aiz, aiz, 1.5 * s, ar_col);
                draw_bat_icon(BattalionKind::Infantry, aix + aiz * 0.5, aiy + aiz * 0.5, 17.0 * s);
                draw_txt(if army_lvl < 0 { "▼" } else if army_lvl > 0 { "▲" } else { "•" }, aix + aiz - 7.0 * s, aiy + 9.0 * s, 8.0 * s, ar_col, font);
                let hover_ar = mp_ui.x >= aix && mp_ui.x <= aix + aiz && mp_ui.y >= aiy && mp_ui.y <= aiy + aiz;

                draw_txt("← наведите на иконку духа", dx + 200.0 * s, dy + 215.5 * s, 8.4 * s, GRAY, font);

                // ===== ЗАКОНЫ И ПРАВИТЕЛЬСТВО / СОВЕТНИКИ И ОФИЦЕРЫ =====
                draw_line(dx + 10.0 * s, dy + 230.0 * s, dx + dw - 10.0 * s, dy + 230.0 * s, 1.0 * s, Color::from_rgba(104, 96, 74, 210));
                let adv_cnt = self.sim.countries[self.player].advisor_count();
                let st_y = dy + 232.5 * s;
                let st_h = 18.0 * s;
                for (tab_i, (tx, tw, lbl)) in [
                    (dx + 10.0 * s, 140.0 * s, "ЗАКОНЫ (50 ПВ)".to_string()),
                    (dx + 156.0 * s, 218.0 * s, format!("СОВЕТНИКИ И ОФИЦЕРЫ ({}/{})", adv_cnt, ADVISOR_COUNT)),
                ].iter().enumerate() {
                    let act = self.country_subtab == tab_i as u8;
                    draw_rectangle(*tx, st_y, *tw, st_h, if act { Color::from_rgba(130, 102, 42, 248) } else { Color::from_rgba(32, 38, 44, 244) });
                    draw_rectangle_lines(*tx, st_y, *tw, st_h, 1.1 * s, if act { GOLD } else { Color::from_rgba(92, 98, 86, 215) });
                    draw_txt_centered(lbl, *tx + *tw * 0.5, st_y + 12.8 * s, 9.6 * s, if act { WHITE } else { LIGHTGRAY }, font);
                    if tap.map(|p| p.x >= *tx && p.x <= *tx + *tw && p.y >= st_y && p.y <= st_y + st_h).unwrap_or(false) {
                        self.country_subtab = tab_i as u8;
                        ui_hit = true;
                    }
                }
                draw_txt(&format!("ПВ: {:.0}", c_pp), dx + dw - 62.0 * s, dy + 245.0 * s, 9.4 * s, GOLD, font);

                if self.country_subtab == 0 {
                let icon_w = 54.0 * s;
                let icon_h = 46.0 * s;
                let icon_gap = 6.0 * s;
                let cards_x0 = dx + 186.0 * s;

                // --- 1. Призыв ---
                let monthly_mp = self.sim.daily_manpower_gain(self.player) * 30.0;
                let r1_y = dy + 253.0 * s;
                draw_rectangle(dx + 10.0 * s, r1_y, 170.0 * s, icon_h, Color::from_rgba(22, 27, 23, 238));
                draw_rectangle_lines(dx + 10.0 * s, r1_y, 170.0 * s, icon_h, 1.0 * s, Color::from_rgba(78, 92, 74, 215));
                draw_txt("ПРИЗЫВ", dx + 17.0 * s, r1_y + 15.0 * s, 10.8 * s, Color::from_rgba(182, 228, 192, 255), font);
                draw_txt(c_con.label(), dx + 17.0 * s, r1_y + 29.0 * s, 10.2 * s, WHITE, font);
                draw_txt(&format!("x{:.2}  +{:.1}K/мес", c_con.manpower_mult(), monthly_mp), dx + 17.0 * s, r1_y + 41.5 * s, 9.0 * s, LIGHTGRAY, font);
                for (i, law) in ConscriptionLaw::all().iter().enumerate() {
                    let bx = cards_x0 + i as f32 * (icon_w + icon_gap);
                    let active = c_con == *law;
                    let clicked = tap.map(|p| p.x >= bx && p.x <= bx + icon_w && p.y >= r1_y && p.y <= r1_y + icon_h).unwrap_or(false);
                    draw_rectangle(bx, r1_y, icon_w, icon_h, if active { Color::from_rgba(58, 66, 44, 250) } else { Color::from_rgba(26, 31, 27, 244) });
                    draw_rectangle(bx, r1_y, icon_w, 2.2 * s, if active { GOLD } else { Color::from_rgba(88, 128, 92, 200) });
                    draw_rectangle_lines(bx, r1_y, icon_w, icon_h, if active { 1.8 * s } else { 1.0 * s }, if active { GOLD } else { Color::from_rgba(88, 94, 78, 215) });
                    draw_conscription_icon(*law, bx + icon_w * 0.5, r1_y + 19.0 * s, 22.0 * s, active);
                    draw_txt_centered(&format!("x{:.2}", law.manpower_mult()), bx + icon_w * 0.5, r1_y + 41.0 * s, 8.8 * s, if active { GOLD } else { LIGHTGRAY }, font);
                    if clicked {
                        self.sim.set_conscription_law(self.player, *law);
                        ui_hit = true;
                    }
                }

                // --- 2. Экономика ---
                let r2_y = r1_y + icon_h + 7.0 * s;
                draw_rectangle(dx + 10.0 * s, r2_y, 170.0 * s, icon_h, Color::from_rgba(22, 27, 23, 238));
                draw_rectangle_lines(dx + 10.0 * s, r2_y, 170.0 * s, icon_h, 1.0 * s, Color::from_rgba(112, 94, 62, 215));
                draw_txt("ЭКОНОМИКА", dx + 17.0 * s, r2_y + 15.0 * s, 10.8 * s, Color::from_rgba(248, 206, 118, 255), font);
                draw_txt(c_eco.label(), dx + 17.0 * s, r2_y + 29.0 * s, 10.2 * s, WHITE, font);
                draw_txt(&format!("Ширп:{:.0}%  Стр.x{:.2}", c_eco.consumer_goods_rate() * 100.0, c_eco.build_speed_mult()), dx + 17.0 * s, r2_y + 41.5 * s, 9.0 * s, LIGHTGRAY, font);
                for (i, law) in EconomyLaw::all().iter().enumerate() {
                    let bx = cards_x0 + i as f32 * (icon_w + icon_gap);
                    let active = c_eco == *law;
                    let clicked = tap.map(|p| p.x >= bx && p.x <= bx + icon_w && p.y >= r2_y && p.y <= r2_y + icon_h).unwrap_or(false);
                    draw_rectangle(bx, r2_y, icon_w, icon_h, if active { Color::from_rgba(68, 58, 34, 250) } else { Color::from_rgba(26, 31, 27, 244) });
                    draw_rectangle(bx, r2_y, icon_w, 2.2 * s, if active { GOLD } else { Color::from_rgba(156, 122, 58, 200) });
                    draw_rectangle_lines(bx, r2_y, icon_w, icon_h, if active { 1.8 * s } else { 1.0 * s }, if active { GOLD } else { Color::from_rgba(88, 94, 78, 215) });
                    draw_economy_icon(*law, bx + icon_w * 0.5, r2_y + 19.0 * s, 22.0 * s, active);
                    draw_txt_centered(&format!("{:.0}%", law.consumer_goods_rate() * 100.0), bx + icon_w * 0.5, r2_y + 41.0 * s, 8.8 * s, if active { GOLD } else { LIGHTGRAY }, font);
                    if clicked {
                        self.sim.set_economy_law(self.player, *law);
                        ui_hit = true;
                    }
                }

                // --- 3. Торговля ---
                let r3_y = r2_y + icon_h + 7.0 * s;
                draw_rectangle(dx + 10.0 * s, r3_y, 170.0 * s, icon_h, Color::from_rgba(22, 27, 23, 238));
                draw_rectangle_lines(dx + 10.0 * s, r3_y, 170.0 * s, icon_h, 1.0 * s, Color::from_rgba(68, 108, 126, 215));
                draw_txt("ТОРГОВЛЯ", dx + 17.0 * s, r3_y + 15.0 * s, 10.8 * s, Color::from_rgba(128, 218, 248, 255), font);
                draw_txt(c_tr.label(), dx + 17.0 * s, r3_y + 29.0 * s, 10.2 * s, WHITE, font);
                draw_txt(&format!("Пр. и стр. x{:.2}", c_tr.prod_mult()), dx + 17.0 * s, r3_y + 41.5 * s, 9.0 * s, LIGHTGRAY, font);
                for (i, law) in TradeLaw::all().iter().enumerate() {
                    let bx = cards_x0 + i as f32 * (icon_w + icon_gap);
                    let active = c_tr == *law;
                    let clicked = tap.map(|p| p.x >= bx && p.x <= bx + icon_w && p.y >= r3_y && p.y <= r3_y + icon_h).unwrap_or(false);
                    draw_rectangle(bx, r3_y, icon_w, icon_h, if active { Color::from_rgba(34, 56, 68, 250) } else { Color::from_rgba(26, 31, 27, 244) });
                    draw_rectangle(bx, r3_y, icon_w, 2.2 * s, if active { GOLD } else { Color::from_rgba(78, 146, 178, 200) });
                    draw_rectangle_lines(bx, r3_y, icon_w, icon_h, if active { 1.8 * s } else { 1.0 * s }, if active { GOLD } else { Color::from_rgba(88, 94, 78, 215) });
                    draw_trade_icon(*law, bx + icon_w * 0.5, r3_y + 19.0 * s, 22.0 * s, active);
                    draw_txt_centered(&format!("x{:.2}", law.prod_mult()), bx + icon_w * 0.5, r3_y + 41.0 * s, 8.8 * s, if active { GOLD } else { LIGHTGRAY }, font);
                    if clicked {
                        self.sim.set_trade_law(self.player, *law);
                        ui_hit = true;
                    }
                }
                } else {
                    // ===== ВКЛАДКА СОВЕТНИКОВ И ОФИЦЕРОВ (С БАФФАМИ И ДЕБАФФАМИ) =====
                    let cw = (dw - 28.0 * s) * 0.5;
                    let ch = 46.5 * s;
                    let cgap = 8.0 * s;
                    let y_start = dy + 255.0 * s;
                    for (i, a) in ADVISORS.iter().enumerate() {
                        let col = if a.is_officer { 1 } else { 0 };
                        let row = i % 3;
                        let cx = dx + 10.0 * s + col as f32 * (cw + cgap);
                        let cy = y_start + row as f32 * (ch + 4.5 * s);
                        let active = self.sim.countries[self.player].advisor_active(i);
                        let can_buy = active || c_pp >= a.cost_pp;
                        let bg = if active {
                            if a.is_officer { Color::from_rgba(44, 54, 36, 250) } else { Color::from_rgba(52, 46, 30, 250) }
                        } else {
                            Color::from_rgba(22, 26, 28, 242)
                        };
                        let border = if active {
                            GOLD
                        } else if a.is_officer {
                            Color::from_rgba(92, 118, 86, 210)
                        } else {
                            Color::from_rgba(128, 108, 72, 210)
                        };
                        draw_rectangle(cx, cy, cw, ch, bg);
                        draw_rectangle(cx, cy, 3.0 * s, ch, if a.is_officer { Color::from_rgba(116, 176, 102, 240) } else { Color::from_rgba(218, 178, 86, 240) });
                        draw_rectangle_lines(cx, cy, cw, ch, if active { 1.6 * s } else { 1.0 * s }, border);

                        // Иконка-портрет (медальон)
                        let ix = cx + 22.0 * s;
                        let iy = cy + ch * 0.5;
                        draw_circle(ix, iy, 14.0 * s, if a.is_officer { Color::from_rgba(32, 46, 30, 255) } else { Color::from_rgba(48, 38, 24, 255) });
                        draw_circle_lines(ix, iy, 14.0 * s, 1.2 * s, if active { GOLD } else { border });
                        if a.is_officer {
                            draw_bat_icon(BattalionKind::Infantry, ix, iy, 15.0 * s);
                        } else {
                            draw_topbar_icon(0, ix, iy, 14.0 * s);
                        }

                        // Название и цена/статус
                        draw_txt(a.name, cx + 41.0 * s, cy + 13.5 * s, 10.0 * s, if active { GOLD } else { WHITE }, font);
                        let badge_txt = if active { "УВОЛИТЬ".to_string() } else { format!("{:.0} ПВ", a.cost_pp) };
                        let badge_col = if active {
                            Color::from_rgba(240, 140, 120, 255)
                        } else if can_buy {
                            Color::from_rgba(155, 225, 165, 255)
                        } else {
                            Color::from_rgba(150, 140, 130, 200)
                        };
                        draw_txt(&badge_txt, cx + cw - 48.0 * s, cy + 13.0 * s, 8.2 * s, badge_col, font);

                        // Бафф (зелёный) и дебафф (красный)
                        draw_txt(&format!("▲ {}", a.buff_txt), cx + 41.0 * s, cy + 27.5 * s, 8.2 * s, Color::from_rgba(118, 226, 132, 255), font);
                        draw_txt(&format!("▼ {}", a.debuff_txt), cx + 41.0 * s, cy + 40.0 * s, 8.2 * s, Color::from_rgba(238, 112, 106, 255), font);

                        if tap.map(|p| p.x >= cx && p.x <= cx + cw && p.y >= cy && p.y <= cy + ch).unwrap_or(false) {
                            let c = &mut self.sim.countries[self.player];
                            if active {
                                c.advisors_mask &= !(1u8 << i);
                            } else if c.pp >= a.cost_pp {
                                c.pp -= a.cost_pp;
                                c.advisors_mask |= 1u8 << i;
                            }
                            ui_hit = true;
                        }
                    }
                    let (t_pp, t_pr, t_xp, t_st, t_ws) = self.sim.countries[self.player].advisor_totals();
                    draw_txt_centered(
                        &format!(
                            "Σ эффектов: ПВ {:+.2}/д  |  Пр-во {:+.0}%  |  Опыт {:+.2}/д  |  Стаб. {:+.2}%/д  |  ВП {:+.2}%/д",
                            t_pp,
                            t_pr * 100.0,
                            t_xp,
                            t_st,
                            t_ws
                        ),
                        dx + dw * 0.5,
                        dy + dh - 21.5 * s,
                        8.4 * s,
                        GOLD,
                        font,
                    );
                }

                draw_txt_centered(
                    "Нажмите на флаг державы в углу, чтобы открыть / закрыть меню страны.",
                    dx + dw * 0.5,
                    dy + dh - 10.0 * s,
                    9.4 * s,
                    GRAY,
                    font,
                );

                // Всплывающая подсказка национальных духов — ПОВЕРХ законов, советников и всех элементов панели!
                if hover_ec || hover_ar {
                    let (t_title, t_mod, t_l1, t_l2, t_col) = if hover_ec {
                        (
                            econ_sp.0,
                            econ_sp.1,
                            "Снимайте дебаффы и усиливайте промышленность",
                            "через ветку «ЭКОНОМИКА» в национальных фокусах.",
                            ec_col,
                        )
                    } else {
                        (
                            army_sp.0,
                            army_sp.1,
                            "Реформируйте генеральный штаб и армию",
                            "через ветку «АРМИЯ» в национальных фокусах.",
                            ar_col,
                        )
                    };
                    let tw = 278.0 * s;
                    let th = 56.0 * s;
                    let tx = (if hover_ec { eix } else { aix }).min(dx + dw - tw - 8.0 * s);
                    let ty = eiy + eiz + 4.0 * s;
                    draw_rectangle(tx + 2.0 * s, ty + 2.0 * s, tw, th, Color::from_rgba(0, 0, 0, 145));
                    draw_rectangle(tx, ty, tw, th, Color::from_rgba(12, 16, 22, 254));
                    draw_rectangle_lines(tx, ty, tw, th, 1.5 * s, t_col);
                    draw_txt(&format!("{} ({})", t_title, t_mod), tx + 9.0 * s, ty + 16.5 * s, 10.4 * s, t_col, font);
                    draw_txt(t_l1, tx + 9.0 * s, ty + 33.0 * s, 8.6 * s, LIGHTGRAY, font);
                    draw_txt(t_l2, tx + 9.0 * s, ty + 46.0 * s, 8.6 * s, LIGHTGRAY, font);
                }
            }
            // ===== ВКЛАДКА 6: ДИПЛОМАТИЯ С ЧУЖОЙ СТРАНОЙ (ПРАВИТЕЛЬ + ОТНОШЕНИЯ + ЦЕЛЬ ВОЙНЫ + МИР) =====
            else if self.active_tab == 6 && self.sim.peace_conf.is_none() {
                if let Some(tid) = self.diplomacy_target.filter(|&t| t != self.player && t < self.sim.countries.len()) {
                    let dx = 10.0 * s;
                    let dy = 66.0 * s;
                    let dw = 462.0 * s;
                    let dh = 386.0 * s;
                    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(18, 22, 28, 248));
                    draw_rectangle_lines(dx, dy, dw, dh, 1.6 * s, GOLD);

                    let (t_tag, t_name, t_col, t_overlord, t_aut, t_aut_pts) = {
                        let tc = &self.sim.countries[tid];
                        (tc.tag, tc.name, tc.color, tc.overlord, tc.autonomy, tc.autonomy_pts)
                    };
                    let my_overlord = self.sim.countries[self.player].overlord;
                    let my_aut = self.sim.countries[self.player].autonomy;
                    let my_aut_pts = self.sim.countries[self.player].autonomy_pts;
                    let is_my_subject = t_overlord == Some(self.player);
                    let is_my_overlord = my_overlord == Some(tid);
                    let same_bloc = self.sim.are_same_imperial_bloc(self.player, tid);
                    let t_subs_cnt = self.sim.subjects_of(tid).len();
                    let (t_trib_c, t_trib_m) = self.sim.factory_tribute_to_overlord(tid);
                    let (my_trib_c, my_trib_m) = self.sim.factory_tribute_to_overlord(self.player);
                    let (leader_name, ideology, spirit_title) = country_leader_info(t_tag, t_name);
                    let (t_civ, t_mil) = self.sim.country_factories(tid);
                    let t_divs = self.sim.divisions.iter().filter(|d| d.owner == tid).count();

                    let at_war = self.sim.is_at_war(self.player, tid);
                    let allied = self.sim.are_allies(self.player, tid);
                    let has_nap = self.sim.has_nap(self.player, tid);
                    let guaranteeing = self.sim.is_guaranteeing(self.player, tid);
                    let t_alliance = self.sim.country_alliance(tid);
                    let my_alliance = self.sim.country_alliance(self.player);
                    let t_guarantors = self.sim.guarantors_of(tid);
                    let t_enemies = self.sim.country_enemies(tid);
                    let my_enemies = self.sim.country_enemies(self.player);
                    let rel = self.sim.get_relation(self.player, tid);
                    let improving = self.sim.is_improving_relations(self.player, tid);
                    let my_just = self.sim.get_justification(self.player, tid).cloned();
                    let enemy_just = self.sim.get_justification(tid, self.player).cloned();
                    let has_wg = self.sim.has_war_goal(self.player, tid);
                    let wg_days = self.sim.war_goal_days_left(self.player, tid).unwrap_or(0);
                    let my_ws = self.sim.total_side_war_score(self.player, tid);

                    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 25.0 * s, Color::from_rgba(28, 34, 42, 248));
                    draw_rectangle(dx + 8.0 * s, dy + 5.5 * s, 18.0 * s, 18.0 * s, Color::from_rgba(t_col[0], t_col[1], t_col[2], 255));
                    draw_rectangle_lines(dx + 8.0 * s, dy + 5.5 * s, 18.0 * s, 18.0 * s, 1.0 * s, GOLD);
                    draw_txt(&format!("{} [{}]", t_name, t_tag), dx + 32.0 * s, dy + 18.5 * s, 13.8 * s, GOLD, font);
                    if ui_button(dx + dw - 32.0 * s, dy + 4.0 * s, 26.0 * s, 20.0 * s, " X", false, s, tap, font) {
                        self.active_tab = 0;
                        self.diplomacy_target = None;
                        ui_hit = true;
                    }

                    let port_x = dx + 10.0 * s;
                    let port_y = dy + 32.0 * s;
                    let port_w = 102.0 * s;
                    let port_h = 118.0 * s;
                    draw_leader_portrait(&mut self.portraits, port_x, port_y, port_w, port_h, t_col, t_tag);
                    draw_rectangle(port_x, port_y + port_h - 17.0 * s, port_w, 17.0 * s, Color::from_rgba(12, 15, 20, 232));
                    draw_txt(&short_name(leader_name, 14), port_x + 4.0 * s, port_y + port_h - 4.5 * s, 10.0 * s, WHITE, font);

                    let fx0 = dx + 120.0 * s;
                    let fy0 = dy + 32.0 * s;
                    let fw0 = dw - 130.0 * s;
                    draw_rectangle(fx0, fy0, fw0, 56.0 * s, Color::from_rgba(24, 28, 36, 245));
                    let al_accent = t_alliance
                        .map(|ia| {
                            let c = self.sim.alliances[ia].color;
                            Color::from_rgba(c[0], c[1], c[2], 255)
                        })
                        .unwrap_or(GRAY);
                    draw_rectangle(fx0, fy0, fw0, 17.0 * s, Color::from_rgba(36, 40, 48, 245));
                    draw_rectangle_lines(fx0, fy0, fw0, 56.0 * s, 1.3 * s, al_accent);
                    draw_txt("АЛЬЯНС И ОТНОШЕНИЯ", fx0 + 8.0 * s, fy0 + 12.5 * s, 10.0 * s, GOLD, font);
                    let rel_col = if rel >= 20 {
                        Color::from_rgba(108, 236, 134, 255)
                    } else if rel <= -20 {
                        Color::from_rgba(244, 106, 98, 255)
                    } else {
                        Color::from_rgba(220, 224, 230, 255)
                    };
                    draw_txt(&format!("ОТН: {:+}", rel), fx0 + fw0 - 74.0 * s, fy0 + 12.5 * s, 10.5 * s, rel_col, font);

                    let al_title = if let Some(ov) = t_overlord {
                        format!("{} держ. {} ({})", t_aut.label(), self.sim.countries[ov].tag, short_name(self.sim.countries[ov].name, 14))
                    } else if let Some(ia) = t_alliance {
                        if t_subs_cnt > 0 {
                            format!("{} | {} субъект.", self.sim.alliances[ia].name, t_subs_cnt)
                        } else {
                            self.sim.alliances[ia].name.clone()
                        }
                    } else if t_subs_cnt > 0 {
                        format!("Метрополия ({} суб.)", t_subs_cnt)
                    } else {
                        "Не состоит в альянсе".to_string()
                    };
                    draw_txt(&short_name(&al_title, 34), fx0 + 8.0 * s, fy0 + 32.0 * s, 11.4 * s, if t_overlord.is_some() { GOLD } else { al_accent }, font);

                    let mut badges = Vec::new();
                    if is_my_subject { badges.push("ВАШ СУБЪЕКТ"); }
                    if is_my_overlord { badges.push("ВАШ СЮЗЕРЕН"); }
                    if !is_my_subject && !is_my_overlord && same_bloc { badges.push("ОДНА ИМПЕРИЯ"); }
                    if at_war { badges.push("ВОЙНА"); }
                    if allied { badges.push("СОЮЗНИК"); }
                    if has_nap { badges.push("ПАКТ"); }
                    if guaranteeing { badges.push("ГАРАНТИЯ"); }
                    if has_wg { badges.push("ЦЕЛЬ ВОЙНЫ"); }
                    let badge_txt = if badges.is_empty() {
                        "Нейтральные отношения".to_string()
                    } else {
                        badges.join(" | ")
                    };
                    let badge_col = if at_war {
                        RED
                    } else if has_wg {
                        ORANGE
                    } else if allied {
                        Color::from_rgba(110, 235, 138, 255)
                    } else if has_nap || guaranteeing {
                        Color::from_rgba(120, 215, 248, 255)
                    } else {
                        LIGHTGRAY
                    };
                    draw_txt(&short_name(&badge_txt, 40), fx0 + 8.0 * s, fy0 + 49.0 * s, 10.2 * s, badge_col, font);

                    let sy0 = dy + 93.0 * s;
                    draw_rectangle(fx0, sy0, fw0, 57.0 * s, Color::from_rgba(22, 28, 36, 242));
                    draw_rectangle_lines(fx0, sy0, fw0, 57.0 * s, 1.0 * s, Color::from_rgba(74, 84, 98, 230));
                    draw_txt(&format!("Строй: {}", ideology), fx0 + 8.0 * s, sy0 + 16.0 * s, 11.0 * s, Color::from_rgba(160, 215, 250, 255), font);
                    draw_txt(&format!("Нац. дух: «{}»", spirit_title), fx0 + 8.0 * s, sy0 + 33.0 * s, 11.0 * s, Color::from_rgba(245, 205, 115, 255), font);
                    draw_txt(
                        &format!("Дивизий: {}  |  Фабрик: {}  |  Воен. зав.: {}", t_divs, t_civ, t_mil),
                        fx0 + 8.0 * s,
                        sy0 + 49.0 * s,
                        10.6 * s,
                        LIGHTGRAY,
                        font,
                    );

                    draw_line(dx + 8.0 * s, dy + 158.0 * s, dx + dw - 8.0 * s, dy + 158.0 * s, 1.0 * s, DARKGRAY);
                    draw_txt("ДИПЛОМАТИЯ", dx + 10.0 * s, dy + 174.0 * s, 12.2 * s, GOLD, font);
                    draw_txt(
                        &format!("Ваша ПВ: {:.0}", self.sim.countries[self.player].pp),
                        dx + dw - 102.0 * s,
                        dy + 174.0 * s,
                        11.2 * s,
                        Color::from_rgba(222, 186, 98, 255),
                        font,
                    );

                    let bw2 = (dw - 26.0 * s) * 0.5;
                    let bh_d = 35.0 * s;

                    let r1_y = dy + 182.0 * s;
                    let r2_y = dy + 223.0 * s;
                    let r3_y = dy + 264.0 * s;
                    if is_my_subject {
                        let can_low = t_aut.lower().is_some();
                        let low_lbl = match t_aut.lower() {
                            Some(nx) => format!("ПОНИЗ. -> {} (60)", short_name(nx.label(), 8)),
                            None => "МИН. АВТОНОМИЯ".to_string(),
                        };
                        if ui_button(dx + 10.0 * s, r1_y, bw2, bh_d, &low_lbl, can_low && self.sim.countries[self.player].pp >= 60.0, s, tap, font) {
                            self.sim.lower_autonomy(self.player, tid);
                            ui_hit = true;
                        }
                        let can_anx = t_aut == AutonomyLevel::Puppet;
                        let anx_lbl = if can_anx { "АННЕКСИРОВАТЬ (150)" } else { "АННЕКСИЯ (нуж. марион.)" };
                        if ui_button(dx + 16.0 * s + bw2, r1_y, bw2, bh_d, anx_lbl, can_anx && self.sim.countries[self.player].pp >= 150.0, s, tap, font) {
                            if self.sim.annex_subject(self.player, tid) {
                                self.active_tab = 0;
                                self.diplomacy_target = None;
                            }
                            ui_hit = true;
                        }
                        let imp_lbl = if improving { "СТОП УЛУЧШ. (+2/д)" } else { "УЛУЧШ. ОТНОШ. (10 ПВ)" };
                        if ui_button(dx + 10.0 * s, r2_y, bw2, bh_d, imp_lbl, improving, s, tap, font) {
                            self.sim.toggle_improve_relations(self.player, tid);
                            ui_hit = true;
                        }
                        draw_rectangle(dx + 16.0 * s + bw2, r2_y, bw2, bh_d, Color::from_rgba(24, 30, 38, 228));
                        draw_txt(
                            &format!("Дань: +{}/+{} фаб. | Авт: {:.0}", t_trib_c, t_trib_m, t_aut_pts),
                            dx + 22.0 * s + bw2,
                            r2_y + 22.0 * s,
                            10.6 * s,
                            GOLD,
                            font,
                        );
                        draw_rectangle(dx + 10.0 * s, r3_y, dw - 20.0 * s, 33.0 * s, Color::from_rgba(24, 32, 28, 232));
                        draw_txt(
                            "Субъект автоматически вступает в ваши войны и делится снабжением.",
                            dx + 16.0 * s,
                            r3_y + 20.0 * s,
                            10.2 * s,
                            Color::from_rgba(148, 228, 168, 255),
                            font,
                        );
                    } else if is_my_overlord {
                        let up_lbl = if let Some(nx) = my_aut.raise() {
                            format!("ПОВЫС. -> {} (80)", short_name(nx.label(), 8))
                        } else {
                            "НЕЗАВИСИМОСТЬ (80)".to_string()
                        };
                        if ui_button(dx + 10.0 * s, r1_y, bw2, bh_d, &up_lbl, self.sim.countries[self.player].pp >= 80.0, s, tap, font) {
                            self.sim.request_autonomy_up(self.player);
                            ui_hit = true;
                        }
                        let imp_lbl = if improving { "СТОП УЛУЧШ. (+2/д)" } else { "УЛУЧШ. ОТНОШ. (10 ПВ)" };
                        if ui_button(dx + 16.0 * s + bw2, r1_y, bw2, bh_d, imp_lbl, improving, s, tap, font) {
                            self.sim.toggle_improve_relations(self.player, tid);
                            ui_hit = true;
                        }
                        draw_rectangle(dx + 10.0 * s, r2_y, dw - 20.0 * s, bh_d, Color::from_rgba(24, 30, 38, 228));
                        draw_txt(
                            &format!("Статус: {}  |  Дань: -{}/-{} фаб.  |  Очки авт.: {:.0}/1000", my_aut.label(), my_trib_c, my_trib_m, my_aut_pts),
                            dx + 16.0 * s,
                            r2_y + 22.0 * s,
                            10.6 * s,
                            GOLD,
                            font,
                        );
                        draw_rectangle(dx + 10.0 * s, r3_y, dw - 20.0 * s, 33.0 * s, Color::from_rgba(24, 30, 38, 228));
                        draw_txt(
                            "Сюзерен защищает вас в войне; поднимите статус выше доминиона для свободы.",
                            dx + 16.0 * s,
                            r3_y + 20.0 * s,
                            10.0 * s,
                            Color::from_rgba(160, 215, 250, 255),
                            font,
                        );
                    } else if at_war {
                        if ui_button(
                            dx + 10.0 * s,
                            r1_y,
                            bw2,
                            bh_d,
                            &format!("МИРН. КОНФ. ({:.0} очк.)", my_ws),
                            true,
                            s,
                            tap,
                            font,
                        ) {
                            self.sim.open_peace_conference(self.player, tid, false);
                            self.paused = true;
                            self.active_tab = 0;
                            ui_hit = true;
                        }
                        if ui_button(dx + 16.0 * s + bw2, r1_y, bw2, bh_d, "БЕЛЫЙ МИР (без анн.)", false, s, tap, font) {
                            self.sim.make_peace_paid(self.player, tid);
                            ui_hit = true;
                        }
                    } else {
                        if has_wg {
                            if ui_button(dx + 10.0 * s, r1_y, bw2, bh_d, "ОБЪЯВИТЬ ВОЙНУ!", true, s, tap, font) {
                                self.sim.declare_war_paid(self.player, tid);
                                ui_hit = true;
                            }
                        } else if let Some(j) = &my_just {
                            let lbl = format!("ОТМ. ОПРАВД. ({}/{}д)", j.days_done, j.days_total);
                            if ui_button(dx + 10.0 * s, r1_y, bw2, bh_d - 5.0 * s, &lbl, true, s, tap, font) {
                                self.sim.cancel_war_goal(self.player, tid);
                                ui_hit = true;
                            }
                            let frac = (j.days_done as f32 / j.days_total.max(1) as f32).clamp(0.0, 1.0);
                            draw_rectangle(dx + 10.0 * s, r1_y + bh_d - 4.0 * s, bw2, 4.0 * s, Color::from_rgba(38, 42, 50, 255));
                            draw_rectangle(dx + 10.0 * s, r1_y + bh_d - 4.0 * s, bw2 * frac, 4.0 * s, Color::from_rgba(244, 134, 48, 255));
                        } else if ui_button(dx + 10.0 * s, r1_y, bw2, bh_d, "ОПРАВДАТЬ ВОЙНУ (30)", false, s, tap, font) {
                            self.sim.start_war_goal(self.player, tid);
                            ui_hit = true;
                        }

                        let nap_lbl = if has_nap { "РАЗОРВАТЬ ПАКТ" } else { "ПАКТ О НЕНАП. (15 ПВ)" };
                        if ui_button(dx + 16.0 * s + bw2, r1_y, bw2, bh_d, nap_lbl, has_nap, s, tap, font) {
                            self.sim.toggle_nap(self.player, tid);
                            ui_hit = true;
                        }
                    }

                    if !is_my_subject && !is_my_overlord {
                    let al_btn_lbl = if allied {
                        "ВЫЙТИ ИЗ АЛЬЯНСА"
                    } else if my_alliance.is_some() && t_alliance.is_none() {
                        "ПРИГЛАСИТЬ В СОЮЗ (25)"
                    } else if my_alliance.is_none() && t_alliance.is_some() {
                        "ВСТУПИТЬ В АЛЬЯНС (25)"
                    } else {
                        "ВОЕННЫЙ СОЮЗ (25 ПВ)"
                    };
                    if ui_button(dx + 10.0 * s, r2_y, bw2, bh_d, al_btn_lbl, allied, s, tap, font) {
                        if allied {
                            self.sim.leave_alliance(self.player);
                        } else {
                            self.sim.form_or_join_alliance(self.player, tid);
                        }
                        ui_hit = true;
                    }
                    let gar_lbl = if guaranteeing { "ОТОЗВАТЬ ГАРАНТИЮ" } else { "ГАРАНТИР. НЕЗАВ. (25)" };
                    if ui_button(dx + 16.0 * s + bw2, r2_y, bw2, bh_d, gar_lbl, guaranteeing, s, tap, font) {
                        self.sim.toggle_guarantee(self.player, tid);
                        ui_hit = true;
                    }

                    if allied {
                        let can_call = !my_enemies.is_empty();
                        if ui_button(dx + 10.0 * s, r3_y, bw2, 33.0 * s, "ПРИЗВАТЬ В ВОЙНУ", can_call, s, tap, font) {
                            self.sim.call_ally_to_war(self.player, tid);
                            ui_hit = true;
                        }
                        let can_join = !t_enemies.is_empty();
                        if ui_button(dx + 16.0 * s + bw2, r3_y, bw2, 33.0 * s, "ВСТУПИТЬ В ВОЙНУ", can_join, s, tap, font) {
                            self.sim.join_ally_war(self.player, tid);
                            ui_hit = true;
                        }
                    } else if !at_war {
                        let imp_lbl = if improving { "СТОП УЛУЧШ. (+2/д)" } else { "УЛУЧШ. ОТНОШ. (10 ПВ)" };
                        if ui_button(dx + 10.0 * s, r3_y, bw2, 33.0 * s, imp_lbl, improving, s, tap, font) {
                            self.sim.toggle_improve_relations(self.player, tid);
                            ui_hit = true;
                        }
                        draw_rectangle(dx + 16.0 * s + bw2, r3_y, bw2, 33.0 * s, Color::from_rgba(24, 30, 38, 228));
                        let hint_txt = if has_wg {
                            format!("Цель готова: ост. {} дн.", wg_days)
                        } else if rel < 20 {
                            "Союз: отн. +20 | Пакт: -25".to_string()
                        } else {
                            "Можно заключить союз!".to_string()
                        };
                        let hint_col = if has_wg {
                            ORANGE
                        } else if rel >= 20 {
                            Color::from_rgba(110, 235, 138, 255)
                        } else {
                            LIGHTGRAY
                        };
                        draw_txt(&hint_txt, dx + 22.0 * s + bw2, r3_y + 21.0 * s, 10.5 * s, hint_col, font);
                    } else {
                        let occ_cnt = self
                            .sim
                            .war_occupations
                            .iter()
                            .filter(|&&(_, orig, occ)| orig == tid && (occ == self.player || self.sim.are_allies(self.player, occ)))
                            .count();
                        let owned_left = self.sim.country_prov_count(tid);
                        let prewar = (occ_cnt + owned_left).max(1);
                        draw_rectangle(dx + 10.0 * s, r3_y, dw - 20.0 * s, 32.0 * s, Color::from_rgba(34, 24, 24, 235));
                        draw_txt(
                            &format!(
                                "Очки завоевания: {:.0}  |  Захвачено регионов: {}/{} (капит. при 65%)",
                                my_ws, occ_cnt, prewar
                            ),
                            dx + 16.0 * s,
                            r3_y + 20.0 * s,
                            10.6 * s,
                            GOLD,
                            font,
                        );
                    }

                    }

                    draw_line(dx + 8.0 * s, dy + 306.0 * s, dx + dw - 8.0 * s, dy + 306.0 * s, 1.0 * s, DARKGRAY);
                    let gar_names: Vec<&str> = t_guarantors.iter().map(|&g| self.sim.countries[g].tag).collect();
                    let gar_line = if gar_names.is_empty() {
                        "Гаранты независимости: нет".to_string()
                    } else {
                        format!("Гаранты независимости: {}", gar_names.join(", "))
                    };
                    draw_txt(&gar_line, dx + 10.0 * s, dy + 324.0 * s, 11.0 * s, Color::from_rgba(128, 218, 248, 255), font);

                    let war_names: Vec<&str> = t_enemies.iter().map(|&e| self.sim.countries[e].tag).collect();
                    let war_line = if war_names.is_empty() {
                        "В состоянии войны: мирное время".to_string()
                    } else {
                        format!("Воюет против: {}", war_names.join(", "))
                    };
                    draw_txt(
                        &war_line,
                        dx + 10.0 * s,
                        dy + 342.0 * s,
                        11.0 * s,
                        if war_names.is_empty() { LIGHTGRAY } else { Color::from_rgba(245, 115, 105, 255) },
                        font,
                    );
                    if let Some(ej) = enemy_just {
                        draw_txt(
                            &format!("ТРЕВОГА! {} оправдывает войну против нас ({}/{}д)!", t_tag, ej.days_done, ej.days_total),
                            dx + 10.0 * s,
                            dy + 360.0 * s,
                            10.6 * s,
                            Color::from_rgba(255, 110, 96, 255),
                            font,
                        );
                    } else {
                        draw_txt(
                            "Для объявления войны сначала оправдайте цель (30 ПВ). Союз: отн. +20.",
                            dx + 10.0 * s,
                            dy + 360.0 * s,
                            10.0 * s,
                            GRAY,
                            font,
                        );
                    }
                    draw_txt(
                        "Нажмите X или свою провинцию, чтобы закрыть окно дипломатии.",
                        dx + 10.0 * s,
                        dy + 377.0 * s,
                        9.6 * s,
                        GRAY,
                        font,
                    );
                } else {
                    self.active_tab = 0;
                    self.diplomacy_target = None;
                }
            }
        } else {
            if ui_button(rx_top + 10.0 * s, 31.0 * s, 237.0 * s, 23.0 * s, "▶ СТАРТ 1910 (ПАУЗА)", true, s, tap, font) {
                self.screen = AppScreen::InGame;
                self.menu_modal = MenuModal::None;
                self.started = true;
                self.paused = true;
                self.hour_accum = 0.0;
                ui_hit = true;
            }
            draw_rectangle(sw * 0.5 - 296.0 * s, 68.0 * s, 592.0 * s, 30.0 * s, Color::from_rgba(18, 22, 28, 232));
            draw_rectangle_lines(sw * 0.5 - 296.0 * s, 68.0 * s, 592.0 * s, 30.0 * s, 1.2 * s, Color::from_rgba(168, 138, 72, 210));
            if ui_button(sw * 0.5 - 290.0 * s, 71.0 * s, 128.0 * s, 24.0 * s, "◀ МЕНЮ СТРАН", false, s, tap, font) {
                self.country_select_modal = true;
                ui_hit = true;
            }
            draw_txt("Нажмите на ЛЮБУЮ страну на карте, затем СТАРТ 1910", sw * 0.5 - 152.0 * s, 88.0 * s, 14.2 * s, GOLD, font);
        }

        if self.started && self.frontline_mode {
            draw_rectangle(sw * 0.5 - 250.0 * s, 68.0 * s, 500.0 * s, 28.0 * s, Color::from_rgba(68, 46, 18, 240));
            draw_rectangle_lines(sw * 0.5 - 250.0 * s, 68.0 * s, 500.0 * s, 28.0 * s, 1.6 * s, GOLD);
            draw_txt("ЛИНИЯ ФРОНТА: НАЖМИТЕ НА СОСЕДНЮЮ СТРАНУ НА КАРТЕ", sw * 0.5 - 234.0 * s, 87.0 * s, 14.2 * s, GOLD, font);
        } else if self.started && self.order_mode {
            draw_rectangle(sw * 0.5 - 245.0 * s, 68.0 * s, 490.0 * s, 28.0 * s, Color::from_rgba(24, 58, 32, 235));
            draw_rectangle_lines(sw * 0.5 - 245.0 * s, 68.0 * s, 490.0 * s, 28.0 * s, 1.5 * s, GREEN);
            draw_txt("НАЖМИТЕ НА ЛЮБОЙ РЕГИОН НА КАРТЕ ДЛЯ МАРША / АТАКИ", sw * 0.5 - 230.0 * s, 87.0 * s, 14.0 * s, WHITE, font);
        }

        let (min_zoom, max_zoom) = self.zoom_bounds();
        if self.active_tab != 7 && self.active_tab != 9 {
            if ui_button(sw - 46.0 * s, 72.0 * s, 38.0 * s, 38.0 * s, " +", false, s, tap, font) {
                self.zoom = (self.zoom * 1.28).clamp(min_zoom, max_zoom);
                ui_hit = true;
            }
            if ui_button(sw - 46.0 * s, 116.0 * s, 38.0 * s, 38.0 * s, " -", false, s, tap, font) {
                self.zoom = (self.zoom * 0.78).clamp(min_zoom, max_zoom);
                ui_hit = true;
            }
        }

        // Нижняя левая панель выбранного региона в стиле Hearts of Iron IV (иконки вместо длинных строк)
        if self.active_tab == 0 && self.sim.peace_conf.is_none() {
            if let Some(pid) = self.selected_prov {
                let px = 10.0 * s;
                let pw = 346.0 * s;
                let ph = 238.0 * s;
                let py = sh - ph - 10.0 * s;
                draw_hoi4_frame(px, py, pw, ph, s);

                let (p_name, owner, p_terrain, p_civ, p_mil, p_dock, p_air, p_used, p_cap, p_inf, p_fort, p_coastal, p_sup, p_core, p_res, p_comp, p_gfill, p_cores) = {
                    let p = &self.sim.provinces[pid];
                    (
                        p.name,
                        p.owner,
                        p.terrain,
                        p.civ_factories,
                        p.mil_factories,
                        p.dockyards,
                        p.airbase,
                        p.used_slots(),
                        p.total_slots(),
                        p.infrastructure,
                        p.forts,
                        p.coastal,
                        p.supplied,
                        p.is_core(p.owner),
                        p.resistance,
                        p.compliance,
                        p.garrison_fill,
                        p.cores.clone(),
                    )
                };
                let q_fac = self.sim.queued_factory_slots(owner, pid);
                let q_inf = self.sim.queued_kind_count(owner, pid, BuildKind::Infrastructure) as u32;
                let q_air = self.sim.queued_kind_count(owner, pid, BuildKind::Airbase) as u32;
                let q_fort = self.sim.queued_kind_count(owner, pid, BuildKind::Fort) as u32;
                let free_slots = self.sim.free_building_slots(owner, pid);
                let divs_here = self.sim.divisions.iter().filter(|d| d.province == pid && d.owner == owner).count();
                let battle_info = self.sim.province_battle_info(pid);
                let owner_col = self.sim.countries[owner].color;
                let owner_tag = self.sim.countries[owner].tag;

                // Компактная полоска исторических ресурсов провинции над карточкой (1910: 6 ресурсов)
                let (p_coal, p_oil, p_iron, p_rub, p_tung, p_alum) = {
                    let p = &self.sim.provinces[pid];
                    (p.coal, p.oil, p.iron, p.rubber, p.tungsten, p.aluminum)
                };
                if p_coal > 0 || p_oil > 0 || p_iron > 0 || p_rub > 0 || p_tung > 0 || p_alum > 0 {
                    let ry_res = py - 21.0 * s;
                    draw_rectangle(px, ry_res, pw, 19.0 * s, Color::from_rgba(16, 20, 24, 244));
                    draw_rectangle_lines(px, ry_res, pw, 19.0 * s, 1.0 * s, Color::from_rgba(148, 122, 68, 220));
                    let mut rx_cur = px + 6.0 * s;
                    draw_txt("РЕС:", rx_cur, ry_res + 13.0 * s, 8.8 * s, GOLD, font);
                    rx_cur += 29.0 * s;
                    for (lbl, val, col) in [
                        ("УГ", p_coal, Color::from_rgba(232, 186, 98, 255)),
                        ("НФ", p_oil, Color::from_rgba(248, 214, 102, 255)),
                        ("ЖЛ", p_iron, Color::from_rgba(162, 214, 242, 255)),
                        ("КЧ", p_rub, Color::from_rgba(116, 232, 148, 255)),
                        ("ВЛ", p_tung, Color::from_rgba(212, 178, 248, 255)),
                        ("АЛ", p_alum, Color::from_rgba(148, 224, 248, 255)),
                    ] {
                        if val > 0 {
                            let tag = format!("{}:{}", lbl, val);
                            let bw = 47.0 * s;
                            draw_rectangle(rx_cur, ry_res + 2.5 * s, bw, 14.0 * s, Color::from_rgba(28, 34, 42, 240));
                            draw_rectangle_lines(rx_cur, ry_res + 2.5 * s, bw, 14.0 * s, 0.8 * s, col);
                            draw_txt_centered(&tag, rx_cur + bw * 0.5, ry_res + 12.6 * s, 8.8 * s, col, font);
                            rx_cur += bw + 3.0 * s;
                        }
                    }
                }

                // Шапка карточки
                draw_rectangle(px + 3.0 * s, py + 3.0 * s, pw - 6.0 * s, 25.0 * s, Color::from_rgba(26, 32, 26, 250));
                draw_line(px + 3.0 * s, py + 28.0 * s, px + pw - 3.0 * s, py + 28.0 * s, 1.3 * s, Color::from_rgba(168, 138, 72, 235));
                draw_txt(&short_name(p_name, 26), px + 10.0 * s, py + 20.5 * s, 13.5 * s, GOLD, font);
                let badge_bg = if p_core { Color::from_rgba(34, 72, 42, 240) } else { Color::from_rgba(116, 62, 24, 240) };
                let badge_col = if p_core { Color::from_rgba(132, 236, 152, 255) } else { ORANGE };
                draw_rectangle(px + pw - 54.0 * s, py + 6.5 * s, 46.0 * s, 17.5 * s, badge_bg);
                draw_rectangle_lines(px + pw - 54.0 * s, py + 6.5 * s, 46.0 * s, 17.5 * s, 1.0 * s, badge_col);
                draw_txt_centered(if p_core { "НАЦ." } else { "ОКК." }, px + pw - 31.0 * s, py + 18.8 * s, 9.8 * s, badge_col, font);

                // ===== ЛЕВАЯ КОЛОНКА (флаги, мини-арт местности, 3 полоски с иконками) =====
                let lx = px + 6.0 * s;
                let lw = 108.0 * s;

                // Владелец и нац. корки/претензии
                draw_rectangle(lx, py + 32.0 * s, lw, 36.0 * s, Color::from_rgba(20, 25, 21, 242));
                draw_rectangle_lines(lx, py + 32.0 * s, lw, 36.0 * s, 1.0 * s, Color::from_rgba(88, 92, 76, 220));
                draw_txt("Влад.", lx + 5.0 * s, py + 43.0 * s, 8.8 * s, Color::from_rgba(204, 202, 188, 235), font);
                draw_country_flag_box(lx + 4.0 * s, py + 45.5 * s, 46.0 * s, 19.0 * s, owner_col, owner_tag, false, s, font);

                draw_line(lx + 53.0 * s, py + 34.0 * s, lx + 53.0 * s, py + 66.0 * s, 1.0 * s, Color::from_rgba(72, 76, 66, 200));
                draw_txt("Кор.", lx + 57.0 * s, py + 43.0 * s, 8.8 * s, Color::from_rgba(204, 202, 188, 235), font);
                for (ci, &core_cid) in p_cores.iter().take(2).enumerate() {
                    if core_cid < self.sim.countries.len() {
                        let ccol = self.sim.countries[core_cid].color;
                        let ctag = self.sim.countries[core_cid].tag;
                        let fw = if p_cores.len() == 1 { 46.0 * s } else { 22.5 * s };
                        draw_country_flag_box(
                            lx + 56.5 * s + ci as f32 * 24.5 * s,
                            py + 45.5 * s,
                            fw,
                            19.0 * s,
                            ccol,
                            ctag,
                            core_cid == owner,
                            s,
                            font,
                        );
                    }
                }

                // Процедурная мини-картинка местности
                draw_terrain_preview(lx, py + 72.0 * s, lw, 54.0 * s, p_terrain, p_coastal, p_sup, s, font);

                // 3 компактные строки показателей с иконками
                let row_y0 = py + 130.0 * s;
                if !p_core {
                    let bar_rows: [(u8, f32, Color); 3] = [
                        (0, p_res / 100.0, if p_res >= 40.0 { Color::from_rgba(232, 86, 74, 255) } else { Color::from_rgba(238, 168, 68, 255) }),
                        (1, p_comp / 100.0, Color::from_rgba(88, 186, 238, 255)),
                        (2, p_gfill, Color::from_rgba(104, 212, 118, 255)),
                    ];
                    for (ri, (ik, ratio, bcol)) in bar_rows.iter().enumerate() {
                        let ry = row_y0 + ri as f32 * 20.0 * s;
                        draw_rectangle(lx, ry, lw, 17.5 * s, Color::from_rgba(20, 25, 21, 240));
                        draw_rectangle_lines(lx, ry, lw, 17.5 * s, 0.9 * s, Color::from_rgba(74, 80, 68, 210));
                        match ik {
                            0 => draw_fist_icon(lx + 9.5 * s, ry + 8.8 * s, 11.5 * s, *bcol),
                            1 => draw_mini_flag_icon(lx + 9.5 * s, ry + 8.8 * s, 11.5 * s, *bcol),
                            _ => draw_bat_icon(BattalionKind::Infantry, lx + 9.5 * s, ry + 8.8 * s, 12.5 * s),
                        }
                        let bx = lx + 20.0 * s;
                        let bw = lw - 52.0 * s;
                        draw_rectangle(bx, ry + 5.2 * s, bw, 7.2 * s, Color::from_rgba(12, 14, 14, 230));
                        draw_rectangle(bx, ry + 5.2 * s, bw * ratio.clamp(0.0, 1.0), 7.2 * s, *bcol);
                        draw_txt(&format!("{:.0}%", ratio * 100.0), bx + bw + 3.0 * s, ry + 12.2 * s, 9.2 * s, WHITE, font);
                    }
                } else {
                    let def_pct = ((terrain_defense_bonus(p_terrain) - 1.0) * 100.0 + p_fort as f32 * 12.0).round() as u32;
                    let stat_rows: [(u8, String, Color); 3] = [
                        (0, format!("Див.: {}", divs_here), Color::from_rgba(222, 236, 214, 255)),
                        (1, if p_coastal { "Вых. к морю".to_string() } else { "Суша".to_string() }, if p_coastal { Color::from_rgba(88, 224, 218, 255) } else { Color::from_rgba(156, 206, 152, 255) }),
                        (2, format!("Защ.: +{}%", def_pct), Color::from_rgba(232, 204, 118, 255)),
                    ];
                    for (ri, (ik, txt, tcol)) in stat_rows.iter().enumerate() {
                        let ry = row_y0 + ri as f32 * 20.0 * s;
                        draw_rectangle(lx, ry, lw, 17.5 * s, Color::from_rgba(20, 25, 21, 240));
                        draw_rectangle_lines(lx, ry, lw, 17.5 * s, 0.9 * s, Color::from_rgba(74, 80, 68, 210));
                        match ik {
                            0 => draw_bat_icon(BattalionKind::Infantry, lx + 10.0 * s, ry + 8.8 * s, 12.5 * s),
                            1 => draw_anchor_mini_icon(lx + 10.0 * s, ry + 8.8 * s, 11.5 * s, *tcol),
                            _ => draw_shield_mini_icon(lx + 10.0 * s, ry + 8.8 * s, 11.0 * s, *tcol),
                        }
                        draw_txt(txt, lx + 21.0 * s, ry + 12.4 * s, 9.8 * s, *tcol, font);
                    }
                }

                // ===== ПРАВАЯ КОЛОНКА (4 карточки инфраструктуры, счётчик слотов, сетка 2×6, быстрые кнопки) =====
                let rx = px + 120.0 * s;
                let rw = 220.0 * s;
                let can_build_here = self.started && owner == self.player;

                let top_cards: [(BuildKind, String, bool, bool); 4] = [
                    (
                        BuildKind::Infrastructure,
                        if q_inf > 0 { format!("{}+{}/5", p_inf, q_inf) } else { format!("{}/5", p_inf) },
                        q_inf > 0,
                        p_inf as u32 + q_inf >= 5,
                    ),
                    (
                        BuildKind::Airbase,
                        if q_air > 0 { format!("{}+{}/5", p_air, q_air) } else { format!("{}/5", p_air) },
                        q_air > 0,
                        p_air as u32 + q_air >= 5,
                    ),
                    (
                        BuildKind::Fort,
                        if q_fort > 0 { format!("{}+{}/5", p_fort, q_fort) } else { format!("{}/5", p_fort) },
                        q_fort > 0,
                        p_fort as u32 + q_fort >= 5,
                    ),
                    (
                        BuildKind::Dockyard,
                        if p_coastal { format!("{}", p_dock) } else { "—".to_string() },
                        false,
                        !p_coastal || free_slots == 0,
                    ),
                ];

                let card_w = 52.0 * s;
                let card_h = 46.0 * s;
                for (ci, (kind, val_str, has_q, maxed_or_lock)) in top_cards.iter().enumerate() {
                    let cx = rx + ci as f32 * (card_w + 4.0 * s);
                    let cy = py + 32.0 * s;
                    let accent = build_kind_color(*kind);
                    let clicked = can_build_here
                        && tap
                            .map(|pt| pt.x >= cx && pt.x <= cx + card_w && pt.y >= cy && pt.y <= cy + card_h)
                            .unwrap_or(false);
                    draw_rectangle(cx, cy, card_w, card_h, Color::from_rgba(24, 30, 26, 244));
                    draw_rectangle(cx, cy, card_w, 2.2 * s, if *maxed_or_lock && !*has_q { Color::from_rgba(92, 96, 90, 200) } else { accent });
                    draw_rectangle_lines(
                        cx,
                        cy,
                        card_w,
                        card_h,
                        if *has_q { 1.4 * s } else { 1.0 * s },
                        if *has_q { GOLD } else { Color::from_rgba(96, 100, 86, 220) },
                    );
                    draw_build_icon(*kind, cx + card_w * 0.5, cy + 18.0 * s, 21.0 * s);
                    if *kind == BuildKind::Dockyard && !p_coastal {
                        draw_lock_icon(cx + card_w - 8.5 * s, cy + 9.5 * s, 10.0 * s, Color::from_rgba(218, 128, 118, 235));
                    }
                    let txt_col = if *has_q {
                        GOLD
                    } else if *maxed_or_lock {
                        Color::from_rgba(148, 152, 146, 220)
                    } else {
                        WHITE
                    };
                    draw_txt_centered(val_str, cx + card_w * 0.5, cy + 40.5 * s, 10.2 * s, txt_col, font);
                    if clicked {
                        self.sim.queue_building(self.player, pid, *kind);
                        ui_hit = true;
                    }
                }

                // Счётчик ячеек / категория региона (или активный бой)
                let sl_y = py + 82.0 * s;
                draw_rectangle(rx, sl_y, rw, 15.5 * s, Color::from_rgba(20, 25, 21, 238));
                if let Some((aw, dw_b, mw, _, _)) = battle_info {
                    draw_txt(&format!("БОЙ: {}/{} vs {}/{}", aw, mw, dw_b, mw), rx + 5.0 * s, sl_y + 11.4 * s, 9.8 * s, ORANGE, font);
                } else {
                    let s_lbl = if q_fac > 0 {
                        format!("Ячейки: {}+{}/{}", p_used, q_fac, p_cap)
                    } else {
                        format!("Ячейки: {}/{}", p_used, p_cap)
                    };
                    let s_col = if free_slots == 0 {
                        Color::from_rgba(235, 118, 108, 255)
                    } else if q_fac > 0 {
                        GOLD
                    } else {
                        Color::from_rgba(138, 236, 152, 255)
                    };
                    draw_txt(&s_lbl, rx + 5.0 * s, sl_y + 11.4 * s, 9.8 * s, s_col, font);
                    let cat = short_name(slot_category(p_cap), 13);
                    draw_txt(&cat, rx + rw - 76.0 * s, sl_y + 11.2 * s, 8.8 * s, Color::from_rgba(196, 194, 178, 225), font);
                }

                // Сетка 2×6 ячеек застройки (как в HoI4: построенные / очередь / пустые / замки)
                let cell_w = 34.0 * s;
                let cell_h = 26.0 * s;
                let gap_x = 3.2 * s;
                let gap_y = 3.0 * s;
                let g_y0 = py + 100.0 * s;
                for slot_i in 0..12usize {
                    let col_i = slot_i % 6;
                    let row_i = slot_i / 6;
                    let sx = rx + col_i as f32 * (cell_w + gap_x);
                    let sy = g_y0 + row_i as f32 * (cell_h + gap_y);
                    let u_civ = p_civ as usize;
                    let u_mil = u_civ + p_mil as usize;
                    let u_dock = u_mil + p_dock as usize;
                    let u_q = u_dock + q_fac as usize;
                    let cap_u = p_cap as usize;

                    let is_locked = slot_i >= cap_u;
                    let bg = if is_locked {
                        Color::from_rgba(16, 18, 18, 210)
                    } else if slot_i < u_dock {
                        Color::from_rgba(32, 38, 34, 245)
                    } else if slot_i < u_q {
                        Color::from_rgba(46, 40, 24, 245)
                    } else {
                        Color::from_rgba(24, 29, 25, 232)
                    };
                    let brd = if slot_i >= u_dock && slot_i < u_q {
                        GOLD
                    } else if is_locked {
                        Color::from_rgba(52, 56, 50, 170)
                    } else {
                        Color::from_rgba(88, 94, 78, 215)
                    };
                    draw_rectangle(sx, sy, cell_w, cell_h, bg);
                    draw_rectangle_lines(sx, sy, cell_w, cell_h, 1.0 * s, brd);

                    if slot_i < u_civ {
                        draw_build_icon(BuildKind::CivFactory, sx + cell_w * 0.5, sy + cell_h * 0.5, 19.0 * s);
                    } else if slot_i < u_mil {
                        draw_build_icon(BuildKind::MilFactory, sx + cell_w * 0.5, sy + cell_h * 0.5, 19.0 * s);
                    } else if slot_i < u_dock {
                        draw_build_icon(BuildKind::Dockyard, sx + cell_w * 0.5, sy + cell_h * 0.5, 19.0 * s);
                    } else if slot_i < u_q {
                        draw_txt_centered("+", sx + cell_w * 0.5, sy + cell_h * 0.72, 15.0 * s, GOLD, font);
                    } else if is_locked {
                        draw_lock_icon(sx + cell_w * 0.5, sy + cell_h * 0.52, 13.0 * s, Color::from_rgba(88, 92, 86, 200));
                    }
                }

                // Соседи на границе (для мини-чипов)
                let mut border_summary: Vec<(usize, usize)> = Vec::new();
                for &nb in &self.sim.provinces[pid].neighbors {
                    let nb_own = self.sim.provinces[nb].owner;
                    if nb_own != owner {
                        let nb_cnt = self.sim.divisions.iter().filter(|d| d.province == nb && d.owner == nb_own).count();
                        if nb_cnt > 0 {
                            if let Some(entry) = border_summary.iter_mut().find(|e| e.0 == nb_own) {
                                entry.1 += nb_cnt;
                            } else {
                                border_summary.push((nb_own, nb_cnt));
                            }
                        }
                    }
                }

                // Быстрые кнопки строительства + мини-чипы границы / статус отношений
                let qb_y = py + 159.0 * s;
                if can_build_here {
                    let quick_fac = [BuildKind::CivFactory, BuildKind::MilFactory, BuildKind::Dockyard];
                    for (qi, kind) in quick_fac.iter().enumerate() {
                        let bx = rx + qi as f32 * 48.0 * s;
                        let bw = 45.0 * s;
                        let bh = 27.0 * s;
                        let blocked = free_slots == 0 || (*kind == BuildKind::Dockyard && !p_coastal);
                        let accent = if blocked { Color::from_rgba(168, 70, 68, 220) } else { build_kind_color(*kind) };
                        let clicked = tap
                            .map(|pt| pt.x >= bx && pt.x <= bx + bw && pt.y >= qb_y && pt.y <= qb_y + bh)
                            .unwrap_or(false);
                        draw_rectangle(bx, qb_y, bw, bh, Color::from_rgba(30, 36, 30, 245));
                        draw_rectangle(bx, qb_y, bw, 2.0 * s, accent);
                        draw_rectangle_lines(bx, qb_y, bw, bh, 1.0 * s, if blocked { accent } else { Color::from_rgba(116, 114, 92, 220) });
                        draw_build_icon(*kind, bx + 16.0 * s, qb_y + 14.0 * s, 17.0 * s);
                        draw_txt(if blocked { "×" } else { "+" }, bx + 29.0 * s, qb_y + 19.0 * s, 13.5 * s, accent, font);
                        if clicked {
                            self.sim.queue_building(self.player, pid, *kind);
                            ui_hit = true;
                        }
                    }
                    // Справа от 3 кнопок — мини-чипы врагов/соседей на границе
                    if !border_summary.is_empty() {
                        let (b_cid, b_cnt) = border_summary[0];
                        let bcol = self.sim.countries[b_cid].color;
                        let btag = self.sim.countries[b_cid].tag;
                        let bx = rx + 146.0 * s;
                        let bw = 74.0 * s;
                        draw_rectangle(bx, qb_y, bw, 27.0 * s, Color::from_rgba(24, 24, 22, 240));
                        draw_rectangle(bx, qb_y, 3.5 * s, 27.0 * s, Color::from_rgba(bcol[0], bcol[1], bcol[2], 255));
                        draw_rectangle_lines(bx, qb_y, bw, 27.0 * s, 1.0 * s, Color::from_rgba(176, 132, 68, 220));
                        draw_txt(&format!("{}:{}", btag, b_cnt), bx + 8.0 * s, qb_y + 11.5 * s, 9.6 * s, Color::from_rgba(250, 206, 118, 255), font);
                        let extra = if border_summary.len() > 1 { format!("+{} гос.", border_summary.len() - 1) } else { "граница".to_string() };
                        draw_txt(&extra, bx + 8.0 * s, qb_y + 22.8 * s, 8.6 * s, LIGHTGRAY, font);
                    }
                } else {
                    draw_rectangle(rx, qb_y, rw, 27.0 * s, Color::from_rgba(20, 25, 22, 238));
                    draw_rectangle_lines(rx, qb_y, rw, 27.0 * s, 1.0 * s, Color::from_rgba(84, 88, 76, 210));
                    if self.started {
                        let rel = self.sim.get_relation(self.player, owner);
                        let status = if self.sim.is_at_war(self.player, owner) {
                            ("ВОЙНА", Color::from_rgba(242, 92, 82, 255))
                        } else if self.sim.are_allies(self.player, owner) {
                            ("СОЮЗНИК", Color::from_rgba(104, 226, 132, 255))
                        } else if self.sim.has_nap(self.player, owner) {
                            ("ПАКТ", Color::from_rgba(112, 206, 248, 255))
                        } else {
                            ("НЕЙТРАЛ", Color::from_rgba(220, 218, 200, 240))
                        };
                        draw_txt(status.0, rx + 8.0 * s, qb_y + 17.5 * s, 10.6 * s, status.1, font);
                        draw_txt(&format!("Отнош.: {:+}", rel), rx + rw - 76.0 * s, qb_y + 17.5 * s, 10.2 * s, if rel >= 0 { Color::from_rgba(148, 232, 152, 255) } else { Color::from_rgba(240, 132, 122, 255) }, font);
                    } else {
                        let (cf, mf) = self.sim.country_factories(owner);
                        let df = self.sim.country_dockyards(owner);
                        let tot_d = self.sim.divisions.iter().filter(|d| d.owner == owner).count();
                        draw_txt_centered(
                            &format!("{}  •  Фаб:{}/{}/{}  •  Див:{}", owner_tag, cf, mf, df, tot_d),
                            rx + rw * 0.5,
                            qb_y + 17.5 * s,
                            10.2 * s,
                            Color::from_rgba(228, 224, 204, 245),
                            font,
                        );
                    }
                }

                // ===== НИЖНИЙ РЯД ДЕЙСТВИЙ (y = py + 194, h = 34) =====
                let act_y = py + 194.0 * s;
                let act_h = 34.0 * s;
                if self.started {
                    if owner == self.player {
                        let tpl_name = short_name(&self.sim.countries[self.player].templates[self.selected_tpl].name, 10);
                        if !p_core && p_comp >= 80.0 && p_res <= 20.0 {
                            if ui_button(px + 6.0 * s, act_y, 108.0 * s, act_h, "+ Обуч.", false, s, tap, font) {
                                self.sim.queue_division_training(self.player, self.selected_tpl, pid);
                                ui_hit = true;
                            }
                            if ui_button(px + 118.0 * s, act_y, 108.0 * s, act_h, "НАЦ. (50 ПВ)", true, s, tap, font) {
                                self.sim.integrate_province(self.player, pid);
                                ui_hit = true;
                            }
                            if ui_button(px + 230.0 * s, act_y, 110.0 * s, act_h, if self.order_mode { "ОТМЕНА" } else { "МАРШ/БОЙ" }, self.order_mode, s, tap, font) {
                                self.order_mode = !self.order_mode;
                                ui_hit = true;
                            }
                        } else {
                            if ui_button(px + 6.0 * s, act_y, 164.0 * s, act_h, &format!("+ Обуч.: {}", tpl_name), false, s, tap, font) {
                                self.sim.queue_division_training(self.player, self.selected_tpl, pid);
                                ui_hit = true;
                            }
                            if ui_button(px + 176.0 * s, act_y, 164.0 * s, act_h, if self.order_mode { "ОТМЕНА ПРИКАЗА" } else { "МАРШ / АТАКА" }, self.order_mode, s, tap, font) {
                                self.order_mode = !self.order_mode;
                                ui_hit = true;
                            }
                        }
                    } else {
                        if ui_button(px + 6.0 * s, act_y, 164.0 * s, act_h, "ДИПЛОМАТИЯ", true, s, tap, font) {
                            self.diplomacy_target = Some(owner);
                            self.active_tab = 6;
                            ui_hit = true;
                        }
                        let at_war = self.sim.is_at_war(self.player, owner);
                        if !at_war {
                            let has_wg = self.sim.has_war_goal(self.player, owner);
                            let just_opt = self.sim.get_justification(self.player, owner).map(|j| (j.days_done, j.days_total));
                            if has_wg {
                                if ui_button(px + 176.0 * s, act_y, 164.0 * s, act_h, "ОБЪЯВИТЬ ВОЙНУ!", true, s, tap, font) {
                                    ui_hit = true;
                                    self.sim.declare_war_paid(self.player, owner);
                                }
                            } else if let Some((dd, dt)) = just_opt {
                                if ui_button(px + 176.0 * s, act_y, 164.0 * s, act_h, &format!("ОПРАВД.: {}/{}", dd, dt), false, s, tap, font) {
                                    ui_hit = true;
                                    self.diplomacy_target = Some(owner);
                                    self.active_tab = 6;
                                }
                            } else if ui_button(px + 176.0 * s, act_y, 164.0 * s, act_h, "ОПРАВД. ВОЙНУ (30)", false, s, tap, font) {
                                ui_hit = true;
                                self.sim.start_war_goal(self.player, owner);
                            }
                        } else {
                            let ws = self.sim.total_side_war_score(self.player, owner);
                            if ui_button(px + 176.0 * s, act_y, 82.0 * s, act_h, &format!("МИР ({:.0})", ws), true, s, tap, font) {
                                ui_hit = true;
                                self.sim.open_peace_conference(self.player, owner, false);
                                self.paused = true;
                            }
                            if ui_button(px + 262.0 * s, act_y, 78.0 * s, act_h, "БЕЛ. МИР", false, s, tap, font) {
                                ui_hit = true;
                                self.sim.make_peace_paid(self.player, owner);
                            }
                        }
                    }
                } else {
                    draw_rectangle(px + 6.0 * s, act_y, pw - 12.0 * s, act_h, Color::from_rgba(24, 30, 26, 232));
                    draw_rectangle_lines(px + 6.0 * s, act_y, pw - 12.0 * s, act_h, 1.0 * s, Color::from_rgba(128, 118, 86, 210));
                    draw_txt_centered(
                        "Нажмите «СТАРТ 1910» сверху для начала игры",
                        px + pw * 0.5,
                        act_y + 21.5 * s,
                        10.8 * s,
                        Color::from_rgba(226, 212, 166, 240),
                        font,
                    );
                }
            }
        }

        // ===== КОМПАКТНАЯ ИКОНОЧНАЯ ПЛАШКА СПРАВА СНИЗУ (ВМФ | ВВС | АЛЬЯНСЫ | ХРОНИКА) =====
        {
            let ibtn_w = 48.0 * s;
            let btn_h = 30.0 * s;
            let gap_b = 4.0 * s;
            let bar_w = 4.0 * ibtn_w + 3.0 * gap_b + 10.0 * s;
            let bar_x = sw - bar_w - 6.0 * s;
            let btn_y = sh - btn_h - 6.0 * s;
            draw_rectangle(bar_x - 3.0 * s, btn_y - 3.0 * s, bar_w + 6.0 * s, btn_h + 6.0 * s, Color::from_rgba(14, 18, 22, 242));
            draw_rectangle_lines(bar_x - 3.0 * s, btn_y - 3.0 * s, bar_w + 6.0 * s, btn_h + 6.0 * s, 1.2 * s, Color::from_rgba(142, 120, 72, 230));

            let nx = bar_x + 5.0 * s;
            let ax = nx + ibtn_w + gap_b;
            let al_x = ax + ibtn_w + gap_b;
            let log_x = al_x + ibtn_w + gap_b;

            // ВМФ (якорь)
            let nav_on = self.active_tab == 4 && self.nav_air_mode <= 1;
            if ui_button(nx, btn_y, ibtn_w, btn_h, "⚓ ВМФ", nav_on, s, tap, font) {
                self.active_tab = if nav_on { 0 } else { 4 };
                self.nav_air_mode = 0;
                self.rebase_wing_idx = None;
                self.rebase_fleet_idx = None;
                ui_hit = true;
            }
            // ВВС (самолёт)
            let air_on = self.active_tab == 4 && self.nav_air_mode >= 2;
            if ui_button(ax, btn_y, ibtn_w, btn_h, "✈ ВВС", air_on, s, tap, font) {
                self.active_tab = if air_on { 0 } else { 4 };
                self.nav_air_mode = 2;
                self.rebase_wing_idx = None;
                self.rebase_fleet_idx = None;
                ui_hit = true;
            }
            // Альянсы (иконка)
            if ui_button(al_x, btn_y, ibtn_w, btn_h, "⚑ АЛЬ", self.show_alliances_drawer, s, tap, font) {
                self.show_alliances_drawer = !self.show_alliances_drawer;
                if self.show_alliances_drawer {
                    self.show_log_drawer = false;
                }
                ui_hit = true;
            }
            // Хроника (иконка)
            if ui_button(log_x, btn_y, ibtn_w, btn_h, "≡ ХРН", self.show_log_drawer, s, tap, font) {
                self.show_log_drawer = !self.show_log_drawer;
                if self.show_log_drawer {
                    self.show_alliances_drawer = false;
                }
                ui_hit = true;
            }

            if self.show_log_drawer {
                let lw = 292.0 * s;
                let lh = 108.0 * s;
                let lx = sw - lw - 8.0 * s;
                let ly = btn_y - lh - 4.0 * s;
                draw_rectangle(lx, ly, lw, lh, Color::from_rgba(16, 20, 26, 242));
                draw_rectangle_lines(lx, ly, lw, lh, 1.3 * s, GOLD);
                draw_txt("ИСТОРИЧЕСКАЯ СВОДКА (1910)", lx + 8.0 * s, ly + 16.0 * s, 11.8 * s, GOLD, font);
                for (i, line) in self.sim.logs.iter().rev().take(5).enumerate() {
                    draw_txt(
                        &short_name(line, 37),
                        lx + 8.0 * s,
                        ly + 33.0 * s + i as f32 * 15.0 * s,
                        11.0 * s,
                        if i == 0 { WHITE } else { LIGHTGRAY },
                        font,
                    );
                }
            } else if self.show_alliances_drawer {
                let aw = 326.0 * s;
                let ah = 184.0 * s;
                let ax = sw - aw - 8.0 * s;
                let ay = btn_y - ah - 4.0 * s;
                draw_rectangle(ax, ay, aw, ah, Color::from_rgba(16, 20, 26, 245));
                draw_rectangle_lines(ax, ay, aw, ah, 1.3 * s, GOLD);
                draw_txt("АЛЬЯНСЫ И ИМПЕРИИ (БЕЛЫЕ = СВОБ.)", ax + 8.0 * s, ay + 16.0 * s, 10.6 * s, GOLD, font);

                let mut cy = ay + 24.0 * s;
                if self.sim.alliances.is_empty() {
                    draw_txt("Активных альянсов нет.", ax + 8.0 * s, cy + 12.0 * s, 11.0 * s, GRAY, font);
                    cy += 22.0 * s;
                } else {
                    for al in self.sim.alliances.iter().take(4) {
                        let lcol = self.sim.countries[al.leader].color;
                        let acol = Color::from_rgba(lcol[0], lcol[1], lcol[2], 255);
                        draw_rectangle(ax + 8.0 * s, cy, 4.0 * s, 26.0 * s, acol);
                        draw_rectangle(ax + 12.0 * s, cy, aw - 20.0 * s, 26.0 * s, Color::from_rgba(24, 30, 38, 225));
                        draw_txt(&short_name(&al.name, 22), ax + 16.0 * s, cy + 11.5 * s, 11.0 * s, acol, font);
                        let m_tags: Vec<&str> = al.members.iter().map(|&m| self.sim.countries[m].tag).collect();
                        draw_txt(&short_name(&m_tags.join(", "), 38), ax + 16.0 * s, cy + 23.0 * s, 10.0 * s, WHITE, font);
                        cy += 29.0 * s;
                    }
                }

                // Гарантии независимости и текущие войны внизу шторки
                let gar_y = (ay + ah - 40.0 * s).max(cy + 4.0 * s);
                draw_line(ax + 8.0 * s, gar_y - 4.0 * s, ax + aw - 8.0 * s, gar_y - 4.0 * s, 1.0 * s, DARKGRAY);
                let gar_pairs: Vec<String> = self
                    .sim
                    .guarantees
                    .iter()
                    .take(5)
                    .map(|&(g, t)| format!("{}->{}", self.sim.countries[g].tag, self.sim.countries[t].tag))
                    .collect();
                let gar_str = if gar_pairs.is_empty() {
                    "Гарантии: нет".to_string()
                } else {
                    format!("Гарантии: {}", gar_pairs.join(", "))
                };
                draw_txt(&short_name(&gar_str, 44), ax + 8.0 * s, gar_y + 10.0 * s, 10.2 * s, Color::from_rgba(128, 218, 248, 255), font);

                let war_pairs: Vec<String> = self
                    .sim
                    .wars
                    .iter()
                    .take(4)
                    .map(|&(a, b)| format!("{} vs {}", self.sim.countries[a].tag, self.sim.countries[b].tag))
                    .collect();
                let war_str = if war_pairs.is_empty() {
                    "Войны: в мире царит мир".to_string()
                } else {
                    format!("Войны: {}", war_pairs.join(" | "))
                };
                let extra_wg = if !self.sim.justifications.is_empty() || !self.sim.war_goals.is_empty() {
                    format!(" | Оправд:{} Цели:{}", self.sim.justifications.len(), self.sim.war_goals.len())
                } else {
                    String::new()
                };
                draw_txt(
                    &short_name(&format!("{}{}", war_str, extra_wg), 46),
                    ax + 8.0 * s,
                    gar_y + 26.0 * s,
                    10.2 * s,
                    if war_pairs.is_empty() { LIGHTGRAY } else { Color::from_rgba(245, 115, 105, 255) },
                    font,
                );
            }
        }


        // ===== ВСПЛЫВАЮЩИЕ ДИПЛОМАТИЧЕСКИЕ УВЕДОМЛЕНИЯ СПРАВА СБОКУ (КАК В HoI4) =====
        if self.started && !self.sim.diplo_notices.is_empty() {
            let max_bottom = if self.show_alliances_drawer {
                sh - 226.0 * s
            } else if self.show_log_drawer {
                sh - 150.0 * s
            } else {
                sh - 44.0 * s
            };
            let nw = 276.0 * s;
            let nh = 56.0 * s;
            let nx = sw - nw - 8.0 * s;
            let mut ny = 162.0 * s;
            let mut dismiss_id: Option<u32> = None;
            let notices_snap = self.sim.diplo_notices.clone();
            for n in notices_snap.iter().rev() {
                if ny + nh > max_bottom {
                    break;
                }
                let accent = diplo_notice_color(n.kind);
                draw_rectangle(nx, ny, nw, nh, Color::from_rgba(16, 20, 28, 240));
                draw_rectangle(nx, ny, 4.5 * s, nh, accent);
                draw_rectangle_lines(nx, ny, nw, nh, 1.0 * s, Color::from_rgba(88, 96, 112, 230));

                let ac = self.sim.countries[n.actor].color;
                draw_rectangle(nx + 9.0 * s, ny + 5.5 * s, 9.5 * s, 9.5 * s, Color::from_rgba(ac[0], ac[1], ac[2], 255));
                let mut tx_title = nx + 22.0 * s;
                if let Some(tid) = n.target {
                    let tc = self.sim.countries[tid].color;
                    draw_rectangle(nx + 21.0 * s, ny + 5.5 * s, 9.5 * s, 9.5 * s, Color::from_rgba(tc[0], tc[1], tc[2], 255));
                    tx_title = nx + 34.0 * s;
                }
                draw_txt(n.title, tx_title, ny + 13.5 * s, 9.8 * s, accent, font);
                draw_txt(&n.date_str, nx + nw - 82.0 * s, ny + 13.5 * s, 9.0 * s, GRAY, font);

                let bx = nx + nw - 19.0 * s;
                let by = ny + 3.0 * s;
                let clicked_x = tap
                    .map(|p| p.x >= bx && p.x <= bx + 16.0 * s && p.y >= by && p.y <= by + 15.0 * s)
                    .unwrap_or(false);
                draw_rectangle(bx, by, 16.0 * s, 14.0 * s, Color::from_rgba(38, 44, 56, 235));
                draw_txt("x", bx + 5.0 * s, by + 10.5 * s, 10.0 * s, LIGHTGRAY, font);
                if clicked_x {
                    dismiss_id = Some(n.id);
                    ui_hit = true;
                } else if tap
                    .map(|p| p.x >= nx && p.x <= nx + nw && p.y >= ny && p.y <= ny + nh)
                    .unwrap_or(false)
                {
                    ui_hit = true;
                }

                let wrapped = wrap_short_lines(&n.body, 38, 2);
                for (li, wl) in wrapped.iter().enumerate() {
                    draw_txt(wl, nx + 10.0 * s, ny + 29.0 * s + li as f32 * 13.5 * s, 10.2 * s, WHITE, font);
                }

                let ratio = (n.time_left / n.max_time.max(0.1)).clamp(0.0, 1.0);
                draw_rectangle(nx + 4.5 * s, ny + nh - 2.6 * s, (nw - 4.5 * s) * ratio, 2.6 * s, accent);

                ny += nh + 4.0 * s;
            }
            if let Some(id) = dismiss_id {
                self.sim.dismiss_diplo_notice(id);
            }
        }

        // ===== ОКНО МИРНОЙ КОНФЕРЕНЦИИ (ОЧКИ ЗАВОЕВАНИЯ И АННЕКСИЯ РЕГИОНОВ) =====
        if self.started && self.sim.peace_conf.is_some() {
            let pc_snap = self.sim.peace_conf.clone().unwrap();
            let dx = 10.0 * s;
            let dy = 66.0 * s;
            let dw = 466.0 * s;
            let dh = 382.0 * s;
            draw_rectangle(dx, dy, dw, dh, Color::from_rgba(16, 20, 26, 250));
            draw_rectangle_lines(dx, dy, dw, dh, 2.0 * s, GOLD);

            let win_tag = self.sim.countries[pc_snap.winner].tag;
            let lose_tag = self.sim.countries[pc_snap.loser].tag;
            let lose_name = self.sim.countries[pc_snap.loser].name;
            let spent = self.sim.peace_spent_points(&pc_snap);
            let rem = (pc_snap.points_total - spent).max(0.0);

            draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(44, 36, 22, 250));
            let hdr_txt = if pc_snap.auto_capitulated {
                format!("МИРНАЯ КОНФ. (КАПИТУЛЯЦИЯ {}): {} vs {}", lose_tag, win_tag, lose_tag)
            } else {
                format!("ЧАСТИЧНЫЙ МИР: {} vs {} ({})", win_tag, lose_tag, short_name(lose_name, 12))
            };
            draw_txt(&hdr_txt, dx + 10.0 * s, dy + 19.5 * s, 12.2 * s, GOLD, font);
            if !pc_snap.auto_capitulated {
                if ui_button(dx + dw - 30.0 * s, dy + 4.0 * s, 24.0 * s, 20.0 * s, "X", false, s, tap, font) {
                    self.sim.peace_conf = None;
                    ui_hit = true;
                }
            }

            draw_txt(
                &format!("Очки завоевания: ост. {:.0} / {:.0}  (выбрано рег.: {})", rem, pc_snap.points_total, pc_snap.claims.len()),
                dx + 10.0 * s,
                dy + 43.0 * s,
                11.6 * s,
                Color::from_rgba(248, 212, 118, 255),
                font,
            );
            let bar_w = dw - 20.0 * s;
            let used_frac = if pc_snap.points_total > 0.1 {
                (spent / pc_snap.points_total).clamp(0.0, 1.0)
            } else {
                0.0
            };
            draw_rectangle(dx + 10.0 * s, dy + 49.0 * s, bar_w, 10.0 * s, Color::from_rgba(36, 42, 52, 255));
            draw_rectangle(dx + 10.0 * s, dy + 49.0 * s, bar_w * used_frac, 10.0 * s, Color::from_rgba(225, 178, 62, 255));
            draw_rectangle_lines(dx + 10.0 * s, dy + 49.0 * s, bar_w, 10.0 * s, 1.0 * s, GRAY);

            let mut list_top = dy + 68.0 * s;
            if !pc_snap.allies.is_empty() {
                draw_txt("ОТДАТЬ:", dx + 10.0 * s, dy + 78.0 * s, 10.6 * s, LIGHTGRAY, font);
                let mut rx = dx + 68.0 * s;
                let mut recips = vec![pc_snap.winner];
                recips.extend(pc_snap.allies.iter().copied());
                let mut set_recip: Option<usize> = None;
                for rid in recips.into_iter().take(5) {
                    let rtag = self.sim.countries[rid].tag;
                    if ui_button(rx, dy + 64.0 * s, 58.0 * s, 21.0 * s, rtag, pc_snap.recipient == rid, s, tap, font) {
                        set_recip = Some(rid);
                        ui_hit = true;
                    }
                    rx += 62.0 * s;
                }
                if let Some(rid) = set_recip {
                    self.sim.peace_set_recipient(rid);
                }
                list_top = dy + 90.0 * s;
            }

            let cands = self.sim.peace_candidates(&pc_snap);
            let visible_rows = if !pc_snap.allies.is_empty() { 6usize } else { 7usize };
            let max_scroll = cands.len().saturating_sub(visible_rows);
            let cur_scroll = pc_snap.scroll.min(max_scroll);
            if cur_scroll != pc_snap.scroll {
                if let Some(pc) = self.sim.peace_conf.as_mut() {
                    pc.scroll = cur_scroll;
                }
            }

            let row_h = 33.0 * s;
            let mut toggle_pid: Option<usize> = None;
            if cands.is_empty() {
                draw_txt("Нет доступных территорий для раздела.", dx + 12.0 * s, list_top + 24.0 * s, 12.0 * s, GRAY, font);
            } else {
                let pc_hint = if pc_snap.auto_capitulated {
                    "Кликните по региону в списке или прямо на карте:"
                } else {
                    "Доступны только фактически захваченные регионы:"
                };
                draw_txt(pc_hint, dx + 10.0 * s, list_top + 10.0 * s, 9.8 * s, GRAY, font);
                let mut ry = list_top + 15.0 * s;
                for &(pid, is_occ) in cands.iter().skip(cur_scroll).take(visible_rows) {
                    let pname = short_name(self.sim.provinces[pid].name, 16);
                    let p_fac = self.sim.provinces[pid].used_slots();
                    let claimed_by = pc_snap.claims.iter().find(|&&(cp, _)| cp == pid).map(|&(_, r)| r);
                    let cost_for = claimed_by.unwrap_or(pc_snap.recipient);
                    let cost = self.sim.province_war_cost(pid, cost_for);
                    let is_core = self.sim.provinces[pid].is_core(pc_snap.recipient);

                    let rw = dw - 44.0 * s;
                    let rx0 = dx + 10.0 * s;
                    let bg = if claimed_by.is_some() {
                        Color::from_rgba(62, 54, 24, 245)
                    } else {
                        Color::from_rgba(26, 32, 42, 238)
                    };
                    draw_rectangle(rx0, ry, rw, row_h - 3.0 * s, bg);
                    draw_rectangle_lines(
                        rx0,
                        ry,
                        rw,
                        row_h - 3.0 * s,
                        1.0 * s,
                        if claimed_by.is_some() { GOLD } else { Color::from_rgba(74, 82, 96, 235) },
                    );
                    draw_txt(&pname, rx0 + 6.0 * s, ry + 19.0 * s, 11.2 * s, WHITE, font);
                    let mut badge = String::new();
                    if is_occ { badge.push_str("ЗАХВ. "); }
                    if is_core { badge.push_str("НАЦ. "); }
                    if !badge.is_empty() {
                        draw_txt(
                            &badge,
                            rx0 + 148.0 * s,
                            ry + 19.0 * s,
                            9.6 * s,
                            if is_occ { Color::from_rgba(110, 235, 138, 255) } else { Color::from_rgba(120, 210, 248, 255) },
                            font,
                        );
                    }
                    draw_txt(&format!("Ф:{}", p_fac), rx0 + 236.0 * s, ry + 19.0 * s, 10.0 * s, LIGHTGRAY, font);
                    draw_txt(&format!("{:.0} очк.", cost), rx0 + 278.0 * s, ry + 19.0 * s, 10.5 * s, GOLD, font);
                    let act_lbl = if let Some(rc) = claimed_by {
                        format!("-> {}", self.sim.countries[rc].tag)
                    } else {
                        "ВЗЯТЬ".to_string()
                    };
                    draw_txt(
                        &act_lbl,
                        rx0 + rw - 66.0 * s,
                        ry + 19.0 * s,
                        10.6 * s,
                        if claimed_by.is_some() { GOLD } else { Color::from_rgba(155, 225, 165, 255) },
                        font,
                    );
                    if tap
                        .map(|p| p.x >= rx0 && p.x <= rx0 + rw && p.y >= ry && p.y <= ry + row_h - 3.0 * s)
                        .unwrap_or(false)
                    {
                        toggle_pid = Some(pid);
                        ui_hit = true;
                    }
                    ry += row_h;
                }

                if cands.len() > visible_rows {
                    let sx = dx + dw - 30.0 * s;
                    if ui_button(sx, list_top + 15.0 * s, 22.0 * s, 44.0 * s, "^", false, s, tap, font) {
                        if let Some(pc) = self.sim.peace_conf.as_mut() {
                            pc.scroll = pc.scroll.saturating_sub(2);
                        }
                        ui_hit = true;
                    }
                    if ui_button(sx, list_top + 66.0 * s, 22.0 * s, 44.0 * s, "v", false, s, tap, font) {
                        if let Some(pc) = self.sim.peace_conf.as_mut() {
                            pc.scroll = (pc.scroll + 2).min(max_scroll);
                        }
                        ui_hit = true;
                    }
                }
            }
            if let Some(pid) = toggle_pid {
                self.sim.peace_toggle_claim(pid);
            }

            let by = dy + dh - 39.0 * s;
            if ui_button(dx + 10.0 * s, by, 108.0 * s, 30.0 * s, "ЗАБРАТЬ ЗАХВ.", false, s, tap, font) {
                self.sim.peace_claim_all_occupied();
                ui_hit = true;
            }
            if ui_button(dx + 122.0 * s, by, 84.0 * s, 30.0 * s, "СБРОСИТЬ", false, s, tap, font) {
                self.sim.peace_clear_claims();
                ui_hit = true;
            }
            if ui_button(dx + 210.0 * s, by, 104.0 * s, 30.0 * s, "БЕЛЫЙ МИР", false, s, tap, font) {
                self.sim.peace_conf_white_peace();
                self.was_peace_conf = false;
                ui_hit = true;
            }
            if ui_button(dx + 318.0 * s, by, 138.0 * s, 30.0 * s, "ПОДТВЕРДИТЬ", true, s, tap, font) {
                self.sim.confirm_peace_conference();
                self.was_peace_conf = false;
                ui_hit = true;
            }
        }

        if !ui_hit && self.menu_modal == MenuModal::None {
            if let Some(pos) = tap {
                if !self.is_over_ui(pos) {
                    // Клик по бейджу морского региона на карте во вкладке «ВМФ -> ФЛОТ» назначает выбранную эскадру!
                    let mut picked_sea = false;
                    if self.started && self.active_tab == 4 && self.nav_air_mode == 0 && self.rebase_fleet_idx.is_none() {
                        let vp_tap = self.camera_3d().matrix();
                        let bw = 76.0 * s;
                        let bh = 28.0 * s;
                        for z in 0..(SEA_ZONE_COUNT as u8) {
                            let (zlon, zlat) = sea_zone_anchor(z);
                            let (zx, zy) = lonlat_to_pixel(zlon, zlat);
                            for wrap in -1..=1i32 {
                                let wx = zx + wrap as f32 * MAP_W as f32;
                                if let Some(sp) = Self::project_3d(&vp_tap, wx, 0.25, zy) {
                                    if pos.x >= sp.x - bw * 0.5 && pos.x <= sp.x + bw * 0.5 && pos.y >= sp.y - bh * 0.5 && pos.y <= sp.y + bh * 0.5 {
                                        self.sim.set_fleet_sea_zone(self.player, self.selected_fleet_idx, z);
                                        picked_sea = true;
                                        break;
                                    }
                                }
                            }
                            if picked_sea {
                                break;
                            }
                        }
                    }
                    if !picked_sea {
                    if let Some(pid) = self.province_at_screen(pos.x, pos.y) {
                        if !self.started {
                            self.player = self.sim.provinces[pid].owner;
                            self.sim.player_id = self.player;
                            self.selected_prov = Some(pid);
                        } else if self.sim.peace_conf.is_some() {
                            self.sim.peace_toggle_claim(pid);
                        } else if self.frontline_mode {
                            let target_country = self.sim.provinces[pid].owner;
                            if let Some(aid) = self.selected_army {
                                self.sim.set_army_frontline(self.player, aid, Some(target_country), Some(pid));
                            } else if let Some(mid) = self.selected_marshal {
                                self.sim.set_marshal_frontline(self.player, mid, Some(target_country), Some(pid));
                            }
                            self.frontline_mode = false;
                        } else if self.active_tab == 1 && self.build_brush.is_some() {
                            if let Some(kind) = self.build_brush {
                                if self.sim.provinces[pid].owner == self.player {
                                    self.sim.queue_building(self.player, pid, kind);
                                } else {
                                    self.sim.push_log("Строить можно только в своих регионах!".to_string());
                                }
                            }
                        } else if self.active_tab == 4 && self.rebase_fleet_idx.is_some() {
                            if let Some(fi) = self.rebase_fleet_idx {
                                if self.sim.rebase_fleet(self.player, fi, pid) {
                                    self.rebase_fleet_idx = None;
                                }
                            }
                        } else if self.active_tab == 4 && self.rebase_wing_idx.is_some() {
                            if let Some(wi) = self.rebase_wing_idx {
                                if self.sim.rebase_air_wing(self.player, wi, pid) {
                                    self.rebase_wing_idx = None;
                                }
                            }
                        } else if self.order_mode {
                            if let Some(from) = self.selected_prov {
                                self.sim.issue_move_order(self.player, from, pid);
                            }
                            self.order_mode = false;
                        } else {
                            let clicked_owner = self.sim.provinces[pid].owner;
                            if clicked_owner != self.player {
                                self.selected_prov = Some(pid);
                                self.diplomacy_target = Some(clicked_owner);
                                self.active_tab = 6;
                                self.build_brush = None;
                                self.editing_tpl = false;
                            } else {
                                if self.active_tab == 6 {
                                    self.active_tab = 0;
                                    self.diplomacy_target = None;
                                }
                                if self.selected_prov == Some(pid) {
                                    self.selected_prov = None;
                                } else {
                                    self.selected_prov = Some(pid);
                                }
                            }
                        }
                    } else {
                        self.selected_prov = None;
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

        match self.menu_modal {
            MenuModal::PauseMenu => self.draw_pause_menu(),
            MenuModal::Credits => self.draw_credits_modal(),
            MenuModal::Settings => self.draw_settings_modal(),
            MenuModal::LoadSave { can_save } => self.draw_load_save_modal(can_save),
            MenuModal::None => {}
        }
        self.draw_toast();
    }
}

fn ui_button(x: f32, y: f32, w: f32, h: f32, label: &str, active: bool, s: f32, tap: Option<Vec2>, font: Option<&Font>) -> bool {
    let clicked = tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false);
    let bg = if active { Color::from_rgba(165, 128, 48, 245) } else { Color::from_rgba(40, 48, 60, 245) };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle_lines(x, y, w, h, 1.2 * s, if active { GOLD } else { GRAY });
    draw_txt(label, x + 6.0 * s, y + h * 0.66, 12.2 * s, WHITE, font);
    clicked
}

fn ui_danger_button(x: f32, y: f32, w: f32, h: f32, label: &str, s: f32, tap: Option<Vec2>, font: Option<&Font>) -> bool {
    let clicked = tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false);
    draw_rectangle(x, y, w, h, Color::from_rgba(148, 38, 38, 248));
    draw_rectangle_lines(x, y, w, h, 1.2 * s, Color::from_rgba(235, 118, 108, 255));
    draw_txt(label, x + 6.0 * s, y + h * 0.66, 11.4 * s, WHITE, font);
    clicked
}

#[derive(Clone, Copy)]
enum CmdBtnIcon {
    AddGeneral,
    AddMarshal,
    AutoOrg,
    Frontline,
    FrontlineGroup,
    PlanPlay,
    PlanStop,
    AddFreeDivs,
    AddRegDivs,
    ToMarshal,
    FromMarshal,
    Collapse,
    Expand,
    ClearFront,
    Delete,
}

fn draw_plus_badge(cx: f32, cy: f32, r: f32, bg: Color) {
    draw_circle(cx, cy, r, bg);
    draw_circle_lines(cx, cy, r, 0.9, Color::from_rgba(14, 22, 16, 220));
    let arm = r * 0.56;
    draw_line(cx - arm, cy, cx + arm, cy, (r * 0.34).max(1.2), WHITE);
    draw_line(cx, cy - arm, cx, cy + arm, (r * 0.34).max(1.2), WHITE);
}

fn draw_cmd_btn_icon(icon: CmdBtnIcon, cx: f32, cy: f32, sz: f32) {
    let steel = Color::from_rgba(216, 226, 236, 255);
    let olive = Color::from_rgba(128, 164, 114, 255);
    let green = Color::from_rgba(72, 188, 94, 255);
    let red = Color::from_rgba(232, 92, 82, 255);
    let sky = Color::from_rgba(116, 196, 240, 255);
    let th = (sz * 0.12).max(1.3);

    match icon {
        CmdBtnIcon::AddGeneral => {
            draw_rectangle(cx - sz * 0.36, cy + sz * 0.08, sz * 0.52, sz * 0.30, olive);
            draw_circle(cx - sz * 0.10, cy - sz * 0.10, sz * 0.17, Color::from_rgba(226, 192, 158, 255));
            draw_rectangle(cx - sz * 0.28, cy - sz * 0.30, sz * 0.36, sz * 0.14, Color::from_rgba(68, 84, 66, 255));
            draw_line(cx - sz * 0.30, cy - sz * 0.16, cx + sz * 0.10, cy - sz * 0.16, 1.3, Color::from_rgba(28, 30, 34, 255));
            draw_plus_badge(cx + sz * 0.28, cy + sz * 0.20, sz * 0.24, green);
        }
        CmdBtnIcon::AddMarshal => {
            draw_rectangle(cx - sz * 0.36, cy + sz * 0.08, sz * 0.52, sz * 0.30, Color::from_rgba(88, 72, 46, 255));
            draw_rectangle(cx - sz * 0.36, cy + sz * 0.08, sz * 0.14, sz * 0.08, GOLD);
            draw_rectangle(cx + sz * 0.02, cy + sz * 0.08, sz * 0.14, sz * 0.08, GOLD);
            draw_circle(cx - sz * 0.10, cy - sz * 0.10, sz * 0.17, Color::from_rgba(226, 192, 158, 255));
            draw_rectangle(cx - sz * 0.29, cy - sz * 0.31, sz * 0.38, sz * 0.15, Color::from_rgba(116, 86, 42, 255));
            draw_circle(cx - sz * 0.10, cy - sz * 0.23, sz * 0.06, GOLD);
            draw_plus_badge(cx + sz * 0.28, cy + sz * 0.20, sz * 0.24, Color::from_rgba(196, 146, 42, 255));
        }
        CmdBtnIcon::AutoOrg => {
            draw_line(cx, cy - sz * 0.04, cx, cy + sz * 0.12, th, GOLD);
            draw_line(cx - sz * 0.30, cy + sz * 0.12, cx + sz * 0.30, cy + sz * 0.12, th, GOLD);
            draw_line(cx - sz * 0.30, cy + sz * 0.12, cx - sz * 0.30, cy + sz * 0.24, th, steel);
            draw_line(cx, cy + sz * 0.12, cx, cy + sz * 0.24, th, steel);
            draw_line(cx + sz * 0.30, cy + sz * 0.12, cx + sz * 0.30, cy + sz * 0.24, th, steel);
            draw_star5(cx, cy - sz * 0.20, sz * 0.22, GOLD);
            draw_rectangle(cx - sz * 0.42, cy + sz * 0.24, sz * 0.24, sz * 0.16, olive);
            draw_rectangle(cx - sz * 0.12, cy + sz * 0.24, sz * 0.24, sz * 0.16, sky);
            draw_rectangle(cx + sz * 0.18, cy + sz * 0.24, sz * 0.24, sz * 0.16, olive);
        }
        CmdBtnIcon::AddFreeDivs => {
            draw_circle(cx - sz * 0.08, cy - sz * 0.02, sz * 0.28, olive);
            draw_rectangle(cx - sz * 0.40, cy + sz * 0.04, sz * 0.64, sz * 0.12, Color::from_rgba(88, 120, 78, 255));
            draw_line(cx - sz * 0.22, cy - sz * 0.18, cx + sz * 0.04, cy - sz * 0.18, 1.1, Color::from_rgba(220, 238, 210, 220));
            draw_plus_badge(cx + sz * 0.26, cy + sz * 0.20, sz * 0.24, green);
        }
        CmdBtnIcon::AddRegDivs => {
            draw_circle(cx - sz * 0.10, cy - sz * 0.12, sz * 0.22, sky);
            draw_triangle(
                vec2(cx - sz * 0.28, cy - sz * 0.02),
                vec2(cx + sz * 0.08, cy - sz * 0.02),
                vec2(cx - sz * 0.10, cy + sz * 0.34),
                sky,
            );
            draw_circle(cx - sz * 0.10, cy - sz * 0.12, sz * 0.09, Color::from_rgba(20, 28, 36, 255));
            draw_plus_badge(cx + sz * 0.26, cy + sz * 0.20, sz * 0.24, green);
        }
        CmdBtnIcon::ToMarshal => {
            draw_star5(cx + sz * 0.12, cy - sz * 0.18, sz * 0.22, GOLD);
            draw_line(cx - sz * 0.24, cy + sz * 0.30, cx - sz * 0.02, cy + sz * 0.02, th, steel);
            draw_triangle(
                vec2(cx + sz * 0.06, cy - sz * 0.06),
                vec2(cx - sz * 0.14, cy - sz * 0.02),
                vec2(cx + sz * 0.02, cy + sz * 0.14),
                steel,
            );
        }
        CmdBtnIcon::FromMarshal => {
            draw_star5(cx - sz * 0.18, cy - sz * 0.12, sz * 0.20, GOLD);
            draw_line(cx - sz * 0.02, cy + sz * 0.12, cx + sz * 0.30, cy + sz * 0.12, th, red);
            draw_triangle(
                vec2(cx + sz * 0.40, cy + sz * 0.12),
                vec2(cx + sz * 0.20, cy - sz * 0.06),
                vec2(cx + sz * 0.20, cy + sz * 0.30),
                red,
            );
        }
        CmdBtnIcon::Frontline => {
            draw_line(cx - sz * 0.36, cy + sz * 0.24, cx - sz * 0.10, cy - sz * 0.08, th, sky);
            draw_line(cx - sz * 0.10, cy - sz * 0.08, cx + sz * 0.10, cy + sz * 0.16, th, sky);
            draw_line(cx + sz * 0.10, cy + sz * 0.16, cx + sz * 0.36, cy - sz * 0.20, th, red);
        }
        CmdBtnIcon::FrontlineGroup => {
            draw_line(cx - sz * 0.38, cy + sz * 0.16, cx - sz * 0.06, cy - sz * 0.18, th, GOLD);
            draw_line(cx - sz * 0.06, cy - sz * 0.18, cx + sz * 0.16, cy + sz * 0.06, th, GOLD);
            draw_line(cx + sz * 0.16, cy + sz * 0.06, cx + sz * 0.38, cy - sz * 0.26, th, red);
            draw_line(cx - sz * 0.34, cy + sz * 0.32, cx + sz * 0.34, cy + sz * 0.32, th, sky);
        }
        CmdBtnIcon::PlanPlay => {
            draw_triangle(
                vec2(cx - sz * 0.22, cy - sz * 0.32),
                vec2(cx - sz * 0.22, cy + sz * 0.32),
                vec2(cx + sz * 0.34, cy),
                green,
            );
        }
        CmdBtnIcon::PlanStop => {
            draw_rectangle(cx - sz * 0.24, cy - sz * 0.24, sz * 0.48, sz * 0.48, red);
        }
        CmdBtnIcon::Collapse => {
            draw_line(cx + sz * 0.12, cy - sz * 0.26, cx - sz * 0.18, cy, th, GOLD);
            draw_line(cx - sz * 0.18, cy, cx + sz * 0.12, cy + sz * 0.26, th, GOLD);
            draw_line(cx + sz * 0.30, cy - sz * 0.20, cx + sz * 0.04, cy, th * 0.85, steel);
            draw_line(cx + sz * 0.04, cy, cx + sz * 0.30, cy + sz * 0.20, th * 0.85, steel);
        }
        CmdBtnIcon::Expand => {
            draw_line(cx - sz * 0.12, cy - sz * 0.26, cx + sz * 0.18, cy, th, GOLD);
            draw_line(cx + sz * 0.18, cy, cx - sz * 0.12, cy + sz * 0.26, th, GOLD);
            draw_line(cx - sz * 0.30, cy - sz * 0.20, cx - sz * 0.04, cy, th * 0.85, steel);
            draw_line(cx - sz * 0.04, cy, cx - sz * 0.30, cy + sz * 0.20, th * 0.85, steel);
        }
        CmdBtnIcon::ClearFront => {
            draw_line(cx - sz * 0.32, cy + sz * 0.22, cx + sz * 0.32, cy - sz * 0.22, th, steel);
            draw_line(cx - sz * 0.24, cy - sz * 0.24, cx + sz * 0.24, cy + sz * 0.24, th, red);
        }
        CmdBtnIcon::Delete => {
            draw_rectangle_lines(cx - sz * 0.22, cy - sz * 0.12, sz * 0.44, sz * 0.46, th * 0.9, WHITE);
            draw_line(cx - sz * 0.30, cy - sz * 0.14, cx + sz * 0.30, cy - sz * 0.14, th, WHITE);
            draw_line(cx - sz * 0.10, cy - sz * 0.28, cx + sz * 0.10, cy - sz * 0.28, th, WHITE);
            draw_line(cx - sz * 0.07, cy, cx - sz * 0.07, cy + sz * 0.24, 1.0, Color::from_rgba(255, 200, 195, 240));
            draw_line(cx + sz * 0.07, cy, cx + sz * 0.07, cy + sz * 0.24, 1.0, Color::from_rgba(255, 200, 195, 240));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn ui_cmd_icon_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    icon: CmdBtnIcon,
    label: &str,
    active: bool,
    danger: bool,
    vertical: bool,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> bool {
    let clicked = tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false);
    let (bg, brd) = if danger {
        (Color::from_rgba(140, 36, 36, 248), Color::from_rgba(235, 118, 108, 255))
    } else if active {
        (Color::from_rgba(148, 114, 42, 248), GOLD)
    } else {
        (Color::from_rgba(32, 39, 50, 246), Color::from_rgba(108, 120, 136, 235))
    };
    draw_rectangle(x, y, w, h, bg);
    draw_rectangle(
        x + 1.0,
        y + 1.0,
        w - 2.0,
        2.0 * s,
        if danger {
            Color::from_rgba(220, 96, 86, 220)
        } else if active {
            GOLD
        } else {
            Color::from_rgba(74, 86, 104, 180)
        },
    );
    draw_rectangle_lines(x, y, w, h, 1.2 * s, brd);

    if vertical {
        draw_cmd_btn_icon(icon, x + w * 0.5, y + h * 0.36, 22.0 * s);
        draw_txt_centered(label, x + w * 0.5, y + h - 7.5 * s, 9.6 * s, WHITE, font);
    } else {
        let isz = (h * 0.62).min(15.5 * s);
        draw_cmd_btn_icon(icon, x + 10.0 * s, y + h * 0.5, isz);
        let tx = x + 19.0 * s;
        let max_tw = (w - 22.0 * s).max(10.0);
        let mut fsz = (9.6 * s).round().max(8.0) as u16;
        let min_fsz = (7.2 * s).round().max(7.0) as u16;
        while fsz > min_fsz && measure_text(label, font, fsz, 1.0).width > max_tw {
            fsz -= 1;
        }
        draw_text_ex(
            label,
            tx,
            y + h * 0.66,
            TextParams { font, font_size: fsz, color: WHITE, ..Default::default() },
        );
    }
    clicked
}

const ICON_SMALL: [u8; 16 * 16 * 4] = [
    0x13,0x1b,0x28,0xf9,0x0f,0x1a,0x2b,0xf8,0x16,0x1f,0x2d,0xf9,0x24,0x29,0x2f,0xfd,0x24,0x2a,0x30,0xfa,0x25,0x2b,0x32,0xfd,0x25,0x2b,0x34,0xfa,0x26,0x2c,0x33,0xfc,
    0x26,0x2c,0x33,0xfc,0x25,0x2b,0x34,0xfa,0x25,0x2b,0x32,0xfd,0x24,0x2a,0x30,0xfa,0x24,0x29,0x2f,0xfd,0x16,0x1f,0x2d,0xf9,0x0f,0x1a,0x2b,0xf8,0x13,0x1b,0x28,0xf9,
    0x0f,0x1a,0x2b,0xf8,0x27,0x2b,0x2e,0xf6,0x48,0x43,0x32,0xf9,0x3b,0x3a,0x33,0xfe,0x3c,0x3c,0x35,0xfc,0x3e,0x3e,0x36,0xfe,0x3e,0x3e,0x37,0xfc,0x3c,0x3d,0x37,0xfd,
    0x3c,0x3d,0x37,0xfd,0x3e,0x3e,0x37,0xfc,0x3e,0x3e,0x36,0xfe,0x3c,0x3c,0x35,0xfc,0x3b,0x3a,0x33,0xfe,0x48,0x43,0x32,0xf9,0x28,0x2c,0x2e,0xf6,0x0f,0x1a,0x2b,0xf8,
    0x16,0x1f,0x2d,0xf9,0x48,0x43,0x32,0xf9,0x1e,0x27,0x34,0xf6,0x13,0x20,0x36,0xf8,0x18,0x25,0x3a,0xf5,0x14,0x22,0x3b,0xf8,0x17,0x26,0x3c,0xf8,0x21,0x2c,0x3d,0xfa,
    0x21,0x2c,0x3d,0xfa,0x17,0x26,0x3c,0xf8,0x14,0x22,0x3b,0xf8,0x18,0x25,0x3a,0xf5,0x13,0x20,0x36,0xf8,0x1d,0x27,0x34,0xf6,0x48,0x43,0x32,0xf9,0x17,0x1f,0x2d,0xf9,
    0x24,0x29,0x2f,0xfd,0x3b,0x3a,0x33,0xfd,0x13,0x20,0x36,0xf8,0x1f,0x29,0x39,0xfb,0x16,0x23,0x38,0xf8,0x31,0x38,0x3e,0xfa,0x41,0x42,0x3f,0xe9,0x43,0x44,0x3f,0xe2,
    0x41,0x44,0x40,0xe2,0x3f,0x43,0x40,0xe8,0x31,0x38,0x3e,0xfa,0x17,0x23,0x39,0xf8,0x1f,0x2a,0x39,0xfb,0x13,0x20,0x36,0xf8,0x3a,0x3a,0x34,0xfd,0x25,0x2a,0x2f,0xfd,
    0x24,0x2a,0x30,0xfa,0x3c,0x3c,0x35,0xfb,0x16,0x24,0x39,0xf5,0x1e,0x2b,0x3d,0xf8,0x54,0x56,0x53,0xf8,0x36,0x3e,0x3e,0xe5,0x0a,0x25,0x39,0xde,0x2c,0x3b,0x39,0xea,
    0x33,0x39,0x35,0xea,0x13,0x23,0x34,0xde,0x37,0x3e,0x3f,0xe5,0x52,0x54,0x51,0xf7,0x1e,0x2b,0x3c,0xf7,0x16,0x24,0x39,0xf5,0x3c,0x3c,0x35,0xfb,0x25,0x2a,0x30,0xfa,
    0x25,0x2b,0x32,0xfd,0x3e,0x3d,0x36,0xfe,0x15,0x23,0x3b,0xf8,0x2a,0x32,0x3b,0xfb,0x4e,0x55,0x55,0xec,0x70,0x6a,0x56,0xee,0x8b,0x51,0x32,0xf6,0x9d,0x56,0x36,0xfd,
    0x66,0x62,0x50,0xfd,0x5b,0x5c,0x4a,0xf6,0x66,0x64,0x51,0xec,0x4d,0x53,0x52,0xe9,0x2a,0x32,0x3b,0xfb,0x15,0x23,0x3b,0xf8,0x3d,0x3d,0x36,0xfd,0x26,0x2c,0x32,0xfd,
    0x25,0x2c,0x32,0xfb,0x40,0x3e,0x37,0xfb,0x14,0x24,0x3d,0xf6,0x3e,0x41,0x40,0xf2,0x0c,0x21,0x34,0xde,0x53,0x48,0x3a,0xed,0xaa,0x2b,0x26,0xff,0x87,0x20,0x23,0xff,
    0x1c,0x38,0x57,0xff,0x28,0x47,0x64,0xff,0x48,0x48,0x39,0xeb,0x0e,0x20,0x33,0xde,0x3e,0x41,0x40,0xf2,0x14,0x24,0x3d,0xf6,0x3e,0x3e,0x37,0xfb,0x26,0x2c,0x32,0xfb,
    0x26,0x2c,0x33,0xfc,0x3f,0x3f,0x38,0xfd,0x17,0x25,0x3d,0xf9,0x44,0x45,0x3e,0xf1,0x25,0x31,0x37,0xea,0x61,0x55,0x39,0xf2,0x8b,0x41,0x32,0xff,0x60,0x3f,0x34,0xff,
    0x47,0x44,0x40,0xff,0x56,0x4d,0x4c,0xff,0x5b,0x55,0x3a,0xf0,0x27,0x32,0x37,0xea,0x44,0x45,0x3e,0xf1,0x17,0x25,0x3d,0xf9,0x3e,0x3e,0x38,0xfd,0x27,0x2d,0x34,0xfc,
    0x26,0x2c,0x33,0xfc,0x3f,0x3f,0x38,0xfd,0x15,0x25,0x3d,0xf8,0x40,0x43,0x40,0xf2,0x17,0x26,0x33,0xe2,0x2e,0x36,0x3a,0xe7,0x58,0x62,0x5e,0xff,0x19,0x3a,0x55,0xff,
    0x84,0x25,0x24,0xff,0xa3,0x4c,0x30,0xfc,0x24,0x34,0x38,0xe5,0x17,0x25,0x33,0xe2,0x40,0x43,0x40,0xf2,0x15,0x25,0x3d,0xf8,0x3e,0x3e,0x38,0xfd,0x27,0x2d,0x33,0xfc,
    0x25,0x2c,0x32,0xfb,0x3e,0x3e,0x37,0xfb,0x14,0x24,0x3d,0xf6,0x31,0x37,0x3f,0xf6,0x39,0x43,0x46,0xe7,0x49,0x56,0x5f,0xea,0x48,0x50,0x49,0xeb,0x5b,0x5d,0x50,0xfc,
    0x9a,0x4e,0x31,0xfc,0x55,0x4d,0x3b,0xeb,0x4a,0x5b,0x63,0xec,0x39,0x43,0x48,0xe6,0x32,0x39,0x3f,0xf6,0x14,0x24,0x3d,0xf6,0x3e,0x3e,0x37,0xfb,0x26,0x2c,0x33,0xfb,
    0x25,0x2b,0x32,0xfd,0x3e,0x3e,0x37,0xfd,0x17,0x25,0x3a,0xf8,0x21,0x2d,0x3e,0xfc,0x67,0x64,0x5a,0xf5,0x49,0x43,0x40,0xe7,0x1f,0x22,0x32,0xe5,0x5c,0x4b,0x36,0xef,
    0x57,0x4a,0x34,0xef,0x1e,0x22,0x33,0xe5,0x4b,0x45,0x41,0xe8,0x6a,0x66,0x5c,0xf6,0x21,0x2d,0x3d,0xfb,0x17,0x25,0x3b,0xf8,0x3d,0x3d,0x37,0xfd,0x26,0x2c,0x32,0xfd,
    0x24,0x2a,0x30,0xfa,0x3d,0x3c,0x35,0xfb,0x16,0x25,0x39,0xf5,0x1e,0x29,0x3b,0xf7,0x6e,0x2e,0x27,0xfc,0xa0,0x34,0x28,0xff,0xa2,0x41,0x31,0xff,0xa8,0x62,0x40,0xfc,
    0xac,0x65,0x41,0xfc,0xa5,0x4b,0x35,0xff,0x9f,0x32,0x27,0xff,0x6f,0x2f,0x27,0xfd,0x1e,0x28,0x3a,0xf7,0x16,0x25,0x3a,0xf5,0x3c,0x3c,0x35,0xfb,0x25,0x2a,0x30,0xfa,
    0x24,0x29,0x2f,0xfd,0x3b,0x3a,0x33,0xfd,0x13,0x21,0x36,0xf8,0x22,0x29,0x38,0xfb,0x33,0x2d,0x38,0xf9,0x39,0x35,0x3d,0xfb,0x39,0x38,0x3f,0xf8,0x3d,0x40,0x43,0xfb,
    0x3e,0x42,0x43,0xfb,0x39,0x39,0x41,0xf7,0x39,0x35,0x3d,0xfb,0x33,0x2d,0x38,0xf9,0x22,0x29,0x38,0xfb,0x13,0x20,0x36,0xf8,0x3a,0x3a,0x33,0xfd,0x25,0x2a,0x2f,0xfd,
    0x16,0x1f,0x2d,0xf9,0x48,0x43,0x32,0xf9,0x1d,0x26,0x34,0xf6,0x13,0x20,0x36,0xf8,0x12,0x24,0x3a,0xf5,0x11,0x23,0x3b,0xf8,0x12,0x24,0x3d,0xf5,0x13,0x24,0x3c,0xf7,
    0x12,0x23,0x3c,0xf7,0x12,0x24,0x3d,0xf5,0x11,0x23,0x3b,0xf8,0x12,0x24,0x3a,0xf5,0x13,0x20,0x36,0xf8,0x1b,0x26,0x34,0xf6,0x48,0x43,0x32,0xf9,0x17,0x20,0x2d,0xf9,
    0x0f,0x1a,0x2b,0xf8,0x28,0x2c,0x2e,0xf7,0x48,0x43,0x32,0xf9,0x3a,0x3a,0x33,0xfe,0x3d,0x3c,0x35,0xfc,0x3e,0x3d,0x36,0xfe,0x3e,0x3e,0x37,0xfc,0x3f,0x3e,0x38,0xfe,
    0x3f,0x3f,0x38,0xfe,0x3e,0x3e,0x37,0xfc,0x3e,0x3d,0x36,0xfe,0x3d,0x3c,0x35,0xfc,0x3a,0x3a,0x33,0xfe,0x48,0x43,0x32,0xf9,0x29,0x2c,0x2e,0xf7,0x0f,0x1a,0x2b,0xf8,
    0x13,0x1b,0x28,0xf9,0x0f,0x1a,0x2b,0xf8,0x17,0x20,0x2d,0xf9,0x25,0x2a,0x2f,0xfd,0x25,0x2a,0x30,0xfa,0x26,0x2c,0x32,0xfd,0x26,0x2c,0x34,0xfa,0x27,0x2d,0x33,0xfc,
    0x27,0x2d,0x33,0xfc,0x26,0x2c,0x34,0xfa,0x26,0x2c,0x32,0xfd,0x25,0x2a,0x30,0xfa,0x25,0x2a,0x2f,0xfd,0x17,0x20,0x2d,0xf9,0x0f,0x1a,0x2b,0xf8,0x13,0x1b,0x28,0xf9,
];

const ICON_MEDIUM: [u8; 32 * 32 * 4] = [
    0x11,0x1a,0x27,0xff,0x12,0x1b,0x28,0xfd,0x13,0x1c,0x29,0xf4,0x14,0x1d,0x2b,0xff,0x16,0x1f,0x2c,0xff,0x16,0x20,0x2d,0xf5,0x15,0x1f,0x2e,0xfc,0x15,0x20,0x30,0xff,
    0x16,0x20,0x30,0xfa,0x16,0x21,0x31,0xf5,0x17,0x22,0x33,0xff,0x17,0x22,0x33,0xff,0x18,0x22,0x34,0xf3,0x18,0x23,0x34,0xfe,0x18,0x23,0x34,0xff,0x17,0x23,0x34,0xf8,
    0x17,0x23,0x34,0xf7,0x18,0x23,0x34,0xff,0x18,0x23,0x34,0xfe,0x18,0x22,0x34,0xf2,0x17,0x22,0x33,0xff,0x17,0x22,0x33,0xff,0x16,0x21,0x31,0xf6,0x15,0x20,0x31,0xf9,
    0x15,0x20,0x30,0xff,0x15,0x1f,0x2e,0xfd,0x17,0x20,0x2e,0xf3,0x16,0x1f,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1c,0x2a,0xf5,0x12,0x1b,0x28,0xfc,0x12,0x1a,0x27,0xff,
    0x12,0x1b,0x28,0xfc,0x13,0x1c,0x29,0xf9,0x14,0x1d,0x2b,0xf0,0x16,0x1f,0x2c,0xfc,0x0e,0x1a,0x2e,0xfc,0x0e,0x1b,0x2e,0xf2,0x1a,0x22,0x2e,0xfc,0x1c,0x24,0x30,0xff,
    0x1c,0x24,0x30,0xfa,0x1d,0x25,0x31,0xf6,0x1d,0x26,0x32,0xff,0x1d,0x26,0x33,0xff,0x1e,0x26,0x33,0xf4,0x1e,0x26,0x33,0xfe,0x1e,0x27,0x34,0xff,0x1d,0x27,0x34,0xf8,
    0x1d,0x27,0x34,0xf7,0x1e,0x27,0x34,0xff,0x1e,0x27,0x34,0xfe,0x1e,0x26,0x33,0xf3,0x1d,0x26,0x33,0xff,0x1d,0x26,0x32,0xff,0x1c,0x25,0x31,0xf7,0x1b,0x24,0x31,0xf9,
    0x1c,0x24,0x30,0xff,0x1a,0x22,0x2e,0xfd,0x0f,0x1b,0x2e,0xf1,0x0e,0x1a,0x2e,0xfc,0x16,0x1f,0x2d,0xfc,0x14,0x1d,0x2b,0xf1,0x13,0x1c,0x2a,0xf8,0x12,0x1b,0x28,0xfc,
    0x13,0x1c,0x29,0xf3,0x14,0x1d,0x2b,0xf1,0x17,0x20,0x2e,0xe8,0x0b,0x18,0x2d,0xf4,0x39,0x37,0x2d,0xf3,0x69,0x59,0x31,0xf3,0x67,0x58,0x32,0xfe,0x66,0x57,0x33,0xff,
    0x66,0x58,0x33,0xfd,0x67,0x59,0x33,0xfb,0x67,0x59,0x35,0xff,0x67,0x59,0x35,0xff,0x69,0x59,0x35,0xfa,0x67,0x59,0x35,0xff,0x67,0x59,0x36,0xff,0x68,0x5a,0x35,0xfc,
    0x68,0x5a,0x35,0xfb,0x67,0x59,0x36,0xff,0x67,0x59,0x35,0xff,0x69,0x5a,0x35,0xf9,0x67,0x59,0x35,0xff,0x67,0x59,0x35,0xff,0x67,0x59,0x33,0xfb,0x67,0x59,0x33,0xfc,
    0x66,0x58,0x33,0xff,0x67,0x58,0x33,0xfe,0x6a,0x59,0x31,0xf4,0x3b,0x38,0x2d,0xf3,0x0b,0x18,0x2d,0xf4,0x16,0x20,0x2d,0xe9,0x14,0x1d,0x2b,0xf0,0x13,0x1c,0x29,0xf3,
    0x14,0x1d,0x2b,0xff,0x16,0x1f,0x2c,0xfd,0x0b,0x18,0x2d,0xf4,0x5a,0x4f,0x32,0xff,0x6f,0x5f,0x35,0xff,0x2a,0x2f,0x35,0xf5,0x1b,0x25,0x34,0xfc,0x1b,0x26,0x36,0xff,
    0x1b,0x26,0x37,0xfa,0x1c,0x27,0x38,0xf5,0x1d,0x28,0x39,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x2a,0x3b,0xf2,0x1d,0x29,0x3a,0xfe,0x1e,0x2a,0x3b,0xff,0x1d,0x2a,0x3b,0xf8,
    0x1d,0x2a,0x3b,0xf7,0x1e,0x2a,0x3b,0xff,0x1e,0x29,0x3a,0xfe,0x1d,0x29,0x3b,0xf1,0x1d,0x29,0x39,0xff,0x1d,0x28,0x39,0xff,0x1b,0x27,0x37,0xf6,0x1b,0x26,0x37,0xf9,
    0x1b,0x26,0x36,0xff,0x1b,0x25,0x34,0xfd,0x29,0x30,0x35,0xf4,0x6d,0x5d,0x35,0xff,0x5d,0x51,0x33,0xff,0x0b,0x18,0x2d,0xf5,0x16,0x1f,0x2c,0xfc,0x14,0x1d,0x2b,0xff,
    0x16,0x1f,0x2c,0xff,0x0e,0x1a,0x2e,0xfd,0x39,0x37,0x2d,0xf2,0x6f,0x5f,0x35,0xff,0x12,0x1f,0x33,0xff,0x11,0x1f,0x33,0xf5,0x1a,0x24,0x35,0xfd,0x1a,0x26,0x37,0xff,
    0x1a,0x26,0x37,0xfc,0x1b,0x27,0x38,0xf7,0x1c,0x28,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1d,0x28,0x3b,0xf5,0x1f,0x2a,0x3b,0xff,0x1f,0x2b,0x3c,0xff,0x1d,0x29,0x3b,0xf9,
    0x1d,0x2a,0x3b,0xf8,0x1f,0x2b,0x3c,0xff,0x1f,0x2a,0x3b,0xff,0x1d,0x29,0x3b,0xf4,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x3a,0xff,0x1b,0x27,0x38,0xf8,0x1a,0x25,0x36,0xfb,
    0x1a,0x26,0x37,0xff,0x1a,0x24,0x35,0xff,0x12,0x1f,0x33,0xf4,0x10,0x1e,0x33,0xff,0x6d,0x5d,0x35,0xff,0x3d,0x39,0x2c,0xf4,0x0e,0x1a,0x2e,0xfc,0x16,0x1f,0x2c,0xff,
    0x16,0x20,0x2d,0xf4,0x0e,0x1b,0x2e,0xf2,0x69,0x59,0x31,0xf3,0x2a,0x31,0x35,0xf4,0x12,0x1f,0x33,0xf3,0x1d,0x27,0x36,0xe9,0x1a,0x26,0x37,0xf1,0x1c,0x27,0x38,0xf4,
    0x1c,0x28,0x39,0xef,0x1d,0x29,0x3a,0xea,0x1e,0x29,0x3b,0xf4,0x20,0x2c,0x3c,0xf3,0x1b,0x28,0x3d,0xe7,0x16,0x25,0x3d,0xf3,0x16,0x25,0x3e,0xf6,0x23,0x2d,0x3d,0xf4,
    0x22,0x2e,0x3d,0xf3,0x16,0x26,0x3e,0xf6,0x16,0x25,0x3d,0xf3,0x1b,0x29,0x3e,0xe6,0x1f,0x2c,0x3c,0xf3,0x1e,0x29,0x3b,0xf4,0x1d,0x29,0x3a,0xeb,0x1c,0x28,0x39,0xee,
    0x1c,0x27,0x38,0xf4,0x1a,0x25,0x36,0xf2,0x1c,0x27,0x36,0xe8,0x13,0x1f,0x33,0xf3,0x27,0x2d,0x35,0xf4,0x6c,0x5b,0x31,0xf3,0x0f,0x1b,0x2e,0xf1,0x16,0x20,0x2d,0xf4,
    0x15,0x1f,0x2e,0xfc,0x1a,0x22,0x2e,0xfc,0x67,0x58,0x33,0xff,0x1b,0x25,0x34,0xfc,0x1a,0x24,0x35,0xfc,0x1b,0x26,0x37,0xf1,0x1b,0x26,0x38,0xf9,0x1c,0x28,0x39,0xfc,
    0x1c,0x29,0x3a,0xf7,0x1f,0x2b,0x3c,0xf2,0x1d,0x2a,0x3d,0xfc,0x16,0x25,0x3e,0xfd,0x2c,0x34,0x3e,0xf4,0x4a,0x49,0x3e,0xfb,0x57,0x53,0x40,0xf1,0x67,0x5f,0x40,0xec,
    0x67,0x5e,0x41,0xeb,0x57,0x53,0x40,0xf1,0x4a,0x49,0x3e,0xfb,0x2e,0x35,0x3e,0xf3,0x16,0x25,0x3e,0xfd,0x1d,0x2a,0x3d,0xfc,0x1f,0x2b,0x3c,0xf3,0x1d,0x29,0x3b,0xf6,
    0x1c,0x28,0x39,0xfc,0x1b,0x26,0x38,0xfa,0x1a,0x26,0x37,0xf0,0x1a,0x25,0x35,0xfc,0x19,0x24,0x34,0xfc,0x67,0x58,0x33,0xfe,0x1c,0x24,0x2e,0xfc,0x14,0x1f,0x2e,0xfc,
    0x15,0x20,0x30,0xff,0x1c,0x24,0x30,0xff,0x66,0x58,0x33,0xff,0x1b,0x26,0x36,0xff,0x1a,0x26,0x37,0xff,0x1b,0x27,0x37,0xf6,0x1c,0x28,0x39,0xfe,0x1d,0x29,0x3c,0xff,
    0x1e,0x2a,0x3b,0xfb,0x1a,0x29,0x3f,0xf6,0x22,0x2e,0x40,0xff,0x56,0x50,0x3f,0xfc,0x60,0x5a,0x40,0xe5,0x43,0x48,0x41,0xd6,0x25,0x36,0x43,0xcb,0x3b,0x42,0x3f,0xd8,
    0x37,0x3f,0x3e,0xd9,0x25,0x36,0x44,0xca,0x43,0x47,0x41,0xd5,0x60,0x5a,0x40,0xe4,0x57,0x52,0x3e,0xfb,0x23,0x2e,0x40,0xff,0x19,0x28,0x3e,0xf7,0x1e,0x2a,0x3c,0xfa,
    0x1d,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xff,0x1c,0x27,0x38,0xf5,0x1b,0x26,0x37,0xff,0x19,0x25,0x36,0xff,0x66,0x58,0x33,0xff,0x1e,0x25,0x30,0xff,0x15,0x20,0x30,0xff,
    0x16,0x20,0x30,0xfa,0x1c,0x24,0x30,0xfa,0x66,0x58,0x33,0xfd,0x1b,0x26,0x37,0xfa,0x1a,0x26,0x38,0xfa,0x1c,0x28,0x39,0xef,0x1c,0x29,0x3a,0xf7,0x1f,0x2b,0x3e,0xfa,
    0x1e,0x2c,0x41,0xf7,0x28,0x30,0x37,0xf4,0x66,0x5d,0x41,0xf4,0x3c,0x42,0x3f,0xda,0x10,0x24,0x3b,0xdb,0x0f,0x22,0x37,0xe4,0x08,0x1c,0x36,0xe6,0x32,0x37,0x36,0xf3,
    0x2e,0x34,0x35,0xf3,0x08,0x1c,0x37,0xe6,0x0f,0x22,0x37,0xe4,0x0f,0x23,0x3b,0xdc,0x3a,0x41,0x3d,0xda,0x66,0x5d,0x41,0xf3,0x2b,0x31,0x38,0xf5,0x1c,0x2b,0x40,0xf7,
    0x1f,0x2b,0x3e,0xfa,0x1c,0x29,0x3a,0xf8,0x1c,0x28,0x39,0xee,0x1b,0x26,0x38,0xfa,0x19,0x25,0x37,0xfa,0x66,0x58,0x34,0xfd,0x1e,0x25,0x30,0xfa,0x15,0x20,0x30,0xfa,
    0x16,0x21,0x31,0xf5,0x1d,0x25,0x31,0xf6,0x68,0x59,0x33,0xfb,0x1c,0x27,0x38,0xf5,0x1c,0x27,0x39,0xf5,0x1d,0x29,0x3a,0xea,0x1e,0x2b,0x3c,0xf2,0x1b,0x28,0x3d,0xf5,
    0x84,0x80,0x6a,0xf7,0x87,0x80,0x64,0xef,0x1f,0x2a,0x30,0xdc,0x00,0x15,0x36,0xe5,0x05,0x19,0x35,0xe4,0x06,0x1b,0x34,0xea,0x02,0x1c,0x37,0xe2,0x44,0x49,0x39,0xf3,
    0x46,0x44,0x34,0xf3,0x07,0x1c,0x36,0xe2,0x07,0x1a,0x33,0xea,0x04,0x19,0x36,0xe4,0x00,0x16,0x36,0xe6,0x1d,0x28,0x30,0xdb,0x81,0x7a,0x60,0xf0,0x85,0x80,0x68,0xf3,
    0x1a,0x28,0x3c,0xf2,0x1f,0x2a,0x3c,0xf4,0x1d,0x29,0x3a,0xea,0x1c,0x27,0x39,0xf5,0x1a,0x26,0x38,0xf5,0x67,0x58,0x33,0xfb,0x1f,0x26,0x31,0xf6,0x15,0x21,0x31,0xf5,
    0x17,0x22,0x33,0xff,0x1d,0x26,0x32,0xff,0x67,0x59,0x34,0xff,0x1d,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x29,0x3b,0xf6,0x1f,0x2b,0x3d,0xfd,0x1c,0x2a,0x3f,0xff,
    0x57,0x52,0x3f,0xf6,0x6c,0x7a,0x8b,0xef,0x68,0x71,0x78,0xf0,0x59,0x56,0x39,0xe4,0x6f,0x6a,0x45,0xe5,0x8a,0x76,0x41,0xf2,0x9d,0x78,0x3e,0xf8,0xb8,0x84,0x3e,0xfd,
    0xa0,0x8a,0x4a,0xfd,0x8c,0x7c,0x46,0xf8,0x87,0x77,0x42,0xf2,0x76,0x6a,0x42,0xe5,0x5c,0x56,0x39,0xe3,0x61,0x6a,0x73,0xf1,0x6c,0x7a,0x8c,0xed,0x4e,0x4b,0x3a,0xed,
    0x1d,0x2a,0x3d,0xff,0x1f,0x2b,0x3e,0xfe,0x1d,0x29,0x3b,0xf5,0x1d,0x28,0x3a,0xff,0x1b,0x27,0x39,0xff,0x67,0x59,0x35,0xff,0x1f,0x27,0x32,0xff,0x16,0x22,0x33,0xff,
    0x17,0x22,0x33,0xff,0x1d,0x26,0x33,0xff,0x67,0x59,0x35,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1f,0x2a,0x3c,0xf4,0x19,0x27,0x3d,0xfc,0x3b,0x3f,0x41,0xff,
    0x53,0x50,0x3b,0xe8,0x02,0x14,0x30,0xdf,0x6e,0x6f,0x60,0xf7,0xd0,0xa2,0x53,0xff,0xb2,0x51,0x2e,0xff,0xa5,0x3e,0x2d,0xff,0x96,0x26,0x27,0xff,0xa1,0x3a,0x2a,0xff,
    0x43,0x52,0x59,0xff,0x23,0x3e,0x5f,0xff,0x42,0x52,0x5b,0xff,0x62,0x67,0x5b,0xff,0xb0,0x92,0x45,0xfb,0x6b,0x66,0x54,0xef,0x04,0x15,0x2f,0xdd,0x50,0x4e,0x3a,0xe8,
    0x3e,0x41,0x41,0xff,0x18,0x27,0x3e,0xfd,0x1f,0x2b,0x3c,0xf3,0x1d,0x29,0x3a,0xff,0x1b,0x27,0x3a,0xff,0x67,0x59,0x35,0xff,0x1f,0x27,0x33,0xff,0x17,0x22,0x33,0xff,
    0x18,0x23,0x34,0xf2,0x1e,0x26,0x33,0xf3,0x69,0x59,0x35,0xfa,0x1d,0x29,0x3b,0xf2,0x1d,0x28,0x3b,0xf3,0x20,0x2b,0x3d,0xe8,0x18,0x27,0x3f,0xf0,0x59,0x53,0x3f,0xf4,
    0x2b,0x37,0x3e,0xd7,0x12,0x22,0x38,0xe2,0x02,0x1a,0x32,0xdf,0x94,0x70,0x40,0xef,0x94,0x21,0x25,0xff,0x86,0x1b,0x25,0xfe,0x85,0x1a,0x24,0xff,0xa5,0x40,0x2c,0xff,
    0x4b,0x57,0x59,0xff,0x12,0x32,0x5c,0xff,0x14,0x33,0x5b,0xfe,0x1e,0x3c,0x60,0xff,0x80,0x70,0x3f,0xf1,0x05,0x14,0x27,0xdd,0x11,0x25,0x3b,0xe3,0x28,0x35,0x3f,0xd6,
    0x5b,0x55,0x3e,0xf3,0x18,0x28,0x3f,0xf1,0x21,0x2c,0x3d,0xe7,0x1d,0x28,0x3b,0xf3,0x1b,0x28,0x3b,0xf2,0x69,0x59,0x35,0xfa,0x20,0x28,0x33,0xf4,0x17,0x22,0x34,0xf2,
    0x18,0x23,0x34,0xfe,0x1e,0x27,0x34,0xfe,0x67,0x59,0x35,0xfe,0x1e,0x29,0x3a,0xfe,0x1d,0x29,0x3b,0xfe,0x1d,0x2b,0x3e,0xf2,0x22,0x2e,0x3f,0xfd,0x5c,0x55,0x3e,0xf1,
    0x11,0x25,0x3b,0xd9,0x14,0x23,0x36,0xea,0x04,0x1e,0x3a,0xdf,0x8c,0x6e,0x3e,0xf1,0x9d,0x30,0x29,0xff,0x87,0x1e,0x26,0xfe,0x9a,0x23,0x28,0xff,0x61,0x25,0x22,0xff,
    0x21,0x33,0x40,0xff,0x20,0x3d,0x62,0xff,0x19,0x35,0x5b,0xfe,0x32,0x47,0x5e,0xff,0x85,0x73,0x3e,0xef,0x09,0x1c,0x35,0xdf,0x12,0x23,0x36,0xea,0x10,0x24,0x3a,0xd9,
    0x5b,0x55,0x3e,0xef,0x24,0x2f,0x40,0xfe,0x1d,0x2a,0x3e,0xf1,0x1e,0x2a,0x3b,0xfe,0x1c,0x28,0x3a,0xfe,0x67,0x59,0x35,0xfe,0x20,0x28,0x33,0xfe,0x17,0x23,0x34,0xfe,
    0x18,0x23,0x34,0xff,0x1e,0x27,0x34,0xff,0x67,0x59,0x35,0xff,0x1e,0x2a,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1c,0x29,0x3d,0xf5,0x2e,0x37,0x40,0xff,0x59,0x53,0x3e,0xed,
    0x14,0x25,0x38,0xe1,0x1e,0x29,0x33,0xf3,0x12,0x24,0x36,0xe7,0x89,0x6e,0x3d,0xf5,0xaa,0x3a,0x29,0xff,0x90,0x25,0x25,0xff,0x7a,0x22,0x24,0xff,0x70,0x3b,0x2c,0xff,
    0x36,0x48,0x48,0xff,0x1c,0x36,0x50,0xff,0x1e,0x3e,0x5b,0xff,0x3a,0x52,0x60,0xff,0x83,0x71,0x3c,0xf1,0x18,0x26,0x35,0xe5,0x21,0x2d,0x35,0xf3,0x14,0x26,0x39,0xe1,
    0x58,0x54,0x3e,0xec,0x31,0x38,0x40,0xff,0x1b,0x29,0x3d,0xf4,0x1e,0x2a,0x3c,0xff,0x1c,0x28,0x3b,0xff,0x67,0x59,0x36,0xff,0x20,0x28,0x34,0xff,0x17,0x23,0x34,0xff,
    0x17,0x22,0x34,0xf8,0x1d,0x27,0x34,0xf8,0x68,0x5a,0x35,0xfc,0x1d,0x2a,0x3b,0xf8,0x1d,0x2a,0x3c,0xf8,0x1d,0x29,0x3e,0xed,0x38,0x3c,0x3e,0xf7,0x64,0x5b,0x3d,0xed,
    0x34,0x3b,0x39,0xe5,0x47,0x46,0x36,0xf4,0x48,0x48,0x39,0xec,0xa1,0x83,0x3f,0xf8,0xa5,0x62,0x3f,0xff,0x7d,0x52,0x3f,0xff,0x11,0x1d,0x28,0xff,0x8d,0x80,0x52,0xff,
    0xa4,0x81,0x4c,0xff,0x26,0x17,0x1e,0xff,0x6f,0x52,0x43,0xff,0x84,0x6b,0x51,0xff,0x91,0x79,0x3a,0xf3,0x46,0x45,0x36,0xeb,0x48,0x47,0x37,0xf4,0x34,0x3a,0x39,0xe6,
    0x63,0x5b,0x3d,0xec,0x3a,0x3e,0x3f,0xf8,0x1b,0x29,0x3e,0xed,0x1d,0x2a,0x3c,0xf8,0x1b,0x29,0x3b,0xf8,0x68,0x5a,0x35,0xfc,0x1f,0x28,0x34,0xf8,0x17,0x22,0x34,0xf8,
    0x17,0x23,0x34,0xf7,0x1d,0x27,0x34,0xf7,0x68,0x5a,0x34,0xfb,0x1d,0x2a,0x3a,0xf7,0x1d,0x2a,0x3b,0xf7,0x1c,0x2a,0x3e,0xeb,0x2a,0x33,0x40,0xf7,0x57,0x53,0x3e,0xec,
    0x09,0x1e,0x39,0xdf,0x0f,0x20,0x33,0xf1,0x02,0x19,0x37,0xe5,0x49,0x48,0x38,0xee,0x66,0x64,0x4e,0xff,0x09,0x2e,0x5e,0xff,0x28,0x41,0x60,0xff,0x15,0x2d,0x40,0xff,
    0x50,0x1f,0x21,0xff,0x9a,0x28,0x29,0xff,0x85,0x14,0x23,0xff,0xaf,0x5a,0x30,0xff,0x47,0x47,0x2f,0xe9,0x02,0x17,0x36,0xe5,0x0e,0x1f,0x32,0xf1,0x08,0x1d,0x39,0xdf,
    0x55,0x52,0x3e,0xeb,0x2c,0x34,0x40,0xf7,0x1c,0x29,0x3f,0xea,0x1d,0x2a,0x3b,0xf7,0x1b,0x29,0x3a,0xf7,0x68,0x5a,0x35,0xfb,0x20,0x28,0x34,0xf7,0x17,0x23,0x34,0xf7,
    0x18,0x23,0x34,0xff,0x1e,0x27,0x34,0xff,0x67,0x59,0x35,0xff,0x1e,0x2a,0x3b,0xff,0x1d,0x2a,0x3c,0xff,0x1f,0x2b,0x3d,0xf5,0x20,0x2c,0x40,0xff,0x5c,0x56,0x3f,0xf5,
    0x1a,0x2c,0x3d,0xd5,0x16,0x27,0x3a,0xe4,0x13,0x24,0x38,0xdd,0x02,0x18,0x35,0xdb,0x97,0x8a,0x5c,0xfb,0x42,0x52,0x5b,0xff,0x0d,0x2f,0x5e,0xfe,0x37,0x47,0x4c,0xff,
    0x7f,0x39,0x2a,0xff,0x86,0x14,0x23,0xfe,0xa5,0x3c,0x2c,0xff,0x8f,0x76,0x3e,0xf2,0x00,0x16,0x32,0xd9,0x13,0x26,0x39,0xdd,0x17,0x28,0x39,0xe5,0x17,0x2b,0x3d,0xd5,
    0x5d,0x57,0x40,0xf3,0x21,0x2e,0x40,0xff,0x1f,0x2b,0x3d,0xf4,0x1e,0x2a,0x3c,0xff,0x1c,0x28,0x3b,0xff,0x67,0x59,0x36,0xff,0x20,0x28,0x34,0xff,0x17,0x23,0x34,0xff,
    0x18,0x23,0x34,0xfe,0x1e,0x27,0x34,0xfe,0x67,0x59,0x35,0xff,0x1e,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xfe,0x20,0x2c,0x3d,0xf3,0x17,0x26,0x3f,0xfc,0x51,0x4d,0x3f,0xfd,
    0x3b,0x42,0x3f,0xdc,0x04,0x17,0x31,0xe2,0x20,0x2c,0x33,0xeb,0x6a,0x79,0x8b,0xf1,0x66,0x6b,0x6d,0xed,0x8b,0x79,0x42,0xfc,0x27,0x41,0x60,0xff,0x34,0x4b,0x5d,0xff,
    0x9e,0x39,0x2c,0xff,0x9b,0x29,0x2a,0xff,0xab,0x73,0x2e,0xfa,0x58,0x5e,0x53,0xee,0x73,0x80,0x91,0xf2,0x22,0x2d,0x34,0xeb,0x03,0x16,0x30,0xe3,0x37,0x40,0x40,0xdb,
    0x52,0x4f,0x3f,0xfc,0x17,0x27,0x3f,0xfd,0x20,0x2c,0x3e,0xf2,0x1e,0x2a,0x3b,0xfe,0x1c,0x28,0x3b,0xfe,0x67,0x59,0x35,0xff,0x20,0x28,0x34,0xfe,0x17,0x23,0x34,0xfe,
    0x18,0x23,0x34,0xf2,0x1e,0x26,0x33,0xf3,0x69,0x5a,0x35,0xf9,0x1d,0x29,0x3b,0xf2,0x1d,0x28,0x3b,0xf3,0x1e,0x2b,0x3d,0xe8,0x1c,0x2a,0x40,0xef,0x2f,0x37,0x42,0xf3,
    0x55,0x4e,0x36,0xea,0x25,0x38,0x54,0xe5,0x92,0x8f,0x7d,0xfd,0x75,0x6d,0x52,0xe7,0x04,0x13,0x2a,0xe6,0x37,0x3b,0x36,0xe7,0x96,0x81,0x46,0xf4,0x71,0x70,0x58,0xff,
    0xb9,0x64,0x38,0xff,0xae,0x7a,0x35,0xf4,0x2f,0x37,0x2c,0xe3,0x1b,0x24,0x2f,0xeb,0x7f,0x74,0x52,0xee,0x92,0x90,0x80,0xfd,0x29,0x3d,0x59,0xe5,0x52,0x4d,0x35,0xea,
    0x31,0x39,0x42,0xf3,0x1b,0x29,0x3f,0xf0,0x1e,0x2c,0x3d,0xe7,0x1d,0x28,0x3b,0xf3,0x1b,0x28,0x3b,0xf2,0x68,0x5a,0x35,0xf9,0x20,0x28,0x33,0xf3,0x17,0x22,0x34,0xf2,
    0x17,0x22,0x33,0xff,0x1d,0x26,0x33,0xff,0x67,0x59,0x35,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1e,0x29,0x3c,0xf4,0x20,0x2c,0x3e,0xfc,0x18,0x27,0x3e,0xff,
    0x7a,0x74,0x5b,0xfe,0x80,0x89,0x90,0xf1,0x2a,0x37,0x43,0xe2,0x0f,0x1f,0x2d,0xdc,0x0d,0x23,0x3c,0xdf,0x01,0x1b,0x39,0xde,0x09,0x1f,0x35,0xdb,0x84,0x72,0x3a,0xf6,
    0x84,0x71,0x33,0xf2,0x03,0x1a,0x2c,0xdc,0x03,0x1b,0x39,0xde,0x09,0x20,0x3b,0xde,0x0f,0x21,0x30,0xdd,0x28,0x37,0x46,0xe4,0x82,0x8c,0x92,0xf2,0x80,0x78,0x5e,0xfe,
    0x18,0x26,0x3d,0xfe,0x21,0x2d,0x3e,0xfd,0x1e,0x29,0x3c,0xf3,0x1d,0x29,0x3a,0xff,0x1b,0x27,0x3a,0xff,0x67,0x59,0x35,0xff,0x1f,0x27,0x33,0xff,0x17,0x22,0x33,0xff,
    0x17,0x22,0x33,0xff,0x1d,0x26,0x32,0xff,0x67,0x59,0x34,0xff,0x1d,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1e,0x29,0x3c,0xf6,0x1e,0x2a,0x3c,0xfe,0x20,0x2d,0x42,0xff,
    0x62,0x60,0x57,0xf4,0x5a,0x51,0x37,0xeb,0x57,0x4d,0x3a,0xe4,0x3e,0x3e,0x3d,0xee,0x44,0x42,0x3a,0xeb,0x43,0x3d,0x36,0xf2,0x39,0x35,0x39,0xeb,0x4a,0x3d,0x32,0xf4,
    0x4d,0x40,0x31,0xf3,0x3a,0x35,0x39,0xeb,0x42,0x39,0x35,0xf2,0x45,0x42,0x3a,0xeb,0x3e,0x3d,0x3c,0xee,0x56,0x4d,0x3a,0xe3,0x65,0x5a,0x3d,0xf1,0x60,0x5e,0x54,0xf1,
    0x1f,0x2b,0x3e,0xff,0x1f,0x2b,0x3d,0xff,0x1e,0x29,0x3b,0xf5,0x1d,0x28,0x3a,0xff,0x1b,0x27,0x39,0xff,0x67,0x59,0x35,0xff,0x1f,0x27,0x32,0xff,0x16,0x22,0x33,0xff,
    0x16,0x21,0x31,0xf6,0x1d,0x25,0x31,0xf6,0x68,0x59,0x33,0xfb,0x1b,0x27,0x37,0xf6,0x1b,0x27,0x39,0xf6,0x1d,0x29,0x3a,0xeb,0x1e,0x29,0x3b,0xf3,0x1c,0x2e,0x41,0xf5,
    0x3e,0x17,0x25,0xf8,0x8c,0x40,0x2c,0xff,0xa8,0x39,0x2c,0xff,0x9d,0x2c,0x27,0xff,0x9d,0x29,0x26,0xff,0xa9,0x47,0x34,0xfe,0xb0,0x56,0x3a,0xfe,0xb4,0x5d,0x3d,0xfe,
    0xae,0x51,0x38,0xff,0xae,0x54,0x38,0xfe,0xaf,0x55,0x3a,0xfe,0x9d,0x2a,0x26,0xff,0x9d,0x2c,0x27,0xff,0xa8,0x36,0x2b,0xff,0x8d,0x41,0x2c,0xff,0x40,0x17,0x23,0xf9,
    0x1c,0x2e,0x40,0xf5,0x1e,0x29,0x3c,0xf4,0x1d,0x29,0x3a,0xea,0x1b,0x27,0x39,0xf6,0x19,0x26,0x37,0xf6,0x67,0x59,0x33,0xfb,0x1e,0x27,0x31,0xf7,0x15,0x21,0x31,0xf6,
    0x16,0x20,0x31,0xf9,0x1c,0x24,0x31,0xf9,0x67,0x59,0x33,0xfc,0x1b,0x26,0x37,0xf9,0x1a,0x26,0x37,0xf9,0x1c,0x28,0x39,0xee,0x1b,0x29,0x3b,0xf6,0x24,0x2d,0x3c,0xf9,
    0x60,0x1b,0x21,0xfd,0x99,0x3d,0x26,0xff,0xa4,0x33,0x29,0xff,0x9d,0x2b,0x26,0xff,0x9b,0x23,0x23,0xff,0xb0,0x58,0x3b,0xfd,0xb5,0x6d,0x44,0xfa,0xb7,0x79,0x49,0xf9,
    0xb4,0x6b,0x43,0xfa,0xbd,0x7a,0x4b,0xfb,0xb8,0x79,0x49,0xf9,0x9b,0x26,0x24,0xff,0x9d,0x29,0x26,0xff,0xa4,0x32,0x29,0xff,0x9b,0x3e,0x27,0xff,0x62,0x1b,0x20,0xfe,
    0x25,0x2d,0x3b,0xf9,0x1b,0x29,0x3a,0xf7,0x1d,0x28,0x3a,0xed,0x1b,0x26,0x37,0xf9,0x19,0x25,0x37,0xf9,0x67,0x59,0x34,0xfc,0x1e,0x25,0x31,0xf9,0x15,0x20,0x31,0xf9,
    0x15,0x20,0x30,0xff,0x1c,0x24,0x30,0xff,0x66,0x58,0x33,0xff,0x1b,0x26,0x36,0xff,0x1a,0x26,0x37,0xff,0x1b,0x27,0x37,0xf6,0x1a,0x28,0x3a,0xfe,0x2b,0x2b,0x38,0xff,
    0x3b,0x26,0x31,0xfd,0x41,0x34,0x37,0xf9,0x50,0x48,0x41,0xff,0x4d,0x46,0x41,0xff,0x4f,0x47,0x41,0xf7,0x4d,0x49,0x43,0xfe,0x47,0x46,0x43,0xfe,0x4f,0x49,0x41,0xfe,
    0x53,0x4f,0x43,0xfe,0x49,0x47,0x43,0xfe,0x49,0x46,0x42,0xfe,0x4f,0x47,0x41,0xf6,0x4d,0x46,0x41,0xff,0x50,0x48,0x41,0xff,0x42,0x35,0x38,0xf9,0x3b,0x25,0x30,0xfc,
    0x2c,0x2b,0x38,0xff,0x1a,0x28,0x3a,0xff,0x1c,0x27,0x38,0xf5,0x1b,0x26,0x37,0xff,0x19,0x25,0x36,0xff,0x66,0x58,0x34,0xff,0x1e,0x25,0x30,0xff,0x15,0x20,0x30,0xff,
    0x15,0x1f,0x2e,0xfd,0x1a,0x22,0x2e,0xfd,0x67,0x58,0x33,0xff,0x1b,0x25,0x34,0xfd,0x1a,0x24,0x35,0xfd,0x1b,0x25,0x36,0xf2,0x1c,0x26,0x38,0xfa,0x1a,0x28,0x3a,0xfd,
    0x17,0x2a,0x3d,0xf8,0x17,0x28,0x3d,0xf3,0x15,0x26,0x3d,0xfd,0x16,0x27,0x3e,0xfd,0x16,0x28,0x3f,0xf1,0x17,0x27,0x3e,0xfc,0x17,0x27,0x40,0xfd,0x1d,0x2b,0x40,0xfb,
    0x1c,0x2a,0x3f,0xfa,0x17,0x27,0x40,0xfd,0x18,0x27,0x3f,0xfd,0x16,0x28,0x40,0xef,0x16,0x27,0x3e,0xfd,0x15,0x26,0x3d,0xfd,0x16,0x28,0x3d,0xf4,0x17,0x2a,0x3c,0xf7,
    0x1a,0x28,0x3a,0xfd,0x1c,0x26,0x37,0xfb,0x1a,0x26,0x37,0xf1,0x1a,0x25,0x35,0xfd,0x19,0x24,0x34,0xfd,0x67,0x58,0x33,0xff,0x1c,0x24,0x2e,0xfd,0x14,0x1f,0x2f,0xfd,
    0x17,0x20,0x2e,0xf3,0x0f,0x1b,0x2e,0xf1,0x6b,0x5a,0x31,0xf3,0x29,0x30,0x34,0xf4,0x12,0x1f,0x33,0xf3,0x1c,0x27,0x36,0xe9,0x1a,0x26,0x37,0xf0,0x1c,0x27,0x38,0xf3,
    0x1e,0x28,0x39,0xee,0x1e,0x29,0x3a,0xea,0x1f,0x2b,0x3b,0xf3,0x20,0x2b,0x3c,0xf3,0x20,0x2b,0x3d,0xe8,0x20,0x2c,0x3e,0xf2,0x21,0x2d,0x3e,0xf3,0x20,0x2c,0x3e,0xec,
    0x20,0x2c,0x3e,0xeb,0x21,0x2d,0x3e,0xf3,0x20,0x2c,0x3e,0xf2,0x21,0x2c,0x3d,0xe7,0x20,0x2b,0x3c,0xf3,0x1f,0x2b,0x3b,0xf3,0x1e,0x29,0x3a,0xeb,0x1e,0x27,0x39,0xed,
    0x1c,0x27,0x38,0xf3,0x1a,0x26,0x37,0xf1,0x1c,0x27,0x36,0xe8,0x13,0x20,0x33,0xf3,0x26,0x2c,0x34,0xf4,0x6d,0x5b,0x31,0xf3,0x11,0x1b,0x2e,0xf0,0x17,0x20,0x2e,0xf3,
    0x16,0x1f,0x2c,0xff,0x0e,0x1a,0x2e,0xfd,0x3c,0x38,0x2d,0xf2,0x6d,0x5d,0x35,0xff,0x10,0x1e,0x34,0xff,0x12,0x1f,0x33,0xf5,0x1a,0x25,0x35,0xfd,0x1b,0x26,0x37,0xff,
    0x1b,0x26,0x37,0xfb,0x1b,0x27,0x39,0xf6,0x1d,0x28,0x3a,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xf4,0x1e,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3c,0xf9,
    0x1d,0x2a,0x3b,0xf8,0x1e,0x2a,0x3c,0xff,0x1e,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xf3,0x1d,0x29,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1b,0x27,0x38,0xf7,0x1b,0x26,0x37,0xfa,
    0x1b,0x26,0x37,0xff,0x1a,0x25,0x35,0xfe,0x13,0x20,0x33,0xf4,0x0f,0x1d,0x33,0xff,0x6b,0x5c,0x36,0xff,0x40,0x3b,0x2d,0xf3,0x0d,0x1a,0x2e,0xfc,0x16,0x1f,0x2c,0xff,
    0x14,0x1d,0x2b,0xff,0x16,0x1f,0x2d,0xfd,0x0b,0x17,0x2d,0xf5,0x5d,0x51,0x32,0xff,0x6d,0x5d,0x35,0xff,0x27,0x2d,0x35,0xf5,0x19,0x24,0x34,0xfc,0x19,0x25,0x36,0xff,
    0x19,0x25,0x37,0xfa,0x1a,0x26,0x38,0xf4,0x1b,0x27,0x39,0xff,0x1b,0x27,0x3a,0xff,0x1b,0x28,0x3b,0xf2,0x1c,0x28,0x3a,0xfe,0x1c,0x29,0x3b,0xff,0x1b,0x29,0x3b,0xf8,
    0x1b,0x28,0x3b,0xf7,0x1c,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xfe,0x1b,0x28,0x3b,0xf1,0x1b,0x27,0x39,0xff,0x1b,0x27,0x39,0xff,0x1a,0x26,0x38,0xf5,0x19,0x25,0x37,0xf9,
    0x19,0x25,0x36,0xff,0x19,0x24,0x34,0xfd,0x26,0x2d,0x35,0xf5,0x6b,0x5c,0x35,0xff,0x61,0x54,0x32,0xff,0x0c,0x18,0x2d,0xf6,0x16,0x1f,0x2c,0xfc,0x14,0x1d,0x2b,0xff,
    0x13,0x1c,0x2a,0xf4,0x14,0x1d,0x2b,0xf1,0x16,0x20,0x2d,0xe9,0x0b,0x19,0x2d,0xf4,0x3d,0x39,0x2c,0xf4,0x6c,0x5b,0x31,0xf3,0x67,0x58,0x33,0xfe,0x66,0x57,0x33,0xff,
    0x66,0x58,0x33,0xfd,0x67,0x59,0x34,0xfb,0x67,0x59,0x35,0xff,0x67,0x59,0x35,0xff,0x68,0x59,0x35,0xfa,0x67,0x59,0x35,0xff,0x67,0x59,0x36,0xff,0x68,0x5a,0x35,0xfc,
    0x68,0x5a,0x35,0xfb,0x67,0x59,0x36,0xff,0x67,0x59,0x35,0xff,0x68,0x5a,0x35,0xf9,0x67,0x59,0x35,0xff,0x67,0x59,0x35,0xff,0x67,0x59,0x34,0xfb,0x67,0x59,0x33,0xfc,
    0x66,0x57,0x34,0xff,0x66,0x58,0x33,0xfe,0x6d,0x5b,0x31,0xf3,0x3f,0x3b,0x2c,0xf4,0x0c,0x19,0x2d,0xf4,0x16,0x20,0x2d,0xea,0x14,0x1d,0x2b,0xf0,0x13,0x1c,0x2a,0xf4,
    0x12,0x1b,0x28,0xfb,0x13,0x1c,0x2a,0xf8,0x14,0x1d,0x2b,0xef,0x16,0x1f,0x2c,0xfb,0x0e,0x1a,0x2e,0xfb,0x0f,0x1b,0x2e,0xf1,0x1c,0x23,0x2e,0xfc,0x1e,0x25,0x30,0xff,
    0x1e,0x25,0x30,0xfa,0x1f,0x26,0x31,0xf6,0x1f,0x27,0x32,0xff,0x1f,0x27,0x33,0xff,0x20,0x27,0x33,0xf4,0x20,0x28,0x33,0xfe,0x20,0x28,0x34,0xff,0x20,0x28,0x34,0xf9,
    0x20,0x28,0x34,0xf8,0x20,0x28,0x34,0xff,0x20,0x28,0x33,0xfe,0x20,0x27,0x33,0xf3,0x1f,0x27,0x33,0xff,0x1f,0x27,0x32,0xff,0x1e,0x27,0x31,0xf7,0x1e,0x25,0x31,0xf9,
    0x1e,0x25,0x30,0xff,0x1c,0x24,0x2e,0xfd,0x11,0x1b,0x2e,0xf0,0x0e,0x1a,0x2e,0xfb,0x16,0x1f,0x2c,0xfb,0x14,0x1d,0x2b,0xf0,0x13,0x1c,0x2a,0xf7,0x12,0x1b,0x28,0xfb,
    0x11,0x1a,0x27,0xff,0x12,0x1b,0x28,0xfd,0x13,0x1c,0x29,0xf4,0x14,0x1d,0x2b,0xff,0x16,0x1f,0x2c,0xff,0x16,0x20,0x2d,0xf5,0x14,0x1f,0x2e,0xfc,0x15,0x20,0x30,0xff,
    0x15,0x20,0x30,0xfa,0x15,0x21,0x31,0xf5,0x16,0x22,0x33,0xff,0x17,0x22,0x33,0xff,0x17,0x22,0x34,0xf3,0x17,0x23,0x34,0xfe,0x18,0x23,0x35,0xff,0x17,0x22,0x34,0xf8,
    0x17,0x23,0x34,0xf7,0x18,0x23,0x35,0xff,0x17,0x23,0x34,0xfe,0x17,0x22,0x34,0xf2,0x17,0x22,0x33,0xff,0x16,0x22,0x33,0xff,0x15,0x21,0x31,0xf6,0x15,0x20,0x31,0xf9,
    0x15,0x20,0x30,0xff,0x14,0x1f,0x2f,0xfd,0x16,0x20,0x2d,0xf4,0x16,0x1f,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1c,0x2a,0xf5,0x12,0x1b,0x28,0xfc,0x12,0x1a,0x27,0xff,
];

const ICON_BIG: [u8; 64 * 64 * 4] = [
    0x11,0x19,0x26,0xff,0x11,0x1a,0x27,0xff,0x12,0x1a,0x27,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x2a,0xe6,0x13,0x1c,0x29,0xfe,0x13,0x1d,0x2a,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xfe,0x16,0x20,0x2e,0xe6,0x16,0x1f,0x2e,0xff,0x16,0x20,0x2e,0xff,0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,
    0x17,0x21,0x30,0xff,0x17,0x21,0x2f,0xfa,0x18,0x22,0x31,0xe8,0x18,0x22,0x31,0xff,0x17,0x22,0x31,0xfe,0x18,0x22,0x32,0xff,0x18,0x22,0x32,0xff,0x18,0x23,0x32,0xff,
    0x18,0x23,0x32,0xf6,0x19,0x23,0x33,0xea,0x19,0x23,0x33,0xff,0x18,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xf2,
    0x18,0x24,0x34,0xee,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x18,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x18,0x23,0x33,0xee,0x18,0x22,0x32,0xf2,
    0x18,0x23,0x33,0xff,0x18,0x22,0x32,0xfe,0x18,0x22,0x32,0xff,0x18,0x22,0x31,0xfe,0x18,0x22,0x31,0xff,0x17,0x21,0x32,0xea,0x16,0x21,0x30,0xf6,0x17,0x21,0x30,0xff,
    0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,0x16,0x20,0x2e,0xfe,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2e,0xe8,0x15,0x1e,0x2c,0xfa,0x15,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1c,0x2a,0xe6,0x12,0x1b,0x28,0xfe,0x12,0x1b,0x28,0xff,0x11,0x1a,0x27,0xff,0x11,0x19,0x26,0xff,
    0x11,0x1a,0x27,0xff,0x12,0x1a,0x27,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x29,0xff,0x13,0x1c,0x2b,0xe6,0x13,0x1c,0x2a,0xfe,0x14,0x1d,0x2b,0xff,0x14,0x1d,0x2c,0xff,
    0x15,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x15,0x1f,0x2d,0xfe,0x16,0x20,0x2f,0xe6,0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,0x17,0x21,0x30,0xff,0x17,0x21,0x30,0xff,
    0x17,0x21,0x31,0xff,0x17,0x21,0x30,0xfa,0x18,0x23,0x32,0xe8,0x18,0x23,0x32,0xff,0x18,0x22,0x32,0xfe,0x18,0x23,0x32,0xff,0x18,0x23,0x33,0xff,0x19,0x23,0x33,0xff,
    0x18,0x23,0x33,0xf6,0x19,0x25,0x34,0xea,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x1a,0x24,0x35,0xff,0x19,0x24,0x34,0xf2,
    0x19,0x24,0x34,0xee,0x1a,0x25,0x35,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xee,0x19,0x23,0x33,0xf2,
    0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xfe,0x18,0x23,0x33,0xff,0x18,0x22,0x32,0xfe,0x18,0x23,0x32,0xff,0x17,0x22,0x32,0xea,0x17,0x22,0x31,0xf6,0x17,0x22,0x31,0xff,
    0x17,0x21,0x30,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xfe,0x16,0x20,0x2f,0xff,0x15,0x1f,0x2f,0xe8,0x15,0x1f,0x2d,0xfa,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,
    0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1d,0x2a,0xff,0x13,0x1c,0x2b,0xe6,0x13,0x1b,0x29,0xfe,0x12,0x1b,0x28,0xff,0x12,0x1a,0x27,0xff,0x11,0x1a,0x27,0xff,
    0x12,0x1a,0x27,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x29,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1d,0x2b,0xe6,0x14,0x1d,0x2b,0xfe,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xff,
    0x15,0x1f,0x2d,0xff,0x15,0x1f,0x2e,0xff,0x17,0x20,0x2e,0xfe,0x18,0x22,0x2f,0xe6,0x18,0x22,0x2f,0xff,0x18,0x22,0x30,0xff,0x18,0x22,0x31,0xff,0x19,0x23,0x31,0xff,
    0x19,0x23,0x32,0xff,0x19,0x23,0x31,0xfa,0x1a,0x24,0x33,0xe8,0x1a,0x24,0x33,0xff,0x1a,0x24,0x33,0xfe,0x1a,0x24,0x34,0xff,0x1a,0x25,0x34,0xff,0x1b,0x25,0x35,0xff,
    0x1a,0x25,0x34,0xf6,0x1b,0x26,0x35,0xea,0x1b,0x26,0x35,0xff,0x1b,0x25,0x35,0xfe,0x1b,0x26,0x35,0xff,0x1b,0x26,0x35,0xfe,0x1b,0x26,0x36,0xff,0x1b,0x25,0x35,0xf2,
    0x1b,0x26,0x36,0xee,0x1b,0x26,0x36,0xff,0x1b,0x26,0x35,0xfe,0x1b,0x26,0x35,0xff,0x1b,0x25,0x35,0xfe,0x1b,0x26,0x35,0xff,0x1a,0x26,0x35,0xee,0x1b,0x25,0x34,0xf2,
    0x1b,0x25,0x35,0xff,0x1a,0x25,0x34,0xfe,0x1a,0x24,0x34,0xff,0x1a,0x24,0x33,0xfe,0x1a,0x24,0x33,0xff,0x1a,0x25,0x33,0xea,0x19,0x23,0x32,0xf6,0x19,0x23,0x32,0xff,
    0x19,0x23,0x31,0xff,0x18,0x22,0x31,0xff,0x18,0x22,0x30,0xfe,0x18,0x22,0x30,0xff,0x19,0x22,0x30,0xe8,0x17,0x20,0x2d,0xfa,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2d,0xff,
    0x15,0x1e,0x2c,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1d,0x2c,0xe6,0x13,0x1c,0x29,0xfe,0x13,0x1c,0x29,0xff,0x12,0x1b,0x28,0xff,0x12,0x1a,0x28,0xff,
    0x12,0x1b,0x28,0xff,0x13,0x1c,0x29,0xff,0x13,0x1c,0x2a,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1d,0x2c,0xe7,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x15,0x1f,0x2d,0xff,
    0x17,0x20,0x2e,0xff,0x17,0x21,0x2f,0xff,0x13,0x1e,0x30,0xff,0x0e,0x1b,0x32,0xe4,0x0d,0x1b,0x30,0xff,0x0e,0x1b,0x30,0xff,0x0e,0x1b,0x31,0xff,0x0f,0x1c,0x31,0xff,
    0x0f,0x1c,0x32,0xff,0x0f,0x1c,0x33,0xfa,0x0f,0x1c,0x33,0xe7,0x10,0x1e,0x34,0xff,0x10,0x1e,0x34,0xfe,0x10,0x1e,0x34,0xff,0x10,0x1e,0x34,0xff,0x11,0x1f,0x35,0xff,
    0x10,0x1f,0x36,0xf5,0x10,0x1e,0x36,0xe9,0x11,0x1f,0x36,0xff,0x11,0x1f,0x36,0xfe,0x11,0x1f,0x36,0xff,0x11,0x1f,0x36,0xfe,0x12,0x20,0x37,0xff,0x10,0x1f,0x37,0xf1,
    0x11,0x1f,0x36,0xed,0x12,0x20,0x37,0xff,0x11,0x1f,0x36,0xfe,0x11,0x1f,0x36,0xff,0x11,0x1f,0x36,0xfe,0x11,0x1f,0x36,0xff,0x11,0x1f,0x35,0xed,0x10,0x1e,0x35,0xf1,
    0x11,0x1f,0x35,0xff,0x10,0x1e,0x34,0xfe,0x10,0x1e,0x34,0xff,0x10,0x1e,0x34,0xfe,0x10,0x1e,0x34,0xff,0x0f,0x1d,0x34,0xe9,0x0f,0x1d,0x33,0xf5,0x0f,0x1c,0x32,0xff,
    0x0f,0x1c,0x31,0xff,0x0e,0x1b,0x31,0xff,0x0e,0x1b,0x30,0xfe,0x0d,0x1b,0x31,0xff,0x0d,0x1b,0x31,0xe6,0x12,0x1e,0x30,0xfb,0x17,0x21,0x2f,0xff,0x17,0x20,0x2e,0xff,
    0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2d,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2c,0xe7,0x13,0x1d,0x2a,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1c,0x29,0xff,0x12,0x1b,0x28,0xff,
    0x13,0x1c,0x2a,0xe6,0x13,0x1c,0x2b,0xe6,0x13,0x1d,0x2c,0xe6,0x15,0x1d,0x2c,0xe6,0x16,0x1f,0x2e,0xd0,0x15,0x1f,0x2d,0xe5,0x16,0x20,0x2e,0xe6,0x18,0x21,0x2e,0xe6,
    0x12,0x1f,0x30,0xe6,0x0f,0x1c,0x30,0xe6,0x26,0x29,0x2b,0xe5,0x50,0x44,0x29,0xed,0x6a,0x56,0x2b,0xff,0x76,0x5f,0x2c,0xff,0x76,0x5e,0x2c,0xff,0x76,0x5f,0x2c,0xff,
    0x76,0x5f,0x2c,0xff,0x76,0x5f,0x2c,0xfe,0x76,0x5f,0x2c,0xfb,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,
    0x76,0x5f,0x2d,0xfd,0x77,0x60,0x2c,0xfb,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xfd,
    0x77,0x60,0x2d,0xfc,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x77,0x60,0x2c,0xfc,0x76,0x5f,0x2c,0xfd,
    0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x76,0x5f,0x2d,0xff,0x77,0x5f,0x2c,0xfb,0x76,0x5f,0x2c,0xfd,0x76,0x5f,0x2c,0xff,
    0x76,0x5f,0x2c,0xff,0x76,0x5e,0x2c,0xff,0x76,0x5f,0x2c,0xfe,0x6b,0x57,0x2b,0xff,0x53,0x46,0x29,0xef,0x29,0x2b,0x2b,0xe4,0x0f,0x1c,0x30,0xe6,0x12,0x1f,0x30,0xe6,
    0x17,0x21,0x2e,0xe6,0x16,0x20,0x2e,0xe6,0x16,0x1f,0x2e,0xe6,0x16,0x1f,0x2e,0xd0,0x15,0x1e,0x2c,0xe5,0x13,0x1d,0x2c,0xe6,0x13,0x1c,0x2b,0xe6,0x13,0x1c,0x2a,0xe6,
    0x13,0x1c,0x29,0xfe,0x13,0x1d,0x2a,0xfe,0x14,0x1d,0x2b,0xfe,0x14,0x1e,0x2c,0xfe,0x15,0x1f,0x2d,0xe5,0x15,0x1f,0x2d,0xfd,0x17,0x20,0x2e,0xfe,0x11,0x1d,0x30,0xfe,
    0x26,0x28,0x2b,0xfe,0x6f,0x58,0x28,0xfe,0xa3,0x80,0x32,0xfd,0x9a,0x7d,0x38,0xfb,0x7f,0x6c,0x3a,0xff,0x71,0x62,0x3a,0xff,0x71,0x63,0x3a,0xff,0x71,0x63,0x3b,0xff,
    0x71,0x63,0x3b,0xff,0x72,0x64,0x3b,0xfc,0x76,0x66,0x3c,0xf3,0x72,0x64,0x3c,0xff,0x72,0x64,0x3c,0xfe,0x72,0x64,0x3c,0xff,0x72,0x64,0x3c,0xff,0x72,0x64,0x3d,0xff,
    0x74,0x66,0x3d,0xfa,0x76,0x67,0x3d,0xf4,0x73,0x65,0x3d,0xff,0x72,0x64,0x3d,0xfe,0x73,0x65,0x3d,0xff,0x73,0x65,0x3d,0xfe,0x72,0x65,0x3e,0xff,0x75,0x66,0x3d,0xf8,
    0x76,0x67,0x3e,0xf6,0x73,0x65,0x3e,0xff,0x73,0x65,0x3d,0xfe,0x73,0x65,0x3d,0xff,0x72,0x64,0x3d,0xfe,0x73,0x65,0x3d,0xff,0x76,0x66,0x3d,0xf6,0x74,0x65,0x3d,0xf8,
    0x72,0x65,0x3d,0xff,0x72,0x64,0x3c,0xfe,0x72,0x64,0x3c,0xff,0x72,0x64,0x3c,0xfe,0x72,0x64,0x3c,0xff,0x76,0x66,0x3c,0xf4,0x73,0x64,0x3c,0xfa,0x71,0x63,0x3b,0xff,
    0x71,0x63,0x3b,0xff,0x71,0x63,0x3b,0xff,0x71,0x62,0x3a,0xff,0x7e,0x6b,0x3a,0xff,0x98,0x7c,0x38,0xfc,0xa4,0x81,0x32,0xfd,0x74,0x5c,0x29,0xfe,0x29,0x2a,0x2a,0xfe,
    0x10,0x1d,0x30,0xfe,0x16,0x20,0x2e,0xfe,0x15,0x1f,0x2d,0xfe,0x15,0x1f,0x2d,0xe5,0x14,0x1e,0x2b,0xfd,0x14,0x1d,0x2b,0xfe,0x13,0x1d,0x2a,0xfe,0x13,0x1c,0x29,0xfe,
    0x13,0x1c,0x2a,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x16,0x20,0x2e,0xe6,0x17,0x20,0x2e,0xfe,0x11,0x1d,0x30,0xff,0x38,0x33,0x28,0xff,
    0x97,0x76,0x2d,0xff,0x8f,0x78,0x3b,0xff,0x3b,0x3d,0x38,0xfe,0x14,0x21,0x35,0xe5,0x0c,0x1a,0x32,0xff,0x0b,0x19,0x32,0xff,0x0b,0x1a,0x33,0xff,0x0b,0x1a,0x34,0xff,
    0x0c,0x1b,0x34,0xff,0x0c,0x1b,0x35,0xfa,0x0b,0x1b,0x36,0xe6,0x0d,0x1c,0x36,0xff,0x0d,0x1c,0x36,0xfe,0x0d,0x1d,0x37,0xff,0x0d,0x1d,0x37,0xff,0x0e,0x1d,0x38,0xff,
    0x0d,0x1d,0x38,0xf5,0x0d,0x1d,0x39,0xe8,0x0e,0x1e,0x39,0xff,0x0e,0x1e,0x38,0xfe,0x0e,0x1e,0x39,0xff,0x0e,0x1e,0x39,0xfe,0x0f,0x1f,0x3a,0xff,0x0d,0x1e,0x39,0xf1,
    0x0d,0x1e,0x39,0xed,0x0f,0x1f,0x3a,0xff,0x0e,0x1e,0x39,0xfe,0x0e,0x1e,0x39,0xff,0x0e,0x1e,0x38,0xfe,0x0e,0x1e,0x39,0xff,0x0c,0x1d,0x39,0xed,0x0d,0x1d,0x38,0xf1,
    0x0e,0x1e,0x38,0xff,0x0d,0x1d,0x37,0xfe,0x0d,0x1d,0x37,0xff,0x0d,0x1c,0x36,0xfe,0x0d,0x1c,0x36,0xff,0x0c,0x1b,0x35,0xe8,0x0b,0x1b,0x35,0xf5,0x0c,0x1b,0x35,0xff,
    0x0b,0x1a,0x34,0xff,0x0b,0x1a,0x33,0xff,0x0b,0x19,0x32,0xfe,0x0c,0x1a,0x33,0xff,0x12,0x20,0x34,0xe7,0x38,0x3b,0x38,0xfa,0x8a,0x74,0x3c,0xff,0x9c,0x79,0x2e,0xff,
    0x3d,0x36,0x27,0xff,0x11,0x1d,0x30,0xff,0x17,0x20,0x2e,0xff,0x16,0x20,0x2e,0xe6,0x15,0x1e,0x2c,0xfe,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1d,0x2a,0xff,
    0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xff,0x15,0x1f,0x2d,0xff,0x18,0x21,0x2e,0xe6,0x11,0x1d,0x30,0xfe,0x38,0x33,0x27,0xff,0xd6,0xae,0x4e,0xff,
    0x73,0x63,0x39,0xff,0x07,0x17,0x31,0xff,0x10,0x1c,0x30,0xfe,0x19,0x24,0x34,0xe6,0x1c,0x26,0x34,0xff,0x1c,0x26,0x34,0xff,0x1c,0x27,0x35,0xff,0x1d,0x27,0x36,0xff,
    0x1d,0x28,0x36,0xff,0x1d,0x27,0x37,0xfa,0x1e,0x28,0x38,0xe8,0x1e,0x29,0x38,0xff,0x1e,0x29,0x38,0xfe,0x1f,0x29,0x38,0xff,0x1f,0x29,0x39,0xff,0x1f,0x2a,0x3a,0xff,
    0x1f,0x2a,0x3a,0xf6,0x1f,0x2a,0x3a,0xea,0x20,0x2b,0x3b,0xff,0x1f,0x2a,0x3a,0xfe,0x20,0x2b,0x3a,0xff,0x20,0x2b,0x3a,0xfe,0x20,0x2b,0x3b,0xff,0x20,0x2b,0x3b,0xf2,
    0x20,0x2b,0x3a,0xee,0x20,0x2b,0x3b,0xff,0x20,0x2b,0x3a,0xfe,0x20,0x2b,0x3a,0xff,0x1f,0x2a,0x3a,0xfe,0x20,0x2b,0x3b,0xff,0x20,0x2a,0x3a,0xee,0x1f,0x2a,0x39,0xf2,
    0x1f,0x2a,0x3a,0xff,0x1f,0x29,0x39,0xfe,0x1e,0x29,0x38,0xff,0x1e,0x29,0x38,0xfe,0x1e,0x29,0x38,0xff,0x1e,0x29,0x38,0xea,0x1e,0x28,0x36,0xf6,0x1d,0x28,0x36,0xff,
    0x1d,0x27,0x35,0xff,0x1c,0x26,0x35,0xff,0x1c,0x26,0x34,0xfe,0x1c,0x26,0x34,0xff,0x1a,0x24,0x33,0xe8,0x10,0x1c,0x30,0xfa,0x06,0x16,0x31,0xff,0x67,0x5b,0x38,0xff,
    0xda,0xb1,0x4e,0xff,0x40,0x38,0x27,0xff,0x10,0x1d,0x30,0xff,0x18,0x21,0x2e,0xe6,0x15,0x1f,0x2d,0xfe,0x15,0x1e,0x2c,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x15,0x1e,0x2c,0xff,0x15,0x1f,0x2d,0xff,0x17,0x20,0x2e,0xff,0x12,0x1f,0x30,0xe6,0x26,0x28,0x2b,0xfe,0x97,0x76,0x2d,0xff,0x73,0x62,0x38,0xff,
    0x1a,0x23,0x2f,0xff,0x17,0x22,0x32,0xff,0x1b,0x25,0x33,0xfe,0x19,0x24,0x35,0xe6,0x19,0x24,0x34,0xff,0x1a,0x25,0x35,0xff,0x1a,0x25,0x36,0xff,0x1a,0x26,0x36,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x26,0x37,0xfa,0x1b,0x27,0x39,0xe8,0x1c,0x27,0x39,0xff,0x1c,0x27,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x28,0x39,0xff,0x1d,0x29,0x3a,0xff,
    0x1d,0x28,0x3b,0xf6,0x1d,0x29,0x3b,0xea,0x1d,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xff,0x1d,0x2a,0x3c,0xf2,
    0x1e,0x29,0x3c,0xee,0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3c,0xff,0x1c,0x29,0x3a,0xee,0x1d,0x29,0x3b,0xf2,
    0x1d,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x27,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x27,0x38,0xea,0x1a,0x26,0x37,0xf6,0x1b,0x26,0x37,0xff,
    0x1a,0x26,0x36,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x35,0xfe,0x1a,0x24,0x35,0xff,0x19,0x24,0x34,0xe8,0x1a,0x25,0x34,0xfa,0x18,0x22,0x33,0xff,0x18,0x21,0x2f,0xff,
    0x6c,0x5d,0x37,0xff,0x9b,0x79,0x2e,0xff,0x2c,0x2c,0x2a,0xff,0x11,0x1f,0x30,0xe6,0x17,0x20,0x2d,0xfe,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x15,0x1f,0x2e,0xff,0x17,0x20,0x2f,0xff,0x0f,0x1c,0x30,0xe6,0x6f,0x58,0x28,0xfe,0x8f,0x78,0x3b,0xff,0x07,0x17,0x31,0xff,
    0x17,0x22,0x32,0xff,0x1a,0x24,0x33,0xff,0x19,0x23,0x34,0xfe,0x19,0x25,0x35,0xe6,0x1a,0x25,0x35,0xff,0x1a,0x25,0x36,0xff,0x1b,0x26,0x36,0xff,0x1b,0x26,0x37,0xff,
    0x1b,0x27,0x38,0xff,0x1b,0x26,0x38,0xfa,0x1c,0x28,0x39,0xe8,0x1c,0x28,0x3a,0xff,0x1c,0x28,0x3a,0xfe,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xff,
    0x1d,0x29,0x3c,0xf6,0x1e,0x2a,0x3d,0xea,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3c,0xfe,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3c,0xfe,0x1e,0x2b,0x3d,0xff,0x1e,0x2b,0x3d,0xf2,
    0x1f,0x2a,0x3d,0xee,0x1e,0x2b,0x3d,0xff,0x1e,0x2a,0x3c,0xfe,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3c,0xfe,0x1e,0x2a,0x3d,0xff,0x1e,0x29,0x3c,0xee,0x1d,0x2a,0x3c,0xf2,
    0x1d,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x3a,0xfe,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x39,0xea,0x1b,0x27,0x39,0xf6,0x1b,0x27,0x38,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x26,0x36,0xff,0x1a,0x25,0x36,0xfe,0x1a,0x25,0x36,0xff,0x1a,0x25,0x35,0xe8,0x19,0x23,0x34,0xfa,0x1a,0x24,0x33,0xff,0x18,0x23,0x33,0xff,
    0x05,0x15,0x31,0xff,0x87,0x72,0x3c,0xff,0x79,0x5f,0x2a,0xff,0x10,0x1c,0x2f,0xe6,0x16,0x20,0x2f,0xfe,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,
    0x15,0x1e,0x2c,0xfe,0x15,0x1f,0x2d,0xfe,0x17,0x20,0x2e,0xfe,0x13,0x1e,0x30,0xfd,0x26,0x29,0x2b,0xe5,0xa2,0x7f,0x32,0xfe,0x3b,0x3d,0x38,0xfe,0x10,0x1c,0x30,0xfe,
    0x1b,0x25,0x33,0xfe,0x19,0x23,0x34,0xfe,0x19,0x24,0x34,0xfd,0x1a,0x25,0x36,0xe5,0x1a,0x25,0x36,0xfe,0x1b,0x26,0x36,0xfe,0x1b,0x26,0x37,0xfe,0x1b,0x27,0x38,0xfe,
    0x1c,0x27,0x38,0xfe,0x1c,0x27,0x39,0xf9,0x1c,0x28,0x3a,0xe7,0x1d,0x29,0x3a,0xfe,0x1d,0x29,0x3a,0xfd,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xfe,
    0x1e,0x2a,0x3c,0xf5,0x1e,0x2a,0x3d,0xe9,0x1f,0x2b,0x3d,0xfe,0x1e,0x2a,0x3d,0xfd,0x1f,0x2b,0x3d,0xfe,0x20,0x2c,0x3d,0xfd,0x1e,0x2b,0x3e,0xfe,0x2b,0x34,0x3c,0xf4,
    0x2a,0x32,0x3d,0xf1,0x1e,0x2b,0x3e,0xfe,0x20,0x2c,0x3d,0xfd,0x1f,0x2b,0x3d,0xfe,0x1e,0x2a,0x3d,0xfd,0x1f,0x2b,0x3d,0xfe,0x1e,0x2b,0x3d,0xed,0x1e,0x2a,0x3c,0xf1,
    0x1e,0x2a,0x3c,0xfe,0x1d,0x29,0x3b,0xfd,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3a,0xfd,0x1d,0x29,0x3b,0xfe,0x1c,0x28,0x3a,0xe9,0x1c,0x27,0x39,0xf5,0x1c,0x27,0x39,0xfe,
    0x1b,0x27,0x37,0xfe,0x1b,0x26,0x37,0xfe,0x1b,0x26,0x36,0xfd,0x1a,0x25,0x36,0xfe,0x1a,0x25,0x36,0xe7,0x19,0x24,0x34,0xf9,0x19,0x24,0x34,0xfe,0x1b,0x25,0x33,0xfe,
    0x12,0x1e,0x31,0xfe,0x32,0x36,0x37,0xfd,0xa4,0x82,0x34,0xff,0x2d,0x2d,0x2a,0xe4,0x12,0x1e,0x30,0xfc,0x17,0x20,0x2e,0xfe,0x15,0x1f,0x2d,0xfe,0x15,0x1e,0x2c,0xfe,
    0x16,0x20,0x2e,0xe6,0x16,0x20,0x2f,0xe6,0x18,0x22,0x2f,0xe7,0x0e,0x1b,0x32,0xe4,0x50,0x44,0x29,0xed,0x9a,0x7d,0x38,0xfb,0x14,0x21,0x35,0xe5,0x19,0x24,0x34,0xe6,
    0x19,0x24,0x35,0xe6,0x19,0x25,0x35,0xe6,0x1a,0x25,0x36,0xe5,0x1a,0x27,0x38,0xd0,0x1b,0x26,0x37,0xe6,0x1b,0x26,0x38,0xe6,0x1b,0x27,0x39,0xe6,0x1c,0x27,0x39,0xe6,
    0x1c,0x29,0x3a,0xe6,0x1d,0x29,0x3a,0xe2,0x1e,0x2a,0x3c,0xd2,0x1d,0x2a,0x3c,0xe6,0x1e,0x2a,0x3c,0xe5,0x1d,0x2a,0x3c,0xe6,0x1f,0x2b,0x3c,0xe6,0x1f,0x2b,0x3e,0xe6,
    0x1f,0x2b,0x3f,0xde,0x20,0x2c,0x3f,0xd4,0x22,0x2e,0x3f,0xe6,0x22,0x2d,0x3f,0xe5,0x1d,0x2b,0x3f,0xe6,0x1a,0x29,0x3f,0xe6,0x10,0x23,0x40,0xe5,0x2b,0x34,0x3e,0xe4,
    0x28,0x31,0x3e,0xe1,0x11,0x23,0x40,0xe4,0x1a,0x29,0x3f,0xe6,0x1d,0x2b,0x3f,0xe6,0x21,0x2d,0x3f,0xe5,0x22,0x2e,0x3f,0xe6,0x20,0x2d,0x3e,0xd7,0x1f,0x2c,0x3e,0xdb,
    0x1f,0x2b,0x3e,0xe6,0x1f,0x2b,0x3d,0xe5,0x1d,0x2b,0x3c,0xe6,0x1e,0x2a,0x3c,0xe5,0x1d,0x2a,0x3c,0xe6,0x1e,0x2a,0x3c,0xd4,0x1d,0x29,0x3b,0xde,0x1c,0x29,0x3a,0xe6,
    0x1c,0x27,0x39,0xe6,0x1b,0x27,0x39,0xe6,0x1b,0x26,0x38,0xe5,0x1b,0x26,0x38,0xe6,0x1a,0x26,0x37,0xd2,0x19,0x25,0x36,0xe2,0x1a,0x25,0x36,0xe6,0x19,0x24,0x35,0xe6,
    0x1a,0x25,0x34,0xe6,0x0f,0x1e,0x34,0xe5,0x94,0x7a,0x39,0xfa,0x5c,0x4b,0x2a,0xeb,0x0d,0x1b,0x31,0xe4,0x19,0x22,0x2f,0xe7,0x16,0x20,0x2f,0xe6,0x16,0x20,0x2e,0xe6,
    0x15,0x1f,0x2e,0xff,0x16,0x20,0x2f,0xff,0x18,0x21,0x2f,0xff,0x0e,0x1b,0x30,0xff,0x6a,0x56,0x2b,0xff,0x7f,0x6c,0x3a,0xff,0x0c,0x1a,0x32,0xff,0x1c,0x26,0x34,0xff,
    0x19,0x24,0x35,0xff,0x1a,0x25,0x35,0xff,0x1a,0x25,0x36,0xff,0x1b,0x26,0x37,0xe7,0x1b,0x27,0x38,0xff,0x1c,0x27,0x38,0xff,0x1c,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,
    0x1d,0x29,0x3b,0xff,0x1d,0x28,0x3a,0xfb,0x1d,0x29,0x3c,0xe9,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2b,0x3d,0xff,0x1f,0x2b,0x3e,0xff,0x20,0x2c,0x3e,0xff,
    0x22,0x2d,0x3d,0xf7,0x1b,0x29,0x3e,0xeb,0x13,0x24,0x40,0xff,0x15,0x25,0x40,0xff,0x24,0x2f,0x40,0xff,0x38,0x3c,0x40,0xff,0x43,0x44,0x40,0xff,0x61,0x58,0x3e,0xff,
    0x5d,0x55,0x3d,0xff,0x44,0x45,0x40,0xff,0x39,0x3d,0x3f,0xff,0x25,0x30,0x40,0xff,0x15,0x25,0x40,0xff,0x13,0x24,0x40,0xff,0x1a,0x28,0x3e,0xef,0x21,0x2e,0x3e,0xf3,
    0x20,0x2d,0x3f,0xff,0x1f,0x2b,0x3e,0xff,0x1e,0x2b,0x3d,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3d,0xff,0x1d,0x2a,0x3b,0xeb,0x1c,0x29,0x3a,0xf7,0x1d,0x29,0x3b,0xff,
    0x1c,0x28,0x3a,0xff,0x1c,0x28,0x39,0xff,0x1b,0x27,0x38,0xff,0x1b,0x27,0x38,0xff,0x1b,0x26,0x37,0xe9,0x1a,0x25,0x35,0xfb,0x1a,0x25,0x36,0xff,0x19,0x24,0x34,0xff,
    0x1c,0x26,0x34,0xff,0x0b,0x19,0x32,0xff,0x76,0x66,0x3a,0xff,0x74,0x5d,0x2c,0xff,0x0e,0x1b,0x30,0xff,0x18,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,0x16,0x1f,0x2e,0xff,
    0x16,0x20,0x2e,0xff,0x16,0x20,0x2f,0xff,0x18,0x22,0x30,0xff,0x0e,0x1b,0x30,0xff,0x76,0x5e,0x2c,0xff,0x71,0x62,0x3a,0xff,0x0b,0x19,0x32,0xff,0x1c,0x26,0x34,0xff,
    0x1a,0x25,0x35,0xff,0x1a,0x25,0x36,0xff,0x1a,0x26,0x36,0xfe,0x1b,0x26,0x38,0xe6,0x1c,0x27,0x38,0xff,0x1c,0x27,0x39,0xff,0x1c,0x28,0x39,0xff,0x1d,0x28,0x3a,0xff,
    0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfa,0x1e,0x2a,0x3c,0xe8,0x1e,0x2b,0x3d,0xff,0x1e,0x2b,0x3d,0xfe,0x1f,0x2b,0x3e,0xff,0x22,0x2d,0x3e,0xff,0x1a,0x28,0x3f,0xfe,
    0x11,0x23,0x3f,0xf5,0x2f,0x37,0x40,0xeb,0x61,0x58,0x3f,0xff,0x84,0x6f,0x3d,0xff,0x8f,0x76,0x3c,0xfb,0x90,0x79,0x3e,0xf0,0x87,0x75,0x41,0xe4,0x95,0x7e,0x41,0xe6,
    0x91,0x7b,0x40,0xe6,0x87,0x75,0x41,0xe4,0x8f,0x78,0x3e,0xf0,0x8f,0x76,0x3c,0xfb,0x85,0x70,0x3d,0xff,0x64,0x5a,0x3f,0xff,0x33,0x39,0x40,0xef,0x11,0x22,0x3f,0xf1,
    0x19,0x28,0x3f,0xfe,0x22,0x2d,0x3e,0xfe,0x1f,0x2b,0x3e,0xff,0x1e,0x2b,0x3d,0xfe,0x1f,0x2b,0x3d,0xff,0x1e,0x2a,0x3d,0xea,0x1e,0x29,0x3c,0xf6,0x1d,0x29,0x3b,0xff,
    0x1d,0x29,0x3a,0xff,0x1c,0x28,0x39,0xff,0x1c,0x27,0x39,0xfe,0x1c,0x27,0x39,0xff,0x1b,0x27,0x38,0xe8,0x1a,0x25,0x37,0xfa,0x1a,0x25,0x36,0xff,0x1a,0x25,0x35,0xff,
    0x1c,0x26,0x34,0xff,0x0b,0x19,0x32,0xff,0x67,0x5c,0x3a,0xff,0x7e,0x65,0x2d,0xff,0x0f,0x1c,0x30,0xff,0x18,0x22,0x30,0xff,0x16,0x20,0x2f,0xff,0x16,0x20,0x2e,0xff,
    0x16,0x20,0x2f,0xff,0x17,0x21,0x30,0xff,0x18,0x22,0x31,0xff,0x0e,0x1b,0x31,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0b,0x1a,0x33,0xff,0x1c,0x26,0x35,0xff,
    0x1a,0x25,0x36,0xff,0x1b,0x26,0x36,0xff,0x1b,0x26,0x37,0xfe,0x1b,0x27,0x39,0xe6,0x1c,0x28,0x39,0xff,0x1c,0x28,0x39,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xff,
    0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3c,0xfa,0x1e,0x2a,0x3d,0xe8,0x1f,0x2b,0x3e,0xff,0x21,0x2c,0x3e,0xfe,0x1f,0x2c,0x3f,0xff,0x11,0x23,0x3f,0xfe,0x36,0x3b,0x40,0xff,
    0x7f,0x6c,0x3d,0xff,0x97,0x7c,0x3c,0xf3,0x7a,0x6c,0x42,0xdf,0x4b,0x4f,0x46,0xce,0x2a,0x3d,0x4e,0xba,0x1b,0x35,0x51,0xb2,0x01,0x24,0x52,0xad,0x47,0x4d,0x46,0xcf,
    0x3a,0x43,0x42,0xd0,0x02,0x26,0x52,0xad,0x19,0x33,0x51,0xb2,0x29,0x3c,0x4e,0xb8,0x49,0x4e,0x46,0xcd,0x77,0x6a,0x42,0xde,0x96,0x7c,0x3d,0xf2,0x82,0x6e,0x3d,0xff,
    0x3b,0x3e,0x40,0xff,0x11,0x23,0x3f,0xfe,0x1f,0x2c,0x3f,0xff,0x21,0x2d,0x3e,0xfe,0x1f,0x2b,0x3e,0xff,0x1e,0x2b,0x3e,0xea,0x1e,0x2a,0x3d,0xf6,0x1e,0x2a,0x3c,0xff,
    0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1b,0x27,0x39,0xe8,0x1b,0x26,0x37,0xfa,0x1b,0x26,0x37,0xff,0x1a,0x25,0x36,0xff,
    0x1c,0x26,0x35,0xff,0x0b,0x1a,0x33,0xff,0x67,0x5c,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x0f,0x1c,0x30,0xff,0x18,0x22,0x31,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,
    0x16,0x20,0x2f,0xff,0x17,0x21,0x30,0xff,0x19,0x23,0x31,0xff,0x0f,0x1c,0x31,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0b,0x1a,0x34,0xff,0x1d,0x27,0x36,0xff,
    0x1a,0x25,0x36,0xff,0x1b,0x26,0x37,0xff,0x1b,0x27,0x38,0xfe,0x1c,0x27,0x39,0xe6,0x1c,0x28,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,
    0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3d,0xfa,0x1e,0x2b,0x3e,0xe8,0x22,0x2e,0x3f,0xff,0x1a,0x28,0x3f,0xfe,0x1b,0x29,0x40,0xff,0x73,0x64,0x3e,0xff,0x9b,0x80,0x3d,0xf5,
    0x60,0x5c,0x44,0xd9,0x1a,0x30,0x47,0xc7,0x07,0x20,0x41,0xce,0x0f,0x25,0x41,0xcb,0x13,0x26,0x3b,0xda,0x17,0x27,0x38,0xe2,0x0b,0x1e,0x37,0xe2,0x49,0x47,0x36,0xfa,
    0x41,0x3f,0x31,0xfa,0x0c,0x1f,0x38,0xe3,0x17,0x27,0x38,0xe1,0x13,0x26,0x3b,0xdb,0x0f,0x25,0x41,0xcb,0x07,0x20,0x41,0xce,0x18,0x2e,0x47,0xc7,0x5b,0x58,0x43,0xd7,
    0x99,0x7e,0x3d,0xf4,0x78,0x67,0x3e,0xff,0x1e,0x2b,0x40,0xff,0x18,0x27,0x3f,0xfe,0x22,0x2e,0x3f,0xff,0x1e,0x2b,0x3e,0xea,0x1f,0x2b,0x3d,0xf6,0x1e,0x2b,0x3d,0xff,
    0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x28,0x3a,0xfe,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x39,0xe8,0x1b,0x26,0x38,0xfa,0x1b,0x26,0x37,0xff,0x1a,0x26,0x36,0xff,
    0x1d,0x27,0x36,0xff,0x0c,0x1a,0x33,0xff,0x67,0x5c,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x10,0x1c,0x31,0xff,0x18,0x22,0x31,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,
    0x17,0x21,0x30,0xff,0x17,0x21,0x31,0xff,0x19,0x23,0x32,0xff,0x0f,0x1c,0x32,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0c,0x1b,0x34,0xff,0x1d,0x27,0x36,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x27,0x38,0xff,0x1c,0x27,0x38,0xff,0x1c,0x28,0x3a,0xe7,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3d,0xff,
    0x1f,0x2b,0x3d,0xff,0x1f,0x2b,0x3d,0xfa,0x24,0x2f,0x3f,0xe9,0x16,0x26,0x40,0xff,0x30,0x37,0x40,0xff,0x97,0x7c,0x3d,0xfe,0x77,0x69,0x3f,0xe5,0x15,0x2b,0x45,0xcb,
    0x08,0x21,0x40,0xcf,0x13,0x23,0x35,0xe9,0x18,0x29,0x3b,0xdb,0x15,0x25,0x37,0xe5,0x11,0x21,0x33,0xf2,0x1a,0x2a,0x3d,0xd7,0x04,0x18,0x33,0xec,0x59,0x53,0x3a,0xf3,
    0x4a,0x47,0x35,0xf3,0x05,0x19,0x33,0xed,0x18,0x2a,0x3d,0xd7,0x12,0x22,0x34,0xf0,0x14,0x25,0x37,0xe7,0x19,0x2a,0x3b,0xda,0x13,0x24,0x35,0xe9,0x09,0x20,0x3f,0xd1,
    0x12,0x29,0x45,0xcb,0x70,0x65,0x40,0xe3,0x9b,0x7e,0x3c,0xfd,0x36,0x3b,0x40,0xff,0x15,0x25,0x40,0xff,0x23,0x2f,0x40,0xeb,0x20,0x2c,0x3e,0xf6,0x20,0x2c,0x3e,0xff,
    0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xe9,0x1b,0x27,0x38,0xfb,0x1b,0x27,0x38,0xff,0x1b,0x26,0x37,0xff,
    0x1d,0x27,0x36,0xff,0x0c,0x1b,0x34,0xff,0x68,0x5d,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x10,0x1d,0x32,0xff,0x19,0x23,0x32,0xff,0x17,0x21,0x31,0xff,0x17,0x21,0x30,0xff,
    0x17,0x21,0x2f,0xfa,0x17,0x21,0x30,0xfa,0x19,0x22,0x31,0xfa,0x0f,0x1c,0x33,0xfa,0x76,0x5f,0x2c,0xfe,0x71,0x63,0x3b,0xfd,0x0c,0x1a,0x35,0xfa,0x1d,0x27,0x37,0xfa,
    0x1b,0x26,0x37,0xfa,0x1b,0x26,0x38,0xfa,0x1c,0x27,0x39,0xf9,0x1d,0x28,0x3a,0xe2,0x1c,0x28,0x3b,0xfa,0x1d,0x29,0x3b,0xfa,0x1e,0x2a,0x3c,0xfa,0x1d,0x29,0x3c,0xfa,
    0x1d,0x29,0x3d,0xfc,0x19,0x27,0x40,0xf9,0x10,0x22,0x40,0xe2,0x3f,0x42,0x41,0xff,0xa3,0x84,0x3d,0xf8,0x49,0x4b,0x40,0xdc,0x03,0x1e,0x41,0xce,0x15,0x27,0x39,0xdd,
    0x13,0x22,0x32,0xf4,0x16,0x27,0x3b,0xda,0x14,0x25,0x38,0xe2,0x11,0x20,0x31,0xf5,0x14,0x26,0x3a,0xe0,0x17,0x28,0x39,0xe1,0x03,0x17,0x31,0xf0,0x60,0x59,0x3c,0xf4,
    0x51,0x4c,0x35,0xf4,0x04,0x18,0x33,0xf0,0x16,0x27,0x38,0xe2,0x15,0x27,0x3a,0xde,0x11,0x20,0x31,0xf5,0x14,0x24,0x37,0xe4,0x16,0x28,0x3c,0xd8,0x13,0x22,0x32,0xf4,
    0x16,0x27,0x39,0xde,0x04,0x1e,0x41,0xce,0x40,0x46,0x41,0xda,0xa3,0x85,0x3c,0xf7,0x47,0x47,0x41,0xff,0x0f,0x22,0x40,0xe4,0x1a,0x28,0x41,0xf5,0x19,0x26,0x3a,0xfc,
    0x1d,0x29,0x3c,0xfa,0x1e,0x2a,0x3c,0xfa,0x1d,0x29,0x3b,0xf9,0x1d,0x28,0x3b,0xfa,0x1d,0x29,0x3b,0xe4,0x1c,0x27,0x39,0xf5,0x1b,0x26,0x39,0xfa,0x1b,0x26,0x37,0xfa,
    0x1d,0x27,0x37,0xfa,0x0c,0x1a,0x35,0xfa,0x69,0x5e,0x3b,0xfc,0x7e,0x65,0x2d,0xfe,0x10,0x1c,0x31,0xfa,0x19,0x22,0x31,0xfa,0x17,0x22,0x30,0xfa,0x17,0x21,0x2f,0xfa,
    0x17,0x22,0x31,0xe8,0x18,0x23,0x32,0xe8,0x1a,0x24,0x33,0xe8,0x0f,0x1c,0x34,0xe6,0x77,0x60,0x2c,0xfb,0x76,0x66,0x3c,0xf3,0x0c,0x1b,0x36,0xe6,0x1e,0x28,0x38,0xe8,
    0x1b,0x27,0x39,0xe8,0x1c,0x28,0x3a,0xe8,0x1c,0x28,0x3a,0xe7,0x1e,0x2a,0x3d,0xd1,0x1d,0x29,0x3c,0xe8,0x1e,0x2a,0x3c,0xe8,0x1f,0x2d,0x3e,0xe8,0x18,0x24,0x38,0xe6,
    0x69,0x75,0x84,0xf3,0xb2,0x9d,0x65,0xf6,0x55,0x4e,0x36,0xd4,0x9c,0x7e,0x39,0xf5,0x37,0x40,0x41,0xdd,0x04,0x1e,0x3f,0xd2,0x1a,0x29,0x38,0xe1,0x11,0x20,0x32,0xf4,
    0x15,0x27,0x3a,0xde,0x16,0x27,0x3b,0xdc,0x12,0x22,0x33,0xf2,0x14,0x24,0x34,0xef,0x19,0x2b,0x3c,0xd8,0x19,0x27,0x36,0xec,0x04,0x18,0x32,0xed,0x6a,0x60,0x3d,0xf5,
    0x58,0x51,0x36,0xf5,0x06,0x1a,0x33,0xed,0x18,0x26,0x35,0xee,0x19,0x2b,0x3c,0xd8,0x14,0x24,0x34,0xee,0x12,0x22,0x33,0xf2,0x15,0x27,0x3a,0xde,0x16,0x27,0x3b,0xdc,
    0x10,0x20,0x31,0xf5,0x19,0x29,0x38,0xe2,0x06,0x1f,0x3f,0xd2,0x2e,0x3a,0x41,0xdb,0x9c,0x7f,0x3b,0xf4,0x5e,0x55,0x38,0xda,0xa5,0x91,0x59,0xf4,0x67,0x74,0x82,0xf4,
    0x1a,0x26,0x3a,0xe6,0x1f,0x2b,0x3e,0xe8,0x1e,0x2b,0x3c,0xe7,0x1e,0x2a,0x3c,0xe8,0x1e,0x2a,0x3c,0xd3,0x1d,0x29,0x3a,0xe3,0x1c,0x28,0x3a,0xe8,0x1b,0x27,0x39,0xe8,
    0x1e,0x28,0x38,0xe8,0x0c,0x1b,0x36,0xe6,0x6c,0x60,0x3d,0xf1,0x7f,0x66,0x2d,0xfc,0x10,0x1d,0x32,0xe7,0x19,0x24,0x33,0xe8,0x18,0x23,0x32,0xe8,0x17,0x22,0x31,0xe8,
    0x17,0x22,0x31,0xff,0x18,0x22,0x32,0xff,0x1a,0x24,0x33,0xff,0x10,0x1d,0x34,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1c,0x36,0xff,0x1e,0x29,0x38,0xff,
    0x1c,0x27,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1d,0x29,0x3c,0xe8,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3e,0xff,0x21,0x2d,0x3e,0xff,0x15,0x26,0x41,0xff,
    0x81,0x74,0x4e,0xfb,0xcc,0xb7,0x7b,0xfe,0xaf,0xb1,0xaa,0xff,0x3f,0x47,0x48,0xe2,0x13,0x22,0x30,0xdb,0x2f,0x38,0x3a,0xe7,0x0b,0x1d,0x32,0xf4,0x16,0x25,0x35,0xed,
    0x19,0x2a,0x3b,0xd9,0x11,0x21,0x33,0xf4,0x0d,0x1e,0x33,0xf1,0x07,0x1b,0x35,0xe8,0x04,0x1b,0x39,0xd8,0x03,0x16,0x31,0xf0,0x00,0x0a,0x30,0xeb,0x6c,0x61,0x3c,0xf6,
    0x5a,0x51,0x33,0xf6,0x00,0x0e,0x33,0xeb,0x01,0x15,0x31,0xf0,0x03,0x1b,0x3a,0xd9,0x07,0x1b,0x36,0xe7,0x0c,0x1e,0x33,0xf1,0x10,0x20,0x33,0xf4,0x18,0x2a,0x3b,0xda,
    0x16,0x25,0x36,0xec,0x0b,0x1d,0x32,0xf4,0x2f,0x36,0x3a,0xe8,0x18,0x27,0x35,0xdb,0x32,0x3c,0x42,0xe0,0x99,0x9a,0x94,0xff,0xdc,0xc6,0x87,0xff,0x89,0x79,0x4b,0xed,
    0x10,0x1f,0x39,0xf9,0x22,0x2e,0x40,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3b,0xea,0x1c,0x28,0x3a,0xfd,0x1c,0x28,0x3a,0xff,0x1c,0x27,0x39,0xff,
    0x1e,0x29,0x38,0xff,0x0d,0x1c,0x36,0xff,0x68,0x5d,0x3c,0xff,0x7e,0x65,0x2d,0xff,0x11,0x1e,0x33,0xff,0x1a,0x24,0x33,0xff,0x18,0x22,0x32,0xff,0x17,0x22,0x31,0xff,
    0x17,0x22,0x31,0xfe,0x18,0x23,0x32,0xfe,0x1a,0x24,0x33,0xfe,0x10,0x1e,0x34,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1c,0x36,0xfe,0x1e,0x29,0x38,0xfe,
    0x1c,0x27,0x39,0xfe,0x1c,0x28,0x3a,0xfe,0x1d,0x29,0x3a,0xfd,0x1e,0x2a,0x3d,0xe5,0x1e,0x2a,0x3d,0xfe,0x1e,0x2b,0x3d,0xfe,0x1f,0x2c,0x3e,0xfe,0x1e,0x2b,0x40,0xfe,
    0x22,0x2c,0x36,0xf9,0x54,0x52,0x47,0xee,0x7e,0x8e,0xa4,0xf8,0x9c,0xab,0xbd,0xfe,0x3c,0x4d,0x61,0xdf,0x30,0x35,0x2e,0xe2,0x2b,0x34,0x38,0xe9,0x01,0x1c,0x41,0xc7,
    0x07,0x1c,0x3a,0xd4,0x12,0x22,0x38,0xdf,0x25,0x30,0x38,0xe5,0x44,0x48,0x3b,0xe9,0x6b,0x65,0x3f,0xe9,0x8a,0x7b,0x3f,0xf9,0xad,0x96,0x44,0xfa,0xd2,0xaf,0x48,0xfe,
    0xd4,0xaa,0x44,0xfe,0xb8,0x95,0x40,0xfa,0x92,0x7b,0x3c,0xf9,0x70,0x66,0x3d,0xeb,0x49,0x49,0x3a,0xe8,0x26,0x31,0x38,0xe6,0x11,0x23,0x39,0xde,0x04,0x1c,0x3b,0xd6,
    0x01,0x1d,0x41,0xc6,0x2d,0x35,0x39,0xe8,0x32,0x37,0x31,0xe2,0x2c,0x3d,0x50,0xe0,0x8b,0x99,0xac,0xfd,0x95,0xa5,0xbc,0xf9,0x3d,0x42,0x45,0xe0,0x14,0x1b,0x22,0xe8,
    0x1e,0x2b,0x3f,0xfc,0x1f,0x2c,0x3e,0xfe,0x1e,0x2b,0x3d,0xfd,0x1e,0x2b,0x3d,0xfe,0x1d,0x29,0x3c,0xe7,0x1c,0x28,0x3b,0xf9,0x1d,0x28,0x3a,0xfe,0x1c,0x27,0x39,0xfe,
    0x1e,0x29,0x38,0xfe,0x0d,0x1c,0x36,0xfe,0x68,0x5d,0x3c,0xff,0x7e,0x65,0x2d,0xff,0x11,0x1e,0x33,0xfe,0x1a,0x24,0x33,0xfe,0x18,0x23,0x32,0xfe,0x18,0x22,0x31,0xfe,
    0x18,0x22,0x32,0xff,0x18,0x23,0x33,0xff,0x1a,0x24,0x34,0xff,0x10,0x1e,0x34,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1d,0x37,0xff,0x1e,0x29,0x38,0xff,
    0x1c,0x28,0x39,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x2a,0x3c,0xe6,0x1e,0x2b,0x3d,0xff,0x1f,0x2b,0x3e,0xff,0x22,0x2d,0x3f,0xff,0x13,0x24,0x40,0xfe,
    0x5c,0x56,0x42,0xff,0x81,0x6d,0x37,0xe9,0x0c,0x1c,0x31,0xda,0x71,0x7b,0x85,0xf4,0xa8,0xb6,0xc9,0xff,0x5a,0x69,0x7a,0xeb,0x7a,0x67,0x32,0xef,0x99,0x86,0x48,0xe2,
    0xaf,0x9a,0x48,0xf0,0xd1,0xb1,0x4c,0xf1,0xe1,0xb9,0x4c,0xf7,0xe3,0xb4,0x49,0xff,0xe1,0xa9,0x47,0xff,0xd7,0x96,0x42,0xff,0xc0,0x73,0x3b,0xff,0xc7,0x7a,0x3a,0xff,
    0x9d,0x8d,0x53,0xff,0x85,0x7d,0x56,0xff,0xb6,0x9c,0x52,0xff,0xd0,0xac,0x4f,0xff,0xdf,0xb5,0x4b,0xff,0xe6,0xb9,0x4a,0xf7,0xdb,0xb1,0x47,0xf1,0xb9,0x99,0x44,0xf0,
    0x9f,0x87,0x47,0xe3,0x81,0x6f,0x39,0xf0,0x47,0x56,0x68,0xeb,0xa0,0xaf,0xc2,0xff,0x8d,0x95,0x9f,0xf5,0x0f,0x14,0x22,0xd6,0x5b,0x4e,0x27,0xe0,0x66,0x5e,0x45,0xff,
    0x13,0x24,0x40,0xff,0x22,0x2d,0x3f,0xff,0x1f,0x2b,0x3e,0xfe,0x1f,0x2b,0x3d,0xff,0x1d,0x2a,0x3c,0xe8,0x1d,0x29,0x3b,0xfa,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x39,0xff,
    0x1e,0x29,0x39,0xff,0x0d,0x1d,0x36,0xff,0x68,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x11,0x1e,0x34,0xff,0x1a,0x24,0x34,0xff,0x18,0x23,0x33,0xff,0x18,0x22,0x32,0xff,
    0x18,0x22,0x32,0xff,0x18,0x23,0x33,0xff,0x1a,0x25,0x34,0xff,0x10,0x1e,0x35,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1d,0x37,0xff,0x1f,0x29,0x39,0xff,
    0x1c,0x28,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfe,0x1f,0x2b,0x3c,0xe6,0x1f,0x2b,0x3e,0xff,0x1f,0x2c,0x3e,0xff,0x1f,0x2c,0x3f,0xff,0x23,0x2f,0x40,0xff,
    0x9c,0x80,0x3d,0xf9,0x2b,0x38,0x42,0xda,0x0e,0x21,0x38,0xde,0x0c,0x1b,0x29,0xd8,0x55,0x5f,0x6b,0xf1,0xe0,0xc5,0x7f,0xff,0xdb,0xb9,0x5c,0xff,0xe7,0xaf,0x46,0xff,
    0xc6,0x7b,0x3d,0xff,0xb5,0x61,0x36,0xff,0xa2,0x45,0x30,0xff,0x93,0x2f,0x2a,0xff,0x8a,0x20,0x26,0xff,0x87,0x19,0x24,0xff,0x7c,0x0a,0x21,0xff,0xad,0x49,0x2c,0xff,
    0x63,0x6a,0x58,0xff,0x00,0x24,0x5e,0xff,0x12,0x32,0x5d,0xff,0x1a,0x37,0x5c,0xff,0x2e,0x44,0x5b,0xff,0x4b,0x57,0x59,0xff,0x71,0x6f,0x57,0xff,0x92,0x85,0x54,0xff,
    0xe2,0xb9,0x51,0xff,0xa8,0x85,0x31,0xf6,0xcc,0xb6,0x79,0xff,0x71,0x79,0x80,0xee,0x02,0x0a,0x13,0xd2,0x0d,0x1e,0x31,0xdd,0x29,0x39,0x45,0xdb,0x9d,0x81,0x3c,0xf7,
    0x29,0x33,0x40,0xff,0x1d,0x2b,0x3f,0xfe,0x1f,0x2c,0x3e,0xfe,0x1f,0x2b,0x3e,0xff,0x1e,0x2a,0x3d,0xe8,0x1d,0x29,0x3c,0xfa,0x1d,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xff,
    0x1f,0x29,0x39,0xff,0x0e,0x1d,0x37,0xff,0x68,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x12,0x1f,0x34,0xff,0x1a,0x25,0x34,0xff,0x19,0x23,0x33,0xff,0x18,0x22,0x32,0xff,
    0x18,0x23,0x32,0xff,0x19,0x23,0x33,0xff,0x1b,0x25,0x34,0xff,0x11,0x1e,0x35,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3d,0xff,0x0e,0x1d,0x38,0xff,0x1f,0x2a,0x39,0xff,
    0x1d,0x28,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3d,0xe8,0x1f,0x2b,0x3f,0xff,0x22,0x2e,0x3f,0xff,0x13,0x24,0x40,0xff,0x62,0x59,0x3f,0xff,
    0x7e,0x6f,0x41,0xe3,0x03,0x1b,0x3a,0xe0,0x1b,0x2c,0x3d,0xd8,0x10,0x21,0x36,0xee,0x15,0x1f,0x26,0xe9,0x69,0x60,0x45,0xed,0xa4,0x9f,0x78,0xfc,0xc8,0x83,0x38,0xfe,
    0x7e,0x0b,0x22,0xfe,0x88,0x19,0x24,0xfe,0x89,0x1a,0x24,0xff,0x8c,0x1e,0x25,0xff,0x8e,0x22,0x26,0xff,0x90,0x26,0x26,0xff,0x88,0x1b,0x25,0xff,0xb2,0x53,0x2e,0xff,
    0x6e,0x71,0x57,0xff,0x13,0x32,0x5d,0xff,0x23,0x3e,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1a,0x37,0x5c,0xff,0x14,0x34,0x5d,0xff,0x11,0x32,0x5d,0xfe,0x00,0x25,0x5e,0xfe,
    0xa6,0x91,0x51,0xfe,0x87,0x70,0x37,0xef,0x62,0x55,0x34,0xe3,0x12,0x17,0x17,0xdd,0x10,0x20,0x34,0xed,0x1c,0x2e,0x3f,0xd8,0x02,0x1a,0x38,0xe1,0x74,0x68,0x41,0xe1,
    0x6c,0x5f,0x3f,0xff,0x12,0x24,0x40,0xff,0x22,0x2e,0x3f,0xff,0x1f,0x2c,0x3f,0xff,0x1e,0x2a,0x3d,0xea,0x1d,0x29,0x3b,0xfc,0x1d,0x29,0x3b,0xff,0x1d,0x28,0x3a,0xff,
    0x1f,0x2a,0x39,0xff,0x0e,0x1d,0x37,0xff,0x69,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x12,0x1f,0x34,0xff,0x1a,0x25,0x35,0xff,0x19,0x23,0x33,0xff,0x18,0x23,0x32,0xff,
    0x17,0x23,0x32,0xf6,0x18,0x23,0x33,0xf6,0x1a,0x25,0x34,0xf6,0x10,0x1f,0x34,0xf6,0x76,0x5f,0x2d,0xfd,0x74,0x64,0x3d,0xfa,0x0d,0x1d,0x38,0xf5,0x1f,0x2a,0x3a,0xf6,
    0x1d,0x29,0x3a,0xf6,0x1d,0x29,0x3b,0xf6,0x1e,0x2a,0x3c,0xf5,0x1f,0x2b,0x3e,0xde,0x1f,0x2c,0x3e,0xf6,0x21,0x2d,0x3f,0xf6,0x19,0x29,0x40,0xf6,0x90,0x77,0x3d,0xfb,
    0x33,0x3c,0x3f,0xde,0x0d,0x20,0x37,0xe5,0x15,0x26,0x3a,0xe0,0x12,0x21,0x32,0xf4,0x13,0x23,0x36,0xf3,0x00,0x09,0x2d,0xe9,0x69,0x64,0x3c,0xe5,0xd8,0x96,0x42,0xff,
    0x88,0x1b,0x24,0xfe,0x90,0x26,0x26,0xff,0x8f,0x24,0x26,0xff,0x8e,0x23,0x26,0xff,0x8e,0x22,0x26,0xff,0x8f,0x24,0x26,0xff,0x86,0x18,0x24,0xff,0xae,0x50,0x2e,0xff,
    0x6b,0x6f,0x56,0xff,0x10,0x30,0x5d,0xff,0x21,0x3c,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1f,0x3b,0x5c,0xff,0x20,0x3b,0x5c,0xff,0x23,0x3e,0x5c,0xff,0x13,0x33,0x5c,0xfe,
    0xba,0x9f,0x53,0xff,0x72,0x5b,0x26,0xea,0x00,0x00,0x20,0xe1,0x14,0x25,0x38,0xf3,0x12,0x21,0x33,0xf5,0x14,0x25,0x38,0xe2,0x0f,0x22,0x37,0xe4,0x29,0x35,0x3e,0xde,
    0x93,0x7a,0x3e,0xfa,0x1e,0x2c,0x40,0xf7,0x20,0x2c,0x3f,0xf5,0x1f,0x2c,0x3f,0xf6,0x1e,0x2c,0x3e,0xe0,0x1d,0x2a,0x3c,0xf1,0x1e,0x29,0x3c,0xf6,0x1d,0x29,0x3a,0xf6,
    0x1f,0x2a,0x3a,0xf6,0x0d,0x1d,0x38,0xf5,0x6b,0x5e,0x3d,0xfa,0x7f,0x65,0x2d,0xfe,0x11,0x1f,0x34,0xf6,0x19,0x25,0x35,0xf6,0x18,0x24,0x33,0xf6,0x17,0x23,0x32,0xf6,
    0x19,0x23,0x34,0xea,0x19,0x25,0x35,0xea,0x1b,0x26,0x36,0xea,0x10,0x1f,0x36,0xe9,0x77,0x60,0x2c,0xfb,0x76,0x67,0x3d,0xf4,0x0e,0x1d,0x39,0xe8,0x1f,0x2a,0x3a,0xea,
    0x1d,0x29,0x3b,0xea,0x1e,0x2a,0x3d,0xea,0x1e,0x2a,0x3d,0xe9,0x1f,0x2c,0x3e,0xd4,0x20,0x2d,0x40,0xea,0x19,0x28,0x40,0xe9,0x3e,0x42,0x41,0xeb,0x91,0x7a,0x3f,0xec,
    0x0e,0x26,0x42,0xd0,0x1b,0x2e,0x41,0xcb,0x16,0x29,0x3e,0xd5,0x16,0x27,0x3b,0xdb,0x19,0x29,0x3b,0xdc,0x0c,0x22,0x3f,0xd0,0x62,0x65,0x46,0xd6,0xd8,0x99,0x41,0xff,
    0x88,0x1a,0x24,0xfe,0x8f,0x23,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8f,0x24,0x26,0xff,0x87,0x17,0x24,0xff,0xbc,0x55,0x2f,0xff,
    0x72,0x76,0x5b,0xff,0x0e,0x2f,0x5e,0xff,0x21,0x3c,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x20,0x3b,0x5c,0xff,0x13,0x33,0x5c,0xfe,
    0xbf,0xa2,0x50,0xff,0x6e,0x5d,0x2d,0xe0,0x07,0x1f,0x3d,0xd2,0x19,0x29,0x3c,0xdc,0x16,0x27,0x3b,0xdb,0x16,0x29,0x3d,0xd6,0x1b,0x2e,0x42,0xca,0x0b,0x23,0x42,0xd0,
    0x8d,0x77,0x40,0xea,0x48,0x48,0x40,0xec,0x17,0x27,0x40,0xe8,0x21,0x2d,0x40,0xea,0x1e,0x2c,0x3f,0xd6,0x1f,0x2b,0x3e,0xe6,0x1e,0x2a,0x3d,0xea,0x1d,0x29,0x3b,0xea,
    0x1f,0x2a,0x3a,0xea,0x0e,0x1d,0x38,0xe9,0x6d,0x61,0x3d,0xf3,0x80,0x66,0x2d,0xfc,0x11,0x1f,0x35,0xe9,0x1b,0x26,0x36,0xea,0x19,0x25,0x35,0xea,0x19,0x23,0x34,0xea,
    0x19,0x23,0x34,0xff,0x19,0x24,0x35,0xff,0x1b,0x25,0x36,0xff,0x11,0x1f,0x37,0xff,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xff,0x1f,0x2a,0x3b,0xff,
    0x1d,0x29,0x3c,0xff,0x1e,0x2b,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3e,0xe9,0x22,0x2e,0x40,0xff,0x13,0x25,0x41,0xff,0x64,0x5a,0x40,0xff,0x74,0x67,0x41,0xe2,
    0x04,0x1c,0x3a,0xdf,0x1a,0x2c,0x3f,0xd2,0x13,0x24,0x37,0xe7,0x13,0x24,0x37,0xe6,0x15,0x25,0x36,0xea,0x08,0x1d,0x3b,0xd6,0x53,0x56,0x40,0xe3,0xd9,0x9d,0x43,0xff,
    0x8a,0x1d,0x25,0xfe,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x90,0x22,0x26,0xff,0x82,0x24,0x27,0xff,0x70,0x42,0x2c,0xff,
    0x51,0x51,0x3e,0xff,0x20,0x38,0x55,0xff,0x1e,0x3b,0x5d,0xff,0x1e,0x3a,0x5b,0xff,0x1e,0x3a,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1f,0x3a,0x5c,0xff,0x17,0x35,0x5c,0xfe,
    0xc5,0xa5,0x4f,0xff,0x61,0x53,0x2b,0xe0,0x04,0x1d,0x3b,0xd3,0x15,0x25,0x36,0xeb,0x13,0x24,0x37,0xe6,0x13,0x24,0x36,0xe8,0x1a,0x2c,0x3f,0xd2,0x05,0x1c,0x3a,0xdf,
    0x69,0x61,0x40,0xe0,0x6c,0x60,0x40,0xff,0x12,0x24,0x41,0xff,0x23,0x2f,0x40,0xff,0x1f,0x2b,0x3e,0xeb,0x1e,0x2a,0x3d,0xfd,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3c,0xff,
    0x1f,0x2a,0x3b,0xff,0x0e,0x1e,0x39,0xff,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2d,0xff,0x12,0x20,0x36,0xff,0x1b,0x25,0x36,0xff,0x19,0x24,0x35,0xff,0x19,0x23,0x34,0xff,
    0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xfe,0x1b,0x26,0x35,0xfe,0x11,0x1f,0x36,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x38,0xfe,0x1f,0x2a,0x3a,0xfe,
    0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xfe,0x1e,0x2a,0x3d,0xfd,0x1f,0x2c,0x3f,0xe5,0x22,0x2e,0x3f,0xfe,0x13,0x24,0x40,0xfe,0x7d,0x6a,0x3e,0xfe,0x4f,0x4f,0x40,0xdc,
    0x07,0x1c,0x37,0xe7,0x17,0x28,0x3b,0xdc,0x11,0x21,0x33,0xf3,0x12,0x22,0x34,0xef,0x13,0x22,0x33,0xf3,0x0a,0x1e,0x3a,0xdb,0x45,0x4a,0x3b,0xeb,0xd9,0xa1,0x44,0xff,
    0x8d,0x21,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8e,0x22,0x26,0xff,0x8b,0x22,0x26,0xff,0x8f,0x21,0x26,0xff,0x81,0x2b,0x28,0xff,0x11,0x1d,0x22,0xff,
    0x17,0x18,0x1c,0xff,0x2a,0x3d,0x50,0xff,0x1c,0x39,0x5e,0xff,0x1e,0x39,0x5b,0xff,0x1e,0x3a,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1e,0x3a,0x5c,0xff,0x1b,0x39,0x5c,0xff,
    0xcb,0xa8,0x4d,0xff,0x53,0x48,0x29,0xe5,0x07,0x1d,0x39,0xda,0x13,0x22,0x33,0xf3,0x12,0x22,0x34,0xef,0x11,0x21,0x33,0xf3,0x17,0x28,0x3a,0xdd,0x09,0x1d,0x37,0xe6,
    0x44,0x49,0x40,0xdc,0x84,0x6e,0x3e,0xfd,0x15,0x26,0x40,0xfe,0x22,0x2e,0x40,0xfe,0x20,0x2c,0x3e,0xe7,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3c,0xfe,0x1d,0x29,0x3b,0xfe,
    0x1f,0x2a,0x3a,0xfe,0x0e,0x1e,0x38,0xfe,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xfe,0x1b,0x25,0x35,0xfe,0x19,0x24,0x34,0xfe,0x19,0x23,0x33,0xfe,
    0x19,0x23,0x33,0xff,0x19,0x24,0x34,0xff,0x1b,0x26,0x35,0xff,0x11,0x1f,0x36,0xff,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xff,0x20,0x2b,0x3a,0xff,
    0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2b,0x3d,0xfe,0x20,0x2c,0x3f,0xe6,0x22,0x2e,0x3f,0xff,0x1a,0x29,0x41,0xff,0x8a,0x74,0x3d,0xfc,0x36,0x3e,0x3f,0xdc,
    0x0e,0x21,0x37,0xe4,0x18,0x29,0x3a,0xdd,0x14,0x22,0x33,0xf1,0x14,0x23,0x34,0xed,0x15,0x24,0x34,0xf0,0x0e,0x22,0x3c,0xd7,0x3c,0x42,0x3a,0xed,0xd9,0xa4,0x44,0xff,
    0x90,0x26,0x27,0xff,0x8e,0x22,0x26,0xff,0x8f,0x24,0x26,0xff,0x8f,0x23,0x26,0xff,0x97,0x23,0x26,0xff,0x96,0x21,0x26,0xff,0x94,0x27,0x27,0xff,0x1d,0x16,0x1d,0xff,
    0x0e,0x17,0x21,0xff,0x25,0x3e,0x5b,0xff,0x1c,0x3b,0x61,0xff,0x1f,0x3d,0x60,0xff,0x1f,0x3b,0x5c,0xff,0x21,0x3b,0x5c,0xff,0x1f,0x3b,0x5c,0xff,0x22,0x3d,0x5c,0xff,
    0xcf,0xaa,0x4b,0xff,0x46,0x40,0x27,0xe7,0x09,0x20,0x3b,0xd7,0x15,0x23,0x34,0xf0,0x13,0x22,0x34,0xed,0x13,0x22,0x33,0xf1,0x16,0x28,0x3a,0xdf,0x10,0x22,0x38,0xe3,
    0x2d,0x37,0x3e,0xdc,0x8e,0x77,0x3e,0xfa,0x1e,0x2b,0x41,0xff,0x21,0x2d,0x40,0xff,0x1f,0x2b,0x3e,0xe8,0x1e,0x2a,0x3d,0xfa,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3b,0xff,
    0x20,0x2b,0x3a,0xff,0x0f,0x1e,0x38,0xff,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xff,0x1b,0x26,0x35,0xff,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xff,
    0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xfe,0x1b,0x26,0x35,0xff,0x11,0x1f,0x36,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xfe,0x20,0x2b,0x3a,0xff,
    0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xfe,0x1e,0x2b,0x3d,0xfd,0x1f,0x2c,0x3f,0xe5,0x1e,0x2c,0x40,0xff,0x1d,0x2b,0x41,0xfe,0x8d,0x77,0x3e,0xf8,0x20,0x30,0x3d,0xdb,
    0x0a,0x1d,0x37,0xe2,0x0d,0x21,0x39,0xde,0x09,0x1b,0x33,0xf0,0x09,0x1c,0x33,0xec,0x0a,0x1c,0x32,0xef,0x05,0x1b,0x3a,0xd6,0x2a,0x34,0x35,0xee,0xd7,0xa4,0x45,0xff,
    0x8e,0x23,0x27,0xff,0x86,0x19,0x25,0xff,0x89,0x1a,0x25,0xff,0x85,0x22,0x27,0xff,0x5a,0x2c,0x28,0xff,0x69,0x29,0x28,0xff,0x7d,0x2b,0x2a,0xff,0x88,0x6d,0x4b,0xff,
    0x79,0x75,0x55,0xff,0x2d,0x3e,0x52,0xff,0x28,0x37,0x47,0xff,0x2c,0x36,0x3d,0xff,0x20,0x38,0x56,0xff,0x15,0x33,0x5d,0xff,0x14,0x32,0x5c,0xff,0x1e,0x39,0x5c,0xff,
    0xd1,0xaa,0x4a,0xff,0x3a,0x36,0x27,0xe8,0x0a,0x21,0x3f,0xd6,0x11,0x22,0x35,0xef,0x0e,0x20,0x36,0xec,0x0c,0x1e,0x34,0xf0,0x0f,0x23,0x3a,0xe0,0x0d,0x21,0x38,0xe0,
    0x19,0x2a,0x3d,0xdd,0x90,0x79,0x3f,0xf5,0x23,0x2f,0x41,0xfe,0x1d,0x2b,0x40,0xfe,0x1e,0x2c,0x3e,0xe7,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3d,0xfe,0x1d,0x29,0x3b,0xfe,
    0x20,0x2b,0x3b,0xff,0x0f,0x1e,0x39,0xfe,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xfe,0x1b,0x26,0x35,0xff,0x19,0x24,0x34,0xfe,0x19,0x23,0x33,0xfe,
    0x19,0x23,0x33,0xff,0x19,0x24,0x34,0xff,0x1b,0x26,0x36,0xff,0x11,0x1f,0x37,0xff,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0f,0x1e,0x3a,0xff,0x20,0x2b,0x3c,0xff,
    0x1e,0x29,0x3c,0xff,0x1e,0x2a,0x3e,0xff,0x1f,0x2c,0x3e,0xff,0x26,0x2f,0x3e,0xea,0x2b,0x34,0x3f,0xff,0x3e,0x41,0x40,0xff,0x97,0x7c,0x3d,0xfa,0x53,0x50,0x3b,0xe7,
    0x56,0x50,0x39,0xed,0x64,0x5a,0x3a,0xed,0x69,0x5c,0x36,0xf8,0x74,0x64,0x37,0xf7,0x7e,0x6b,0x37,0xf9,0x8a,0x72,0x39,0xf2,0x98,0x7c,0x38,0xfb,0xdb,0xad,0x47,0xff,
    0xc7,0x7a,0x39,0xff,0xc4,0x72,0x36,0xff,0xca,0x75,0x37,0xff,0xb3,0x6f,0x36,0xff,0x14,0x1e,0x20,0xff,0x02,0x0e,0x16,0xff,0x3c,0x40,0x36,0xff,0xfd,0xd0,0x5e,0xff,
    0xff,0xd5,0x5e,0xff,0x44,0x4a,0x3e,0xff,0x02,0x0d,0x15,0xff,0x15,0x1a,0x1c,0xff,0x79,0x75,0x4d,0xff,0x87,0x85,0x58,0xff,0x82,0x80,0x56,0xff,0x90,0x88,0x55,0xff,
    0xd1,0xa9,0x46,0xfd,0x65,0x54,0x29,0xee,0x97,0x80,0x41,0xf2,0x86,0x71,0x3b,0xf9,0x7b,0x6b,0x3b,0xf7,0x70,0x62,0x39,0xf8,0x67,0x5d,0x3b,0xef,0x5b,0x55,0x3a,0xec,
    0x52,0x4f,0x3c,0xe7,0x9c,0x80,0x3d,0xf8,0x44,0x45,0x40,0xff,0x2c,0x35,0x3f,0xff,0x25,0x30,0x3d,0xec,0x1f,0x2b,0x3d,0xfd,0x1e,0x2a,0x3e,0xff,0x1e,0x2a,0x3c,0xff,
    0x20,0x2b,0x3c,0xff,0x0f,0x1e,0x3a,0xff,0x69,0x5f,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x13,0x20,0x36,0xff,0x1b,0x26,0x37,0xff,0x19,0x24,0x34,0xff,0x19,0x23,0x34,0xff,
    0x19,0x23,0x33,0xf2,0x19,0x24,0x34,0xf2,0x1b,0x26,0x35,0xf2,0x10,0x1e,0x37,0xf1,0x76,0x5f,0x2d,0xfd,0x75,0x66,0x3d,0xf8,0x0e,0x1d,0x39,0xf1,0x20,0x2b,0x3b,0xf2,
    0x1d,0x2a,0x3c,0xf2,0x1e,0x2a,0x3d,0xf2,0x1e,0x2b,0x3d,0xf1,0x21,0x2d,0x3e,0xdb,0x21,0x2e,0x40,0xf2,0x27,0x31,0x41,0xf1,0x94,0x7b,0x3e,0xf4,0x2d,0x39,0x3d,0xdf,
    0x1f,0x2d,0x39,0xe4,0x26,0x32,0x3b,0xe2,0x25,0x30,0x36,0xf2,0x28,0x33,0x37,0xef,0x2e,0x36,0x37,0xf2,0x33,0x3d,0x40,0xdc,0x42,0x46,0x3b,0xf0,0xd8,0xac,0x46,0xff,
    0x89,0x4a,0x3b,0xff,0x6d,0x3c,0x3e,0xff,0x5f,0x43,0x48,0xff,0x51,0x48,0x4b,0xff,0x2a,0x2c,0x2d,0xff,0x23,0x29,0x31,0xff,0x31,0x3c,0x47,0xff,0xae,0x9d,0x61,0xff,
    0xc1,0xa0,0x5b,0xff,0x68,0x36,0x32,0xff,0x41,0x23,0x24,0xff,0x36,0x29,0x26,0xff,0x7a,0x3e,0x35,0xff,0x77,0x3f,0x3d,0xff,0x5e,0x3f,0x46,0xff,0x63,0x51,0x4d,0xff,
    0xd9,0xaf,0x47,0xfe,0x32,0x30,0x24,0xe9,0x23,0x30,0x39,0xdc,0x24,0x2c,0x33,0xf0,0x20,0x2a,0x33,0xef,0x1e,0x2a,0x32,0xf2,0x20,0x2c,0x37,0xe4,0x1d,0x2a,0x38,0xe3,
    0x24,0x30,0x3c,0xe0,0x93,0x7a,0x3d,0xf3,0x2c,0x34,0x41,0xf2,0x20,0x2d,0x40,0xf2,0x21,0x2e,0x3f,0xdd,0x1f,0x2b,0x3e,0xed,0x1e,0x2a,0x3d,0xf2,0x1d,0x2a,0x3c,0xf2,
    0x20,0x2b,0x3c,0xf2,0x0e,0x1d,0x39,0xf1,0x6b,0x61,0x3e,0xf7,0x80,0x65,0x2d,0xfd,0x13,0x1f,0x37,0xf1,0x1b,0x26,0x36,0xf2,0x19,0x24,0x34,0xf2,0x19,0x23,0x33,0xf2,
    0x19,0x23,0x33,0xee,0x19,0x24,0x34,0xee,0x1b,0x26,0x35,0xee,0x11,0x1f,0x36,0xed,0x77,0x60,0x2c,0xfc,0x76,0x67,0x3d,0xf6,0x0e,0x1e,0x39,0xec,0x20,0x2b,0x3c,0xee,
    0x1e,0x29,0x3c,0xee,0x1e,0x2a,0x3d,0xee,0x1f,0x2c,0x3d,0xed,0x20,0x2d,0x40,0xd7,0x20,0x2e,0x40,0xee,0x1a,0x29,0x41,0xed,0x8e,0x77,0x3e,0xf6,0x2d,0x38,0x3e,0xdd,
    0x0b,0x1e,0x38,0xe3,0x11,0x24,0x3a,0xdd,0x0c,0x1e,0x32,0xf1,0x0c,0x1e,0x33,0xed,0x0b,0x1c,0x33,0xf0,0x10,0x24,0x3c,0xd7,0x00,0x14,0x33,0xe9,0xa9,0x8c,0x3e,0xfb,
    0x84,0x7c,0x56,0xff,0x01,0x2b,0x5f,0xff,0x16,0x39,0x5f,0xff,0x17,0x38,0x5e,0xff,0x24,0x3e,0x5d,0xff,0x20,0x3e,0x60,0xff,0x23,0x3e,0x5f,0xff,0x19,0x23,0x2d,0xff,
    0x24,0x1e,0x23,0xff,0x93,0x25,0x26,0xff,0x98,0x24,0x28,0xff,0x92,0x27,0x28,0xff,0x8f,0x1f,0x24,0xff,0x91,0x1e,0x23,0xff,0x85,0x0f,0x1f,0xff,0xc2,0x70,0x3b,0xff,
    0xb0,0x92,0x39,0xf5,0x04,0x0e,0x20,0xe2,0x14,0x29,0x40,0xd8,0x0d,0x1e,0x33,0xef,0x0f,0x20,0x34,0xed,0x0e,0x1f,0x33,0xf1,0x12,0x25,0x3a,0xdf,0x0d,0x20,0x38,0xe2,
    0x24,0x32,0x3e,0xdd,0x91,0x78,0x3e,0xf5,0x1f,0x2d,0x41,0xee,0x20,0x2d,0x40,0xee,0x1f,0x2c,0x40,0xd9,0x1e,0x2b,0x3e,0xe9,0x1e,0x2a,0x3d,0xee,0x1e,0x2a,0x3c,0xee,
    0x20,0x2b,0x3c,0xee,0x0f,0x1e,0x39,0xec,0x6c,0x60,0x3e,0xf5,0x80,0x65,0x2d,0xfd,0x12,0x20,0x36,0xed,0x1b,0x26,0x36,0xee,0x19,0x24,0x34,0xee,0x19,0x23,0x33,0xee,
    0x19,0x23,0x34,0xff,0x19,0x24,0x35,0xff,0x1b,0x26,0x36,0xff,0x11,0x1f,0x37,0xff,0x76,0x5f,0x2d,0xff,0x73,0x65,0x3d,0xff,0x0f,0x1e,0x3a,0xff,0x20,0x2b,0x3c,0xff,
    0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3e,0xff,0x1f,0x2c,0x3e,0xff,0x1f,0x2b,0x3f,0xe9,0x23,0x2f,0x41,0xff,0x16,0x27,0x42,0xff,0x82,0x6f,0x3e,0xff,0x45,0x49,0x40,0xdc,
    0x0a,0x1e,0x37,0xe5,0x18,0x29,0x3b,0xdb,0x13,0x21,0x33,0xf1,0x13,0x23,0x34,0xed,0x13,0x22,0x33,0xf1,0x18,0x2a,0x3b,0xda,0x0d,0x20,0x37,0xe7,0x26,0x2f,0x33,0xf1,
    0xda,0xb0,0x49,0xfe,0x43,0x52,0x5a,0xff,0x17,0x34,0x5c,0xff,0x21,0x3b,0x5c,0xff,0x1c,0x39,0x5c,0xff,0x1b,0x38,0x5d,0xff,0x28,0x3e,0x56,0xff,0x19,0x1b,0x1f,0xff,
    0x0f,0x19,0x1f,0xff,0x80,0x2b,0x28,0xff,0x8f,0x20,0x26,0xff,0x8c,0x21,0x26,0xff,0x8e,0x24,0x27,0xff,0x88,0x1d,0x25,0xff,0x9d,0x3c,0x2d,0xff,0xe0,0xb6,0x48,0xfd,
    0x28,0x26,0x19,0xe4,0x09,0x1a,0x31,0xe7,0x19,0x2b,0x3d,0xd9,0x13,0x22,0x34,0xf0,0x12,0x22,0x34,0xed,0x11,0x21,0x33,0xf1,0x17,0x28,0x3b,0xdc,0x0c,0x1f,0x37,0xe4,
    0x3b,0x42,0x3f,0xdc,0x87,0x72,0x3e,0xfe,0x18,0x28,0x42,0xff,0x22,0x2f,0x41,0xff,0x1f,0x2c,0x40,0xeb,0x1e,0x2a,0x3d,0xfe,0x1e,0x2b,0x3e,0xff,0x1e,0x2a,0x3c,0xff,
    0x20,0x2b,0x3c,0xff,0x0f,0x1e,0x3a,0xff,0x69,0x5f,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x13,0x20,0x36,0xff,0x1b,0x26,0x37,0xff,0x19,0x24,0x35,0xff,0x19,0x23,0x34,0xff,
    0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xfe,0x1b,0x26,0x35,0xfe,0x11,0x1f,0x36,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xfe,0x20,0x2b,0x3a,0xfe,
    0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xfe,0x1e,0x2b,0x3d,0xfd,0x20,0x2c,0x3f,0xe5,0x22,0x2e,0x40,0xfe,0x12,0x24,0x41,0xfd,0x6d,0x60,0x3f,0xff,0x68,0x60,0x41,0xdf,
    0x05,0x1a,0x37,0xe5,0x18,0x2a,0x3b,0xd9,0x12,0x22,0x34,0xf0,0x12,0x22,0x34,0xee,0x11,0x21,0x33,0xf2,0x14,0x27,0x3a,0xdd,0x18,0x29,0x39,0xe4,0x00,0x15,0x33,0xf0,
    0x68,0x5b,0x33,0xf4,0xbd,0x9e,0x4a,0xfe,0x14,0x33,0x5d,0xff,0x1f,0x3b,0x5c,0xff,0x1f,0x3a,0x5b,0xff,0x1c,0x3a,0x5e,0xff,0x27,0x3c,0x53,0xff,0x34,0x35,0x2f,0xff,
    0x40,0x34,0x28,0xff,0x7b,0x29,0x28,0xff,0x92,0x21,0x26,0xff,0x8d,0x22,0x26,0xff,0x8f,0x23,0x26,0xff,0x87,0x19,0x24,0xfe,0xe0,0xa2,0x47,0xff,0x6f,0x5e,0x24,0xeb,
    0x00,0x0a,0x24,0xe8,0x19,0x2a,0x3b,0xe8,0x14,0x27,0x3a,0xdb,0x11,0x21,0x33,0xf2,0x12,0x22,0x34,0xed,0x11,0x21,0x33,0xf1,0x18,0x2a,0x3b,0xd9,0x06,0x1b,0x37,0xe6,
    0x5e,0x59,0x41,0xde,0x75,0x65,0x3f,0xff,0x12,0x24,0x41,0xfd,0x23,0x2f,0x40,0xfe,0x20,0x2c,0x3e,0xe7,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3d,0xfe,0x1d,0x29,0x3b,0xfe,
    0x20,0x2b,0x3b,0xfe,0x0f,0x1e,0x39,0xfe,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xfe,0x1b,0x26,0x35,0xfe,0x19,0x24,0x34,0xfe,0x19,0x23,0x33,0xfe,
    0x19,0x23,0x33,0xff,0x19,0x24,0x34,0xff,0x1b,0x26,0x35,0xff,0x11,0x1f,0x36,0xff,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xff,0x20,0x2b,0x3a,0xff,
    0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2b,0x3d,0xfe,0x20,0x2c,0x3f,0xe6,0x21,0x2e,0x3f,0xff,0x17,0x27,0x40,0xfe,0x4a,0x49,0x40,0xff,0x89,0x75,0x40,0xea,
    0x09,0x22,0x41,0xcf,0x1d,0x30,0x44,0xc6,0x16,0x2a,0x3e,0xd4,0x16,0x29,0x3c,0xd7,0x16,0x29,0x3b,0xd9,0x1b,0x2f,0x43,0xcd,0x17,0x2c,0x41,0xca,0x0f,0x21,0x34,0xd7,
    0x3d,0x50,0x6b,0xea,0xe1,0xbf,0x6a,0xff,0x76,0x71,0x51,0xff,0x0d,0x30,0x5e,0xff,0x23,0x3d,0x5c,0xff,0x20,0x3b,0x5c,0xff,0x13,0x32,0x5c,0xff,0x5d,0x69,0x5d,0xff,
    0xbf,0x65,0x35,0xff,0x87,0x18,0x24,0xff,0x8f,0x24,0x27,0xff,0x90,0x26,0x27,0xff,0x85,0x15,0x23,0xff,0xbe,0x6a,0x39,0xff,0xba,0x9b,0x3a,0xf8,0x1b,0x22,0x30,0xdb,
    0x13,0x26,0x3a,0xd9,0x16,0x29,0x3e,0xcc,0x1c,0x30,0x43,0xcc,0x16,0x29,0x3b,0xd9,0x16,0x29,0x3c,0xd7,0x16,0x29,0x3d,0xd6,0x1d,0x30,0x44,0xc6,0x08,0x21,0x41,0xcf,
    0x83,0x71,0x40,0xe7,0x52,0x4f,0x40,0xff,0x15,0x26,0x40,0xfd,0x22,0x2e,0x40,0xff,0x1f,0x2b,0x3e,0xe8,0x1e,0x2a,0x3d,0xfa,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3b,0xff,
    0x20,0x2b,0x3a,0xff,0x0f,0x1e,0x38,0xff,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xff,0x1b,0x26,0x35,0xff,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xff,
    0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xfe,0x1b,0x26,0x35,0xfe,0x11,0x1f,0x36,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xfe,0x1f,0x2a,0x3a,0xfe,
    0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xfe,0x1e,0x2a,0x3d,0xfd,0x1f,0x2c,0x3f,0xe5,0x20,0x2c,0x3f,0xfe,0x1f,0x2c,0x40,0xfe,0x23,0x2f,0x41,0xfe,0x95,0x7b,0x3d,0xf8,
    0x22,0x32,0x3e,0xdb,0x12,0x24,0x38,0xe0,0x15,0x26,0x3a,0xe0,0x12,0x22,0x34,0xf0,0x13,0x23,0x36,0xee,0x08,0x1b,0x33,0xe7,0x16,0x28,0x39,0xd8,0x5d,0x69,0x79,0xfb,
    0xa6,0xb6,0xcb,0xff,0x7d,0x7d,0x74,0xee,0xd2,0xa8,0x3e,0xfb,0x34,0x49,0x5d,0xff,0x0f,0x30,0x5d,0xff,0x25,0x3f,0x5c,0xff,0x12,0x31,0x5c,0xff,0x56,0x63,0x59,0xff,
    0xb5,0x5f,0x33,0xff,0x86,0x17,0x24,0xff,0x91,0x28,0x28,0xff,0x87,0x17,0x23,0xff,0x96,0x31,0x2a,0xfe,0xe2,0xb3,0x48,0xfe,0x34,0x2e,0x1a,0xe3,0x82,0x91,0xaa,0xfa,
    0x7c,0x8a,0x98,0xfd,0x13,0x25,0x37,0xd9,0x07,0x1a,0x33,0xe5,0x13,0x24,0x37,0xef,0x12,0x22,0x34,0xf0,0x14,0x26,0x39,0xe1,0x13,0x25,0x39,0xdf,0x1b,0x2c,0x3d,0xdc,
    0x96,0x7c,0x3e,0xf5,0x29,0x33,0x41,0xfe,0x1e,0x2b,0x40,0xfd,0x20,0x2d,0x40,0xfe,0x20,0x2c,0x3e,0xe7,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3c,0xfe,0x1d,0x29,0x3b,0xfe,
    0x1f,0x2a,0x3a,0xfe,0x0e,0x1e,0x38,0xfe,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x35,0xfe,0x1b,0x25,0x35,0xfe,0x19,0x24,0x34,0xfe,0x19,0x23,0x33,0xfe,
    0x19,0x23,0x34,0xff,0x19,0x24,0x35,0xff,0x1b,0x26,0x36,0xff,0x11,0x1f,0x37,0xff,0x76,0x5f,0x2d,0xff,0x72,0x65,0x3d,0xff,0x0e,0x1e,0x39,0xff,0x1f,0x2a,0x3b,0xff,
    0x1d,0x29,0x3c,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3e,0xe9,0x20,0x2c,0x40,0xff,0x23,0x2f,0x41,0xff,0x13,0x25,0x42,0xff,0x76,0x66,0x40,0xff,
    0x66,0x5e,0x40,0xe0,0x04,0x1b,0x38,0xe2,0x19,0x2b,0x3d,0xd9,0x11,0x21,0x35,0xf1,0x12,0x20,0x2d,0xed,0x3d,0x41,0x3d,0xf2,0x76,0x87,0x9d,0xf9,0xa6,0xb3,0xc3,0xfe,
    0x4e,0x54,0x5a,0xe2,0x00,0x02,0x15,0xda,0x76,0x68,0x3b,0xf5,0xdc,0xb5,0x50,0xff,0x3c,0x4d,0x5a,0xff,0x0f,0x30,0x5d,0xff,0x15,0x33,0x5c,0xff,0x58,0x65,0x5a,0xff,
    0xb7,0x61,0x33,0xff,0x88,0x19,0x24,0xff,0x87,0x17,0x23,0xff,0x98,0x37,0x2b,0xfe,0xf0,0xb6,0x4c,0xff,0x78,0x65,0x2c,0xed,0x25,0x22,0x1b,0xe6,0x6c,0x68,0x55,0xef,
    0x90,0x9f,0xb4,0xfc,0x8f,0x9f,0xb4,0xf9,0x3e,0x43,0x3f,0xf2,0x0f,0x1d,0x29,0xed,0x12,0x22,0x35,0xf2,0x19,0x2a,0x3d,0xd9,0x06,0x1c,0x38,0xe3,0x5a,0x57,0x41,0xde,
    0x7e,0x6c,0x3f,0xff,0x13,0x25,0x42,0xff,0x23,0x2f,0x41,0xff,0x20,0x2d,0x40,0xff,0x1f,0x2b,0x3e,0xeb,0x1e,0x2a,0x3d,0xfe,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3c,0xff,
    0x1f,0x2a,0x3b,0xff,0x0e,0x1e,0x39,0xff,0x69,0x5e,0x3e,0xff,0x7f,0x65,0x2e,0xff,0x12,0x20,0x36,0xff,0x1b,0x25,0x36,0xff,0x19,0x24,0x35,0xff,0x19,0x23,0x34,0xff,
    0x18,0x23,0x33,0xee,0x19,0x24,0x34,0xee,0x1b,0x25,0x35,0xee,0x11,0x1f,0x35,0xed,0x77,0x60,0x2c,0xfc,0x75,0x66,0x3d,0xf6,0x0e,0x1e,0x39,0xec,0x1f,0x2a,0x3a,0xee,
    0x1c,0x29,0x3c,0xee,0x1e,0x2a,0x3c,0xee,0x1e,0x2b,0x3c,0xed,0x1e,0x2d,0x3e,0xd7,0x1f,0x2d,0x3f,0xee,0x21,0x2d,0x3f,0xee,0x1a,0x29,0x41,0xed,0x36,0x3c,0x41,0xed,
    0x9e,0x83,0x3e,0xef,0x13,0x27,0x3f,0xdc,0x16,0x27,0x3b,0xdc,0x0a,0x1b,0x2f,0xe1,0x3b,0x47,0x56,0xf6,0xe7,0xc5,0x6c,0xff,0xac,0xa7,0x92,0xfb,0x32,0x38,0x3e,0xde,
    0x1d,0x20,0x1c,0xe2,0x15,0x26,0x39,0xf1,0x08,0x1a,0x33,0xee,0x7e,0x6a,0x34,0xf0,0xe7,0xb9,0x48,0xfe,0x78,0x74,0x57,0xff,0x03,0x27,0x5d,0xff,0x53,0x63,0x5a,0xff,
    0xb7,0x5e,0x32,0xff,0x7d,0x0a,0x20,0xff,0xb6,0x63,0x37,0xff,0xeb,0xbd,0x4c,0xff,0x82,0x6a,0x2a,0xef,0x05,0x0c,0x19,0xe2,0x12,0x23,0x36,0xf0,0x5c,0x4f,0x2b,0xf3,
    0x57,0x52,0x40,0xea,0x98,0x95,0x82,0xf9,0xf2,0xcf,0x75,0xff,0x47,0x55,0x62,0xf6,0x03,0x15,0x29,0xe3,0x18,0x29,0x3c,0xdb,0x0d,0x23,0x3e,0xdd,0x9c,0x81,0x3f,0xed,
    0x3f,0x42,0x41,0xee,0x19,0x28,0x41,0xed,0x21,0x2e,0x3f,0xed,0x20,0x2b,0x3f,0xee,0x1f,0x2c,0x3f,0xd9,0x1e,0x2b,0x3e,0xe9,0x1e,0x2a,0x3d,0xee,0x1c,0x29,0x3c,0xee,
    0x1f,0x2a,0x3a,0xee,0x0e,0x1e,0x39,0xec,0x6c,0x60,0x3d,0xf5,0x80,0x65,0x2d,0xfd,0x12,0x1f,0x35,0xed,0x1b,0x25,0x35,0xee,0x19,0x24,0x34,0xee,0x18,0x23,0x33,0xee,
    0x18,0x23,0x32,0xf2,0x19,0x23,0x33,0xf2,0x1b,0x25,0x34,0xf2,0x10,0x1e,0x35,0xf1,0x76,0x5f,0x2d,0xfd,0x74,0x65,0x3d,0xf8,0x0d,0x1c,0x38,0xf1,0x1f,0x2a,0x39,0xf2,
    0x1d,0x29,0x39,0xf2,0x1d,0x29,0x3b,0xf2,0x1e,0x2a,0x3c,0xf1,0x1f,0x2c,0x3e,0xdb,0x1f,0x2c,0x3e,0xf2,0x1f,0x2c,0x3f,0xf2,0x23,0x2f,0x40,0xf2,0x11,0x23,0x41,0xf1,
    0x79,0x68,0x3f,0xfd,0x70,0x64,0x3c,0xe2,0x02,0x18,0x36,0xdd,0x53,0x61,0x6f,0xed,0xa1,0xb1,0xc7,0xff,0x8a,0x8b,0x82,0xf0,0x61,0x4b,0x14,0xde,0x3a,0x3c,0x32,0xdf,
    0x17,0x28,0x3a,0xf0,0x12,0x22,0x34,0xea,0x14,0x24,0x34,0xef,0x00,0x17,0x38,0xd7,0x43,0x41,0x2f,0xe5,0xdd,0xaf,0x40,0xfa,0xa6,0x91,0x54,0xff,0x60,0x69,0x58,0xff,
    0xb4,0x62,0x34,0xfe,0xcc,0x83,0x40,0xff,0xd8,0xb6,0x46,0xfc,0x49,0x3c,0x1e,0xe2,0x00,0x08,0x1f,0xd9,0x14,0x24,0x35,0xee,0x12,0x22,0x36,0xeb,0x0a,0x1e,0x35,0xee,
    0x50,0x4d,0x38,0xe7,0x72,0x5f,0x29,0xe9,0x73,0x77,0x71,0xf0,0xa7,0xb6,0xcb,0xff,0x6c,0x7a,0x89,0xec,0x00,0x14,0x31,0xde,0x64,0x5c,0x3c,0xdf,0x83,0x6e,0x3f,0xfd,
    0x11,0x25,0x42,0xf1,0x22,0x2f,0x40,0xf2,0x1f,0x2c,0x3f,0xf1,0x1f,0x2c,0x3f,0xf2,0x1f,0x2c,0x3e,0xdc,0x1e,0x29,0x3c,0xed,0x1d,0x2a,0x3c,0xf2,0x1d,0x29,0x3b,0xf2,
    0x1f,0x2a,0x39,0xf2,0x0d,0x1d,0x38,0xf1,0x6b,0x60,0x3d,0xf7,0x80,0x65,0x2d,0xfd,0x11,0x1e,0x34,0xf1,0x1a,0x25,0x35,0xf2,0x19,0x23,0x33,0xf2,0x18,0x23,0x32,0xf2,
    0x18,0x23,0x32,0xff,0x19,0x23,0x33,0xff,0x1b,0x25,0x34,0xff,0x11,0x1e,0x36,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3d,0xff,0x0e,0x1d,0x38,0xff,0x1f,0x2a,0x39,0xff,
    0x1d,0x28,0x3b,0xff,0x1d,0x29,0x3c,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3e,0xe9,0x1f,0x2c,0x3f,0xff,0x1f,0x2c,0x40,0xff,0x21,0x2d,0x41,0xff,0x1f,0x2d,0x41,0xff,
    0x23,0x2e,0x3f,0xff,0x84,0x73,0x46,0xfa,0x71,0x7e,0x8d,0xf4,0xad,0xb9,0xc8,0xff,0x59,0x63,0x6e,0xe6,0x1b,0x1b,0x16,0xdb,0x43,0x45,0x3b,0xe3,0x1b,0x31,0x4a,0xc3,
    0x15,0x27,0x3d,0xd3,0x17,0x29,0x3d,0xd8,0x16,0x28,0x3b,0xda,0x1d,0x30,0x43,0xcd,0x0a,0x23,0x42,0xcb,0x18,0x23,0x30,0xde,0xa9,0x89,0x38,0xf5,0xe8,0xbc,0x4c,0xff,
    0xef,0xbf,0x4e,0xff,0xae,0x8f,0x38,0xf3,0x18,0x16,0x14,0xe4,0x04,0x17,0x31,0xcd,0x1f,0x35,0x47,0xca,0x16,0x28,0x3b,0xda,0x16,0x29,0x3c,0xd7,0x17,0x29,0x3e,0xd5,
    0x13,0x2b,0x47,0xc1,0x41,0x45,0x3d,0xe5,0x27,0x2d,0x2e,0xdb,0x41,0x4d,0x5b,0xe9,0xa6,0xb1,0xbf,0xff,0x88,0x96,0xa7,0xf4,0x89,0x77,0x48,0xf9,0x27,0x30,0x3d,0xff,
    0x1e,0x2c,0x42,0xff,0x21,0x2e,0x41,0xff,0x1f,0x2d,0x3f,0xff,0x1f,0x2c,0x3f,0xff,0x1e,0x2b,0x3d,0xeb,0x1d,0x29,0x3c,0xfd,0x1d,0x29,0x3c,0xff,0x1d,0x29,0x3b,0xff,
    0x1f,0x2a,0x3a,0xff,0x0e,0x1d,0x38,0xff,0x69,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x12,0x1f,0x34,0xff,0x1a,0x25,0x35,0xff,0x19,0x23,0x33,0xff,0x18,0x23,0x32,0xff,
    0x18,0x22,0x32,0xfe,0x19,0x23,0x33,0xfe,0x1a,0x25,0x34,0xff,0x10,0x1e,0x35,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1d,0x37,0xfe,0x1f,0x29,0x39,0xff,
    0x1c,0x28,0x3a,0xfe,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xfe,0x1f,0x2b,0x3c,0xe6,0x1f,0x2b,0x3e,0xfe,0x1f,0x2c,0x3e,0xfe,0x22,0x2d,0x3f,0xff,0x17,0x27,0x43,0xff,
    0x6b,0x62,0x44,0xff,0xb2,0xa5,0x7d,0xff,0x9a,0xa9,0xbe,0xfd,0x2f,0x39,0x48,0xdd,0x10,0x15,0x16,0xd5,0x3b,0x3f,0x3b,0xec,0x10,0x21,0x34,0xf5,0x16,0x25,0x37,0xe6,
    0x1a,0x2b,0x3b,0xdb,0x14,0x23,0x33,0xf4,0x15,0x23,0x33,0xf1,0x15,0x25,0x36,0xe9,0x1c,0x2b,0x3a,0xdd,0x11,0x21,0x34,0xf3,0x02,0x13,0x2e,0xea,0x78,0x65,0x33,0xf2,
    0x79,0x62,0x27,0xec,0x02,0x07,0x17,0xe0,0x0f,0x1e,0x30,0xf0,0x1d,0x2d,0x3d,0xe0,0x16,0x25,0x36,0xe7,0x15,0x23,0x33,0xf1,0x14,0x23,0x33,0xf4,0x19,0x29,0x3a,0xdd,
    0x17,0x27,0x37,0xe4,0x0f,0x1f,0x32,0xf4,0x38,0x3c,0x38,0xef,0x1c,0x26,0x2e,0xd8,0x24,0x32,0x43,0xdf,0x8b,0x99,0xae,0xfc,0xc2,0xb4,0x8b,0xff,0x6e,0x66,0x49,0xff,
    0x18,0x28,0x43,0xff,0x22,0x2d,0x3f,0xfe,0x1f,0x2c,0x3e,0xfe,0x1f,0x2b,0x3e,0xfe,0x1e,0x2a,0x3d,0xe8,0x1d,0x29,0x3c,0xfa,0x1d,0x29,0x3b,0xfe,0x1c,0x28,0x3a,0xfe,
    0x1f,0x29,0x39,0xff,0x0e,0x1d,0x37,0xfe,0x68,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x12,0x1f,0x34,0xfe,0x1a,0x25,0x34,0xff,0x19,0x23,0x33,0xfe,0x18,0x22,0x32,0xfe,
    0x18,0x22,0x32,0xff,0x18,0x23,0x33,0xff,0x1a,0x24,0x34,0xff,0x10,0x1e,0x34,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1d,0x37,0xff,0x1e,0x29,0x38,0xff,
    0x1c,0x28,0x39,0xff,0x1d,0x29,0x3a,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x2b,0x3c,0xe6,0x1e,0x2b,0x3d,0xff,0x1f,0x2b,0x3e,0xff,0x21,0x2d,0x3f,0xff,0x17,0x25,0x3b,0xff,
    0x7a,0x7f,0x80,0xfc,0xdd,0xbc,0x67,0xf8,0x37,0x35,0x2a,0xe0,0x53,0x46,0x25,0xe3,0x21,0x33,0x44,0xdd,0x01,0x1b,0x3c,0xd2,0x04,0x1a,0x35,0xe4,0x03,0x18,0x31,0xf1,
    0x05,0x1e,0x3a,0xd7,0x04,0x1b,0x37,0xe1,0x03,0x18,0x32,0xef,0x03,0x19,0x33,0xed,0x05,0x1f,0x3b,0xd5,0x06,0x1c,0x32,0xec,0x00,0x13,0x34,0xed,0x38,0x39,0x2f,0xf2,
    0x3f,0x3d,0x2b,0xed,0x00,0x11,0x33,0xec,0x07,0x1c,0x34,0xee,0x05,0x1f,0x3a,0xd5,0x03,0x19,0x33,0xec,0x03,0x18,0x32,0xee,0x04,0x1a,0x35,0xe3,0x05,0x1e,0x3b,0xd6,
    0x03,0x18,0x31,0xf1,0x04,0x1a,0x35,0xe6,0x02,0x1d,0x3c,0xd2,0x16,0x2b,0x40,0xdb,0x72,0x62,0x35,0xea,0x58,0x4e,0x36,0xec,0xca,0xad,0x5e,0xf9,0x7e,0x82,0x7d,0xf1,
    0x14,0x22,0x35,0xf6,0x22,0x2e,0x41,0xff,0x1f,0x2b,0x3d,0xfe,0x1f,0x2b,0x3d,0xff,0x1d,0x2a,0x3c,0xe8,0x1d,0x29,0x3b,0xfa,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x39,0xff,
    0x1e,0x29,0x39,0xff,0x0d,0x1d,0x36,0xff,0x68,0x5e,0x3d,0xff,0x7f,0x65,0x2d,0xff,0x11,0x1e,0x34,0xff,0x1a,0x24,0x34,0xff,0x18,0x23,0x33,0xff,0x18,0x22,0x32,0xff,
    0x18,0x22,0x31,0xfe,0x18,0x23,0x32,0xfe,0x1a,0x24,0x33,0xfe,0x10,0x1e,0x34,0xfe,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1c,0x36,0xfe,0x1e,0x29,0x38,0xfe,
    0x1c,0x27,0x39,0xfe,0x1c,0x28,0x3a,0xfe,0x1d,0x29,0x3a,0xfd,0x1e,0x2a,0x3c,0xe5,0x1e,0x2a,0x3d,0xfe,0x1e,0x2b,0x3d,0xfe,0x1f,0x2c,0x3e,0xfe,0x1e,0x2a,0x3d,0xfe,
    0x25,0x34,0x47,0xf9,0x21,0x2b,0x30,0xde,0x10,0x22,0x37,0xe5,0x94,0x80,0x4a,0xff,0xab,0x8a,0x45,0xee,0x70,0x62,0x46,0xe8,0x79,0x69,0x44,0xe6,0x6e,0x5e,0x3e,0xf7,
    0x71,0x61,0x40,0xf3,0x78,0x67,0x44,0xe7,0x6f,0x60,0x3e,0xf7,0x6d,0x5c,0x3d,0xf7,0x75,0x64,0x43,0xeb,0x74,0x64,0x41,0xf1,0x65,0x57,0x3c,0xf6,0x95,0x79,0x40,0xf9,
    0xa1,0x84,0x45,0xfb,0x66,0x57,0x3d,0xf5,0x73,0x64,0x41,0xf2,0x75,0x65,0x43,0xea,0x6d,0x5b,0x3d,0xf7,0x6f,0x61,0x40,0xf7,0x78,0x67,0x44,0xe7,0x71,0x61,0x40,0xf2,
    0x6e,0x5e,0x3e,0xf7,0x79,0x68,0x44,0xe7,0x70,0x62,0x46,0xe8,0xa5,0x86,0x45,0xed,0x9a,0x82,0x47,0xff,0x18,0x2b,0x42,0xeb,0x27,0x34,0x3f,0xe9,0x15,0x22,0x30,0xe8,
    0x1e,0x2a,0x3c,0xfc,0x1f,0x2c,0x3f,0xfe,0x1e,0x2b,0x3d,0xfd,0x1e,0x2b,0x3d,0xfe,0x1d,0x29,0x3c,0xe7,0x1c,0x28,0x3b,0xf9,0x1d,0x28,0x3a,0xfe,0x1c,0x27,0x39,0xfe,
    0x1e,0x29,0x38,0xfe,0x0d,0x1c,0x36,0xfe,0x68,0x5d,0x3c,0xff,0x7e,0x65,0x2d,0xff,0x11,0x1e,0x33,0xfe,0x1a,0x24,0x33,0xfe,0x18,0x23,0x32,0xfe,0x18,0x22,0x31,0xfe,
    0x17,0x22,0x32,0xff,0x18,0x22,0x33,0xff,0x1a,0x24,0x34,0xff,0x10,0x1d,0x34,0xff,0x76,0x5f,0x2d,0xff,0x72,0x64,0x3c,0xff,0x0d,0x1c,0x37,0xff,0x1e,0x29,0x38,0xff,
    0x1c,0x27,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x28,0x3b,0xff,0x1d,0x29,0x3c,0xe9,0x1e,0x2b,0x3d,0xff,0x1e,0x2b,0x3d,0xff,0x20,0x2b,0x3e,0xff,0x1c,0x2e,0x42,0xff,
    0x4e,0x2c,0x2e,0xff,0x63,0x1f,0x21,0xfe,0x63,0x2a,0x29,0xfb,0xac,0x69,0x3b,0xfe,0xa9,0x34,0x29,0xff,0xaa,0x37,0x29,0xff,0xaa,0x37,0x2a,0xff,0xaa,0x37,0x2a,0xff,
    0xaa,0x37,0x2a,0xff,0xaa,0x37,0x2a,0xff,0xaa,0x36,0x2a,0xff,0xb0,0x41,0x2f,0xff,0xad,0x3b,0x2c,0xff,0xa7,0x31,0x27,0xff,0xb4,0x48,0x32,0xff,0xa4,0x31,0x28,0xff,
    0xa6,0x34,0x2a,0xff,0xb2,0x43,0x2f,0xff,0xa8,0x34,0x28,0xff,0xac,0x39,0x2b,0xff,0xb1,0x43,0x30,0xff,0xa8,0x31,0x27,0xff,0xaa,0x38,0x2a,0xff,0xaa,0x37,0x2a,0xff,
    0xaa,0x37,0x2a,0xff,0xaa,0x37,0x2a,0xff,0xaa,0x38,0x2a,0xff,0xa8,0x31,0x28,0xff,0xaf,0x69,0x3b,0xfe,0x65,0x2d,0x29,0xfb,0x62,0x1e,0x22,0xfe,0x54,0x2e,0x2f,0xff,
    0x1d,0x2f,0x42,0xff,0x20,0x2b,0x3e,0xff,0x1e,0x2b,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1d,0x29,0x3b,0xeb,0x1c,0x29,0x3a,0xfd,0x1c,0x28,0x3a,0xff,0x1c,0x27,0x39,0xff,
    0x1e,0x29,0x39,0xff,0x0d,0x1c,0x36,0xff,0x68,0x5d,0x3c,0xff,0x7e,0x65,0x2d,0xff,0x11,0x1e,0x34,0xff,0x1a,0x24,0x34,0xff,0x18,0x22,0x33,0xff,0x17,0x22,0x32,0xff,
    0x17,0x21,0x32,0xea,0x19,0x22,0x32,0xea,0x1a,0x25,0x33,0xea,0x0f,0x1d,0x34,0xe9,0x77,0x60,0x2c,0xfb,0x76,0x66,0x3c,0xf4,0x0c,0x1b,0x35,0xe8,0x1e,0x29,0x37,0xea,
    0x1b,0x27,0x38,0xea,0x1c,0x28,0x39,0xea,0x1c,0x28,0x3a,0xe9,0x1e,0x2a,0x3c,0xd4,0x1d,0x2a,0x3d,0xea,0x1e,0x2a,0x3d,0xea,0x20,0x2b,0x3d,0xea,0x1a,0x2b,0x40,0xe9,
    0x3f,0x2e,0x35,0xee,0x73,0x16,0x19,0xff,0x71,0x1d,0x1c,0xff,0xb3,0x62,0x36,0xff,0x8f,0x18,0x22,0xff,0x8f,0x1c,0x23,0xfe,0x8f,0x1b,0x23,0xfe,0x8f,0x1b,0x23,0xff,
    0x8f,0x1b,0x23,0xff,0x90,0x1c,0x23,0xfe,0x8b,0x17,0x21,0xfe,0xc3,0x93,0x59,0xfa,0x9a,0x48,0x36,0xfa,0xb1,0x5a,0x40,0xfe,0xb7,0x8b,0x55,0xf8,0xb2,0x62,0x43,0xfe,
    0x98,0x39,0x2f,0xfc,0xc6,0x9f,0x5f,0xf9,0x8c,0x1e,0x23,0xfd,0xb6,0x76,0x4c,0xfb,0xb6,0x83,0x50,0xf9,0xa1,0x42,0x35,0xfe,0x8b,0x13,0x1f,0xfe,0x90,0x1d,0x23,0xff,
    0x8f,0x1b,0x23,0xff,0x8f,0x1b,0x23,0xfe,0x8f,0x1c,0x23,0xfe,0x8d,0x15,0x22,0xfe,0xb4,0x60,0x35,0xff,0x75,0x22,0x1e,0xff,0x73,0x14,0x18,0xff,0x44,0x2c,0x33,0xef,
    0x19,0x2b,0x40,0xe9,0x20,0x2b,0x3d,0xea,0x1e,0x2a,0x3d,0xe9,0x1e,0x2a,0x3d,0xea,0x1d,0x2a,0x3b,0xd6,0x1c,0x29,0x3a,0xe6,0x1c,0x28,0x39,0xea,0x1b,0x28,0x38,0xea,
    0x1e,0x29,0x38,0xea,0x0c,0x1b,0x35,0xe9,0x6c,0x60,0x3c,0xf3,0x7f,0x66,0x2d,0xfc,0x10,0x1d,0x33,0xe9,0x19,0x25,0x34,0xea,0x19,0x22,0x32,0xea,0x17,0x21,0x32,0xea,
    0x16,0x21,0x30,0xf6,0x17,0x22,0x31,0xf6,0x18,0x23,0x32,0xf6,0x0e,0x1d,0x32,0xf6,0x76,0x5f,0x2c,0xfd,0x73,0x63,0x3b,0xfa,0x0b,0x1b,0x35,0xf5,0x1d,0x28,0x36,0xf6,
    0x1a,0x26,0x37,0xf6,0x1b,0x27,0x37,0xf6,0x1c,0x27,0x39,0xf5,0x1c,0x29,0x3b,0xde,0x1d,0x29,0x3b,0xf6,0x1e,0x29,0x3c,0xf6,0x1f,0x2a,0x3c,0xf6,0x16,0x2b,0x3f,0xf6,
    0x33,0x2f,0x39,0xf8,0x6d,0x1a,0x1d,0xff,0x6d,0x20,0x1f,0xfe,0xaf,0x62,0x37,0xff,0x90,0x19,0x22,0xff,0x90,0x1e,0x23,0xff,0x90,0x1d,0x23,0xff,0x90,0x1d,0x23,0xff,
    0x90,0x1d,0x23,0xff,0x92,0x20,0x25,0xff,0x87,0x0b,0x1c,0xff,0xc4,0x82,0x52,0xfe,0x9b,0x53,0x3a,0xf9,0xaf,0x58,0x3f,0xff,0xb9,0x87,0x52,0xf9,0xc8,0xa2,0x5f,0xfa,
    0x8c,0x22,0x24,0xfd,0xca,0x9d,0x5d,0xfb,0x98,0x38,0x2f,0xfd,0xc6,0x99,0x5c,0xfb,0xb7,0x73,0x4a,0xfc,0xb3,0x7c,0x4e,0xf9,0x86,0x0b,0x1b,0xff,0x92,0x20,0x25,0xff,
    0x90,0x1d,0x23,0xff,0x90,0x1d,0x23,0xff,0x90,0x1e,0x23,0xff,0x8e,0x16,0x22,0xff,0xb0,0x60,0x36,0xff,0x70,0x25,0x21,0xfe,0x6c,0x18,0x1c,0xff,0x38,0x2f,0x37,0xf8,
    0x16,0x2b,0x40,0xf6,0x1f,0x2a,0x3c,0xf6,0x1e,0x29,0x3c,0xf5,0x1d,0x29,0x3b,0xf6,0x1c,0x28,0x3b,0xe0,0x1c,0x28,0x39,0xf1,0x1b,0x27,0x39,0xf6,0x1a,0x26,0x37,0xf6,
    0x1d,0x28,0x36,0xf6,0x0b,0x1b,0x35,0xf5,0x6a,0x5d,0x3c,0xfa,0x7e,0x65,0x2d,0xfe,0x0f,0x1d,0x32,0xf6,0x18,0x23,0x32,0xf6,0x17,0x22,0x31,0xf6,0x16,0x21,0x30,0xf6,
    0x17,0x21,0x30,0xff,0x17,0x21,0x31,0xff,0x19,0x23,0x32,0xff,0x0f,0x1c,0x32,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0c,0x1b,0x35,0xff,0x1d,0x27,0x36,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x27,0x38,0xff,0x1c,0x27,0x39,0xff,0x1c,0x28,0x3a,0xe8,0x1d,0x29,0x3b,0xff,0x1e,0x29,0x3b,0xff,0x1b,0x2a,0x3d,0xff,0x32,0x2c,0x37,0xff,
    0x6f,0x1d,0x1d,0xff,0x72,0x14,0x18,0xff,0x72,0x1b,0x1b,0xff,0xbd,0x6b,0x37,0xff,0xa8,0x30,0x27,0xff,0xa6,0x31,0x27,0xff,0xa6,0x30,0x27,0xff,0xa6,0x30,0x27,0xff,
    0xa6,0x31,0x27,0xff,0xa7,0x32,0x28,0xff,0xa2,0x27,0x23,0xff,0xd4,0x96,0x57,0xfc,0xb2,0x72,0x44,0xf7,0xa7,0x36,0x2a,0xfe,0xbb,0x7b,0x49,0xf8,0xac,0x7a,0x46,0xf4,
    0xa7,0x3c,0x2d,0xfe,0xd6,0xb2,0x62,0xf8,0xa1,0x3d,0x2c,0xfb,0xd1,0x8c,0x51,0xfc,0xc3,0x8f,0x52,0xf8,0xa5,0x5a,0x37,0xf7,0xa4,0x28,0x24,0xff,0xa6,0x32,0x28,0xff,
    0xa6,0x30,0x27,0xff,0xa6,0x30,0x27,0xff,0xa6,0x31,0x27,0xff,0xa6,0x2d,0x27,0xff,0xbf,0x6c,0x37,0xff,0x76,0x20,0x1d,0xff,0x70,0x13,0x18,0xff,0x71,0x1c,0x1c,0xff,
    0x36,0x2c,0x36,0xff,0x1b,0x2a,0x3d,0xff,0x1e,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xff,0x1c,0x28,0x39,0xea,0x1b,0x27,0x38,0xfc,0x1b,0x27,0x38,0xff,0x1b,0x26,0x37,0xff,
    0x1d,0x27,0x37,0xff,0x0c,0x1b,0x34,0xff,0x68,0x5d,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x10,0x1d,0x32,0xff,0x19,0x23,0x32,0xff,0x17,0x21,0x31,0xff,0x17,0x21,0x30,0xff,
    0x16,0x20,0x2f,0xff,0x17,0x21,0x30,0xff,0x19,0x23,0x31,0xff,0x0f,0x1c,0x31,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0b,0x1a,0x34,0xff,0x1d,0x27,0x36,0xff,
    0x1a,0x25,0x36,0xff,0x1b,0x26,0x37,0xff,0x1b,0x27,0x38,0xfe,0x1c,0x27,0x39,0xe6,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x3a,0xff,0x1f,0x2c,0x3c,0xff,0x4f,0x2e,0x2e,0xff,
    0x58,0x26,0x28,0xff,0x55,0x29,0x2b,0xfd,0x53,0x23,0x28,0xf6,0x73,0x50,0x38,0xff,0x82,0x6c,0x46,0xff,0x7c,0x65,0x44,0xff,0x7d,0x67,0x45,0xff,0x7e,0x67,0x45,0xff,
    0x7e,0x67,0x45,0xfb,0x81,0x69,0x45,0xf5,0x7f,0x6a,0x47,0xff,0x72,0x6a,0x48,0xfb,0x6d,0x63,0x45,0xfb,0x7e,0x6e,0x49,0xfe,0x6b,0x66,0x48,0xfa,0x7d,0x66,0x40,0xfc,
    0x8d,0x76,0x48,0xfe,0x6a,0x67,0x47,0xfa,0x74,0x64,0x44,0xfc,0x7c,0x68,0x47,0xfe,0x69,0x65,0x45,0xf9,0x76,0x61,0x42,0xfe,0x83,0x6a,0x46,0xf7,0x7e,0x68,0x45,0xf9,
    0x7e,0x67,0x45,0xff,0x7d,0x67,0x45,0xff,0x7c,0x65,0x44,0xff,0x82,0x6b,0x46,0xff,0x76,0x54,0x3a,0xff,0x53,0x23,0x29,0xf7,0x55,0x28,0x2a,0xfc,0x57,0x26,0x29,0xff,
    0x51,0x2d,0x2d,0xff,0x21,0x2c,0x3b,0xff,0x1c,0x28,0x3a,0xfe,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x39,0xe8,0x1b,0x26,0x38,0xfa,0x1b,0x26,0x37,0xff,0x1a,0x26,0x36,0xff,
    0x1d,0x27,0x36,0xff,0x0c,0x1a,0x33,0xff,0x67,0x5c,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x10,0x1c,0x31,0xff,0x18,0x22,0x31,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,
    0x16,0x20,0x2f,0xff,0x17,0x21,0x30,0xff,0x18,0x22,0x31,0xff,0x0e,0x1b,0x31,0xff,0x76,0x5f,0x2c,0xff,0x71,0x63,0x3b,0xff,0x0b,0x1a,0x33,0xff,0x1c,0x26,0x35,0xff,
    0x1a,0x25,0x36,0xff,0x1b,0x26,0x37,0xff,0x1b,0x26,0x37,0xfe,0x1b,0x27,0x39,0xe6,0x1c,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x29,0x3a,0xff,0x1a,0x2a,0x3c,0xff,
    0x19,0x2c,0x3f,0xff,0x19,0x2b,0x3f,0xfa,0x1a,0x2e,0x40,0xe6,0x15,0x27,0x3e,0xff,0x12,0x24,0x3d,0xfe,0x13,0x25,0x3f,0xff,0x13,0x25,0x3f,0xff,0x13,0x26,0x40,0xff,
    0x12,0x26,0x40,0xf5,0x12,0x26,0x40,0xe8,0x14,0x27,0x41,0xff,0x16,0x26,0x40,0xff,0x18,0x28,0x41,0xff,0x15,0x26,0x41,0xff,0x13,0x24,0x41,0xff,0x2a,0x36,0x41,0xff,
    0x2b,0x35,0x40,0xff,0x13,0x23,0x42,0xff,0x18,0x29,0x42,0xff,0x14,0x27,0x41,0xff,0x18,0x27,0x41,0xff,0x16,0x29,0x42,0xff,0x12,0x25,0x40,0xed,0x13,0x26,0x40,0xf1,
    0x14,0x26,0x40,0xff,0x13,0x25,0x3f,0xfe,0x13,0x25,0x3f,0xff,0x12,0x24,0x3e,0xfe,0x15,0x26,0x3e,0xff,0x1a,0x2d,0x40,0xe9,0x18,0x2c,0x3f,0xf5,0x19,0x2c,0x3f,0xff,
    0x19,0x2a,0x3d,0xff,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x27,0x39,0xe8,0x1b,0x26,0x37,0xfa,0x1b,0x26,0x37,0xff,0x1a,0x25,0x36,0xff,
    0x1c,0x27,0x35,0xff,0x0b,0x1a,0x33,0xff,0x67,0x5c,0x3b,0xff,0x7e,0x65,0x2d,0xff,0x0f,0x1c,0x30,0xff,0x18,0x22,0x31,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,
    0x16,0x20,0x2e,0xfe,0x16,0x20,0x2f,0xfe,0x18,0x22,0x30,0xfe,0x0e,0x1b,0x30,0xfe,0x76,0x5e,0x2c,0xfe,0x71,0x62,0x3a,0xff,0x0b,0x19,0x32,0xfe,0x1c,0x26,0x34,0xfe,
    0x1a,0x25,0x35,0xfe,0x1a,0x25,0x36,0xfe,0x1b,0x26,0x36,0xfd,0x1b,0x26,0x38,0xe5,0x1c,0x27,0x38,0xfe,0x1c,0x27,0x39,0xfe,0x1c,0x28,0x39,0xfe,0x1d,0x28,0x3a,0xfe,
    0x1e,0x29,0x3a,0xfe,0x1e,0x28,0x3b,0xf9,0x1f,0x29,0x3c,0xe8,0x21,0x2c,0x3d,0xfe,0x21,0x2c,0x3d,0xfd,0x22,0x2d,0x3e,0xfe,0x22,0x2d,0x3e,0xfe,0x22,0x2e,0x3f,0xfe,
    0x23,0x2d,0x3f,0xf6,0x22,0x2e,0x40,0xea,0x23,0x2f,0x41,0xfe,0x22,0x2e,0x40,0xfd,0x22,0x2e,0x40,0xfe,0x23,0x2f,0x40,0xfe,0x20,0x2d,0x41,0xfe,0x2f,0x36,0x3f,0xfd,
    0x31,0x38,0x3f,0xfc,0x20,0x2d,0x41,0xfe,0x23,0x2f,0x40,0xfe,0x23,0x2f,0x40,0xfe,0x22,0x2e,0x40,0xfd,0x23,0x2f,0x40,0xfe,0x23,0x2e,0x40,0xee,0x22,0x2e,0x3f,0xf2,
    0x23,0x2e,0x3f,0xfe,0x22,0x2d,0x3e,0xfd,0x22,0x2d,0x3e,0xfe,0x21,0x2c,0x3d,0xfd,0x21,0x2c,0x3d,0xfe,0x1f,0x2a,0x3b,0xea,0x1f,0x29,0x3b,0xf6,0x1e,0x29,0x3b,0xfe,
    0x1e,0x28,0x3a,0xfe,0x1c,0x28,0x3a,0xfe,0x1c,0x27,0x39,0xfd,0x1c,0x27,0x39,0xfe,0x1b,0x27,0x38,0xe7,0x1a,0x25,0x37,0xf9,0x1a,0x25,0x36,0xfe,0x1a,0x25,0x35,0xfe,
    0x1c,0x26,0x34,0xfe,0x0b,0x19,0x32,0xfe,0x67,0x5c,0x3a,0xff,0x7e,0x65,0x2d,0xfe,0x0f,0x1c,0x30,0xfe,0x18,0x22,0x30,0xfe,0x16,0x20,0x2f,0xfe,0x16,0x20,0x2e,0xfe,
    0x16,0x1f,0x2e,0xff,0x16,0x20,0x2f,0xff,0x18,0x21,0x30,0xff,0x0e,0x1b,0x30,0xff,0x6c,0x57,0x2b,0xff,0x7e,0x6b,0x3a,0xff,0x0c,0x1a,0x32,0xff,0x1c,0x26,0x34,0xff,
    0x19,0x24,0x35,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x36,0xff,0x1b,0x26,0x38,0xe8,0x1b,0x27,0x38,0xff,0x1c,0x27,0x39,0xff,0x1c,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,
    0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3a,0xfd,0x1d,0x2a,0x3b,0xea,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3d,0xff,0x1f,0x2b,0x3d,0xff,0x1f,0x2b,0x3e,0xff,0x1f,0x2c,0x3f,0xff,
    0x1e,0x2c,0x3e,0xf9,0x1f,0x2c,0x3f,0xed,0x20,0x2d,0x40,0xff,0x20,0x2c,0x40,0xff,0x20,0x2d,0x40,0xff,0x20,0x2d,0x40,0xff,0x20,0x2d,0x41,0xff,0x22,0x2e,0x3f,0xf9,
    0x22,0x2d,0x3f,0xf5,0x20,0x2d,0x41,0xff,0x20,0x2d,0x40,0xff,0x20,0x2d,0x40,0xff,0x20,0x2c,0x40,0xff,0x20,0x2d,0x40,0xff,0x1f,0x2c,0x3e,0xf1,0x1f,0x2b,0x3e,0xf5,
    0x1f,0x2c,0x3f,0xff,0x1f,0x2b,0x3e,0xff,0x1f,0x2b,0x3e,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3d,0xff,0x1d,0x29,0x3c,0xed,0x1c,0x28,0x3b,0xf9,0x1d,0x29,0x3b,0xff,
    0x1c,0x28,0x3a,0xff,0x1c,0x28,0x39,0xff,0x1c,0x27,0x38,0xff,0x1b,0x27,0x38,0xff,0x1b,0x26,0x37,0xea,0x1a,0x25,0x36,0xfd,0x1a,0x25,0x36,0xff,0x19,0x24,0x35,0xff,
    0x1c,0x26,0x34,0xff,0x0b,0x19,0x32,0xff,0x75,0x65,0x3a,0xff,0x75,0x5e,0x2c,0xff,0x0e,0x1b,0x30,0xff,0x18,0x21,0x30,0xff,0x16,0x20,0x2f,0xff,0x16,0x1f,0x2e,0xff,
    0x15,0x1f,0x2e,0xe8,0x15,0x1f,0x2f,0xe8,0x19,0x22,0x30,0xe8,0x0e,0x1b,0x33,0xe6,0x53,0x46,0x29,0xef,0x97,0x7c,0x38,0xfc,0x12,0x20,0x34,0xe7,0x1a,0x24,0x33,0xe8,
    0x19,0x24,0x34,0xe8,0x1a,0x25,0x35,0xe8,0x1a,0x25,0x36,0xe7,0x1a,0x27,0x38,0xd1,0x1b,0x26,0x38,0xe8,0x1b,0x27,0x38,0xe8,0x1c,0x27,0x39,0xe8,0x1c,0x28,0x39,0xe8,
    0x1c,0x28,0x3a,0xe8,0x1d,0x29,0x3b,0xe3,0x1e,0x2a,0x3c,0xd3,0x1d,0x2a,0x3c,0xe8,0x1d,0x29,0x3c,0xe7,0x1e,0x2a,0x3c,0xe8,0x1e,0x2a,0x3d,0xe8,0x1e,0x2b,0x3e,0xe8,
    0x1e,0x2c,0x3e,0xe0,0x1f,0x2c,0x3f,0xd5,0x1f,0x2b,0x3f,0xe8,0x1e,0x2c,0x3e,0xe7,0x1f,0x2b,0x3e,0xe8,0x20,0x2c,0x3e,0xe7,0x1f,0x2d,0x3f,0xe8,0x1f,0x2d,0x3f,0xdc,
    0x1f,0x2c,0x3f,0xd8,0x1f,0x2d,0x3f,0xe8,0x20,0x2c,0x3e,0xe7,0x1f,0x2b,0x3e,0xe8,0x20,0x2c,0x3e,0xe7,0x1f,0x2b,0x3f,0xe8,0x1f,0x2c,0x3f,0xd9,0x1f,0x2c,0x3e,0xdc,
    0x1e,0x2b,0x3e,0xe8,0x1e,0x2b,0x3d,0xe7,0x1e,0x2a,0x3c,0xe8,0x1d,0x29,0x3c,0xe7,0x1d,0x2a,0x3c,0xe8,0x1d,0x29,0x3b,0xd5,0x1d,0x28,0x3b,0xe0,0x1c,0x28,0x3a,0xe8,
    0x1c,0x27,0x39,0xe8,0x1b,0x27,0x39,0xe8,0x1b,0x27,0x38,0xe7,0x1b,0x26,0x38,0xe8,0x1b,0x27,0x37,0xd3,0x1a,0x26,0x37,0xe3,0x1a,0x25,0x35,0xe8,0x19,0x24,0x34,0xe8,
    0x1b,0x25,0x33,0xe8,0x0f,0x1d,0x34,0xe6,0x92,0x78,0x39,0xfb,0x5d,0x4d,0x29,0xed,0x0d,0x1b,0x32,0xe5,0x19,0x22,0x30,0xe8,0x17,0x1f,0x2f,0xe8,0x15,0x1f,0x2e,0xe8,
    0x15,0x1e,0x2c,0xfa,0x15,0x1f,0x2d,0xfa,0x17,0x20,0x2d,0xfa,0x12,0x1e,0x30,0xfa,0x29,0x2b,0x2b,0xe3,0xa4,0x81,0x32,0xfd,0x38,0x3b,0x38,0xfa,0x10,0x1c,0x30,0xfa,
    0x1a,0x24,0x33,0xfa,0x18,0x23,0x34,0xfa,0x19,0x24,0x35,0xf9,0x1b,0x26,0x36,0xe2,0x1a,0x25,0x36,0xfa,0x1a,0x25,0x37,0xfa,0x1b,0x26,0x37,0xfa,0x1b,0x26,0x38,0xfa,
    0x1c,0x27,0x39,0xfa,0x1c,0x27,0x39,0xf5,0x1d,0x29,0x3a,0xe4,0x1d,0x28,0x3b,0xfa,0x1d,0x28,0x3b,0xf9,0x1d,0x28,0x3b,0xfa,0x1d,0x29,0x3b,0xfa,0x1e,0x29,0x3c,0xfa,
    0x1e,0x2a,0x3d,0xf1,0x1f,0x2b,0x3c,0xe6,0x1e,0x2a,0x3e,0xfa,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3d,0xfa,0x1e,0x2b,0x3d,0xf9,0x1e,0x2b,0x3e,0xfa,0x1f,0x2b,0x3e,0xee,
    0x1f,0x2b,0x3e,0xea,0x1e,0x2b,0x3e,0xfa,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3d,0xfa,0x1e,0x2b,0x3d,0xf9,0x1e,0x2a,0x3e,0xfa,0x1e,0x2a,0x3d,0xea,0x1e,0x2b,0x3d,0xed,
    0x1e,0x2a,0x3d,0xfa,0x1d,0x29,0x3b,0xf9,0x1d,0x29,0x3b,0xfa,0x1d,0x28,0x3b,0xf9,0x1d,0x28,0x3b,0xfa,0x1c,0x29,0x3a,0xe6,0x1c,0x28,0x3a,0xf1,0x1c,0x27,0x39,0xfa,
    0x1b,0x26,0x38,0xfa,0x1b,0x26,0x37,0xfa,0x1a,0x25,0x37,0xf9,0x1a,0x25,0x37,0xfa,0x1a,0x26,0x35,0xe4,0x1a,0x24,0x35,0xf5,0x18,0x23,0x34,0xfa,0x1a,0x24,0x33,0xfa,
    0x12,0x1e,0x30,0xfa,0x2e,0x34,0x37,0xfa,0xa4,0x82,0x34,0xfe,0x31,0x30,0x2a,0xe3,0x11,0x1d,0x30,0xf9,0x17,0x20,0x2d,0xfa,0x15,0x1f,0x2d,0xfa,0x15,0x1e,0x2c,0xfa,
    0x15,0x1e,0x2c,0xff,0x15,0x1f,0x2d,0xff,0x16,0x1f,0x2e,0xff,0x17,0x20,0x2f,0xff,0x10,0x1c,0x30,0xe7,0x74,0x5c,0x29,0xfe,0x8a,0x74,0x3c,0xff,0x06,0x16,0x31,0xff,
    0x18,0x23,0x33,0xff,0x1a,0x24,0x33,0xff,0x19,0x24,0x34,0xff,0x1a,0x25,0x36,0xe7,0x1a,0x25,0x36,0xff,0x1a,0x25,0x36,0xff,0x1b,0x26,0x37,0xff,0x1b,0x26,0x37,0xff,
    0x1b,0x27,0x38,0xff,0x1b,0x27,0x37,0xfb,0x1c,0x28,0x3a,0xe9,0x1c,0x28,0x3a,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xff,0x1e,0x2a,0x3c,0xff,
    0x1d,0x29,0x3b,0xf7,0x1e,0x2a,0x3c,0xeb,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2b,0x3d,0xff,0x1e,0x2b,0x3c,0xf3,
    0x1e,0x2a,0x3c,0xef,0x1f,0x2b,0x3e,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3d,0xff,0x1e,0x2a,0x3c,0xff,0x1e,0x2a,0x3d,0xff,0x1d,0x2a,0x3c,0xef,0x1d,0x29,0x3b,0xf3,
    0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3a,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x28,0x3a,0xff,0x1c,0x28,0x39,0xeb,0x1b,0x27,0x38,0xf7,0x1b,0x27,0x38,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x26,0x37,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x35,0xe9,0x19,0x23,0x33,0xfb,0x1a,0x24,0x34,0xff,0x19,0x23,0x33,0xff,
    0x04,0x14,0x30,0xff,0x81,0x6e,0x3c,0xff,0x7d,0x62,0x2a,0xff,0x11,0x1d,0x2f,0xe7,0x16,0x20,0x2f,0xff,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,
    0x14,0x1d,0x2b,0xff,0x15,0x1e,0x2c,0xff,0x15,0x1f,0x2d,0xff,0x17,0x20,0x2e,0xff,0x12,0x1f,0x30,0xe6,0x29,0x2a,0x2a,0xfe,0x9b,0x79,0x2e,0xff,0x68,0x5c,0x3a,0xff,
    0x18,0x21,0x2f,0xff,0x18,0x23,0x33,0xff,0x1b,0x24,0x33,0xfe,0x19,0x24,0x35,0xe6,0x19,0x24,0x34,0xff,0x1a,0x25,0x35,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x36,0xff,
    0x1b,0x26,0x37,0xff,0x1b,0x26,0x38,0xfa,0x1b,0x27,0x39,0xe8,0x1c,0x27,0x39,0xff,0x1c,0x27,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x28,0x3a,0xff,0x1d,0x29,0x3a,0xff,
    0x1d,0x28,0x3b,0xf6,0x1d,0x29,0x3b,0xea,0x1d,0x29,0x3c,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfe,0x1e,0x2a,0x3c,0xff,0x1d,0x2a,0x3c,0xf2,
    0x1e,0x29,0x3c,0xee,0x1e,0x2a,0x3c,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3b,0xff,0x1d,0x29,0x3b,0xfe,0x1d,0x29,0x3c,0xff,0x1c,0x29,0x3a,0xee,0x1d,0x29,0x3b,0xf2,
    0x1d,0x29,0x3b,0xff,0x1c,0x28,0x3a,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x27,0x39,0xfe,0x1c,0x28,0x39,0xff,0x1c,0x27,0x38,0xea,0x1a,0x26,0x37,0xf6,0x1b,0x26,0x37,0xff,
    0x1a,0x26,0x36,0xff,0x1a,0x25,0x36,0xff,0x1a,0x25,0x35,0xfe,0x1a,0x24,0x35,0xff,0x19,0x24,0x34,0xe8,0x1a,0x24,0x34,0xfa,0x19,0x23,0x33,0xff,0x17,0x20,0x2f,0xff,
    0x60,0x57,0x39,0xff,0x9f,0x7c,0x2f,0xff,0x2f,0x2e,0x2a,0xff,0x11,0x1d,0x31,0xe6,0x17,0x20,0x2d,0xfe,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xff,0x15,0x1f,0x2d,0xff,0x18,0x21,0x2e,0xe6,0x11,0x1d,0x30,0xfe,0x3d,0x36,0x26,0xff,0xda,0xb1,0x4d,0xff,
    0x6c,0x5e,0x38,0xff,0x04,0x15,0x31,0xff,0x12,0x1d,0x31,0xfe,0x1a,0x25,0x34,0xe6,0x1c,0x26,0x34,0xff,0x1c,0x26,0x34,0xff,0x1c,0x26,0x35,0xff,0x1d,0x27,0x36,0xff,
    0x1d,0x27,0x36,0xff,0x1d,0x27,0x37,0xfa,0x1e,0x29,0x38,0xe8,0x1e,0x29,0x38,0xff,0x1e,0x29,0x38,0xfe,0x1e,0x29,0x39,0xff,0x1f,0x29,0x39,0xff,0x1f,0x2a,0x3a,0xff,
    0x1f,0x2a,0x3a,0xf6,0x1f,0x2b,0x3a,0xea,0x20,0x2b,0x3b,0xff,0x1f,0x2a,0x3a,0xfe,0x20,0x2b,0x3a,0xff,0x20,0x2b,0x3a,0xfe,0x20,0x2b,0x3b,0xff,0x20,0x2b,0x3b,0xf2,
    0x20,0x2a,0x3a,0xee,0x20,0x2b,0x3b,0xff,0x20,0x2b,0x3a,0xfe,0x20,0x2b,0x3a,0xff,0x1f,0x2a,0x3a,0xfe,0x20,0x2b,0x3b,0xff,0x20,0x2a,0x3a,0xee,0x1f,0x2a,0x39,0xf2,
    0x1f,0x2a,0x3a,0xff,0x1f,0x29,0x39,0xfe,0x1e,0x29,0x39,0xff,0x1e,0x29,0x38,0xfe,0x1e,0x29,0x38,0xff,0x1e,0x29,0x38,0xea,0x1e,0x28,0x36,0xf6,0x1d,0x28,0x37,0xff,
    0x1d,0x27,0x36,0xff,0x1c,0x27,0x35,0xff,0x1c,0x26,0x34,0xfe,0x1c,0x26,0x34,0xff,0x1b,0x25,0x33,0xe8,0x12,0x1e,0x30,0xfa,0x04,0x14,0x30,0xff,0x60,0x56,0x37,0xff,
    0xdd,0xb4,0x4e,0xff,0x46,0x3c,0x27,0xff,0x10,0x1c,0x30,0xff,0x18,0x21,0x2f,0xe6,0x15,0x1f,0x2d,0xfe,0x15,0x1e,0x2d,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x13,0x1d,0x2a,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x16,0x20,0x2e,0xe6,0x16,0x20,0x2e,0xfe,0x11,0x1d,0x30,0xff,0x40,0x38,0x26,0xff,
    0x9b,0x79,0x2e,0xff,0x87,0x72,0x3c,0xff,0x32,0x36,0x37,0xfe,0x0f,0x1e,0x34,0xe4,0x0b,0x19,0x32,0xff,0x0b,0x19,0x32,0xff,0x0b,0x1a,0x33,0xff,0x0c,0x1a,0x33,0xff,
    0x0c,0x1b,0x34,0xff,0x0c,0x1b,0x35,0xfa,0x0b,0x1b,0x36,0xe6,0x0d,0x1c,0x36,0xff,0x0d,0x1c,0x36,0xfe,0x0d,0x1d,0x37,0xff,0x0d,0x1d,0x37,0xff,0x0e,0x1d,0x38,0xff,
    0x0d,0x1d,0x38,0xf5,0x0d,0x1d,0x39,0xe8,0x0f,0x1e,0x39,0xff,0x0e,0x1e,0x38,0xfe,0x0e,0x1e,0x38,0xff,0x0e,0x1e,0x38,0xfe,0x0f,0x1f,0x39,0xff,0x0d,0x1d,0x39,0xf1,
    0x0d,0x1e,0x39,0xed,0x0f,0x1f,0x39,0xff,0x0e,0x1e,0x38,0xfe,0x0e,0x1e,0x39,0xff,0x0e,0x1e,0x38,0xfe,0x0f,0x1e,0x39,0xff,0x0c,0x1d,0x37,0xed,0x0d,0x1d,0x38,0xf1,
    0x0e,0x1e,0x38,0xff,0x0d,0x1d,0x37,0xfe,0x0d,0x1d,0x37,0xff,0x0d,0x1c,0x36,0xfe,0x0d,0x1c,0x36,0xff,0x0c,0x1b,0x35,0xe8,0x0b,0x1b,0x35,0xf5,0x0c,0x1b,0x34,0xff,
    0x0c,0x1a,0x33,0xff,0x0b,0x1a,0x33,0xff,0x0b,0x19,0x32,0xfe,0x0b,0x19,0x32,0xff,0x0f,0x1d,0x33,0xe7,0x2f,0x34,0x37,0xf9,0x81,0x6e,0x3c,0xff,0x9f,0x7c,0x2f,0xff,
    0x45,0x3b,0x26,0xff,0x12,0x1e,0x30,0xff,0x16,0x20,0x2e,0xff,0x16,0x20,0x2e,0xe6,0x15,0x1e,0x2c,0xfe,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1d,0x2a,0xff,
    0x13,0x1c,0x2a,0xff,0x13,0x1d,0x2a,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1e,0x2e,0xe7,0x15,0x1f,0x2d,0xff,0x17,0x20,0x2e,0xff,0x10,0x1d,0x30,0xff,
    0x2b,0x2c,0x2b,0xff,0x79,0x5f,0x29,0xff,0xa4,0x82,0x33,0xff,0x94,0x7a,0x39,0xfa,0x76,0x66,0x3a,0xff,0x67,0x5c,0x3a,0xff,0x67,0x5c,0x3a,0xff,0x67,0x5c,0x3b,0xff,
    0x68,0x5d,0x3b,0xff,0x68,0x5d,0x3b,0xfc,0x6c,0x5f,0x3d,0xf2,0x68,0x5e,0x3c,0xff,0x68,0x5d,0x3c,0xfe,0x69,0x5e,0x3d,0xff,0x69,0x5e,0x3d,0xff,0x69,0x5e,0x3d,0xff,
    0x6a,0x5f,0x3d,0xfa,0x6d,0x61,0x3d,0xf3,0x69,0x5e,0x3e,0xff,0x69,0x5e,0x3d,0xfe,0x69,0x5e,0x3e,0xff,0x69,0x5e,0x3e,0xfe,0x69,0x5f,0x3e,0xff,0x6c,0x61,0x3d,0xf7,
    0x6c,0x60,0x3e,0xf5,0x69,0x5f,0x3e,0xff,0x69,0x5e,0x3e,0xfe,0x69,0x5e,0x3e,0xff,0x69,0x5e,0x3d,0xfe,0x69,0x5e,0x3e,0xff,0x6c,0x60,0x3e,0xf5,0x6b,0x60,0x3d,0xf7,
    0x69,0x5e,0x3d,0xff,0x69,0x5e,0x3d,0xfe,0x69,0x5e,0x3d,0xff,0x68,0x5d,0x3c,0xfe,0x68,0x5e,0x3c,0xff,0x6c,0x60,0x3c,0xf3,0x69,0x5d,0x3c,0xfa,0x68,0x5d,0x3c,0xff,
    0x67,0x5c,0x3b,0xff,0x67,0x5c,0x3b,0xff,0x67,0x5c,0x3a,0xff,0x75,0x65,0x3a,0xff,0x92,0x78,0x39,0xfb,0xa4,0x82,0x34,0xff,0x7d,0x63,0x2a,0xff,0x2f,0x2e,0x2a,0xff,
    0x10,0x1d,0x30,0xff,0x16,0x20,0x2e,0xff,0x15,0x1f,0x2e,0xff,0x16,0x20,0x2e,0xe7,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1c,0x2a,0xff,
    0x13,0x1c,0x2a,0xe6,0x13,0x1c,0x2b,0xe6,0x13,0x1d,0x2c,0xe6,0x15,0x1f,0x2c,0xe6,0x16,0x1f,0x2e,0xd0,0x16,0x1f,0x2d,0xe5,0x16,0x20,0x2e,0xe6,0x18,0x21,0x2e,0xe6,
    0x11,0x1f,0x30,0xe6,0x10,0x1c,0x2f,0xe7,0x2d,0x2d,0x2a,0xe4,0x5c,0x4b,0x29,0xeb,0x73,0x5d,0x2c,0xff,0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,
    0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xfe,0x7f,0x66,0x2d,0xfc,0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,0x7f,0x65,0x2d,0xff,0x7f,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,
    0x7e,0x65,0x2d,0xfe,0x7f,0x66,0x2d,0xfc,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2d,0xff,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2e,0xff,0x80,0x65,0x2d,0xfd,
    0x7e,0x65,0x2d,0xfd,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2e,0xff,0x7f,0x65,0x2d,0xff,0x7f,0x65,0x2e,0xff,0x7e,0x65,0x2d,0xfd,0x7e,0x65,0x2d,0xfd,
    0x7e,0x65,0x2d,0xff,0x7f,0x65,0x2d,0xff,0x7f,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,0x7f,0x66,0x2d,0xfc,0x7e,0x65,0x2d,0xfe,0x7e,0x65,0x2d,0xff,
    0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xff,0x7e,0x65,0x2d,0xfe,0x75,0x5e,0x2c,0xff,0x5d,0x4d,0x29,0xed,0x31,0x30,0x2a,0xe3,0x11,0x1c,0x2f,0xe6,0x11,0x1d,0x31,0xe6,
    0x17,0x21,0x2f,0xe6,0x16,0x20,0x2e,0xe6,0x16,0x1f,0x2e,0xe6,0x16,0x1f,0x2e,0xd0,0x15,0x1e,0x2c,0xe5,0x13,0x1d,0x2c,0xe6,0x13,0x1c,0x2b,0xe6,0x13,0x1c,0x2a,0xe6,
    0x12,0x1b,0x28,0xfe,0x13,0x1b,0x29,0xfe,0x13,0x1c,0x29,0xfe,0x14,0x1d,0x2a,0xfe,0x15,0x1e,0x2c,0xe5,0x14,0x1d,0x2c,0xfd,0x15,0x1e,0x2c,0xfe,0x15,0x1f,0x2d,0xfe,
    0x17,0x20,0x2d,0xfe,0x17,0x20,0x2e,0xfe,0x12,0x1e,0x30,0xfc,0x0d,0x1c,0x32,0xe3,0x0e,0x1b,0x30,0xff,0x0f,0x1c,0x30,0xff,0x10,0x1c,0x30,0xff,0x10,0x1c,0x31,0xff,
    0x10,0x1d,0x32,0xff,0x10,0x1d,0x31,0xfa,0x10,0x1d,0x32,0xe7,0x11,0x1e,0x33,0xff,0x11,0x1e,0x33,0xfe,0x11,0x1e,0x34,0xff,0x12,0x1f,0x34,0xff,0x12,0x1f,0x35,0xff,
    0x11,0x1f,0x34,0xf6,0x11,0x1f,0x35,0xe9,0x13,0x20,0x36,0xff,0x12,0x1f,0x35,0xfe,0x12,0x20,0x35,0xff,0x12,0x20,0x35,0xfe,0x13,0x20,0x36,0xff,0x12,0x1f,0x35,0xf2,
    0x12,0x20,0x36,0xed,0x13,0x20,0x36,0xff,0x12,0x20,0x35,0xfe,0x12,0x20,0x35,0xff,0x12,0x1f,0x35,0xfe,0x13,0x20,0x36,0xff,0x12,0x1f,0x35,0xed,0x11,0x1f,0x34,0xf2,
    0x12,0x1f,0x35,0xff,0x12,0x1f,0x34,0xfe,0x11,0x1e,0x34,0xff,0x11,0x1e,0x33,0xfe,0x11,0x1e,0x33,0xff,0x10,0x1d,0x33,0xe9,0x10,0x1d,0x32,0xf6,0x10,0x1d,0x32,0xff,
    0x10,0x1c,0x31,0xff,0x10,0x1c,0x30,0xff,0x0f,0x1b,0x30,0xfe,0x0e,0x1b,0x30,0xff,0x0d,0x1b,0x32,0xe5,0x11,0x1d,0x30,0xf8,0x16,0x20,0x2f,0xfe,0x17,0x20,0x2d,0xfe,
    0x15,0x1f,0x2d,0xfe,0x15,0x1e,0x2c,0xfe,0x14,0x1e,0x2c,0xfe,0x15,0x1e,0x2c,0xe5,0x13,0x1d,0x2a,0xfd,0x13,0x1c,0x2a,0xfe,0x13,0x1b,0x29,0xfe,0x12,0x1b,0x28,0xfe,
    0x12,0x1a,0x28,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x29,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1d,0x2c,0xe6,0x14,0x1d,0x2b,0xfe,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xff,
    0x15,0x1f,0x2d,0xff,0x16,0x1f,0x2e,0xff,0x17,0x20,0x2e,0xfe,0x18,0x22,0x2f,0xe7,0x18,0x22,0x30,0xff,0x18,0x22,0x30,0xff,0x18,0x22,0x31,0xff,0x18,0x22,0x31,0xff,
    0x19,0x23,0x32,0xff,0x19,0x23,0x31,0xfa,0x19,0x24,0x33,0xe8,0x1a,0x24,0x34,0xff,0x1a,0x24,0x33,0xfe,0x1a,0x24,0x34,0xff,0x1a,0x25,0x34,0xff,0x1a,0x25,0x35,0xff,
    0x1a,0x25,0x34,0xf6,0x1b,0x26,0x36,0xea,0x1b,0x26,0x36,0xff,0x1b,0x25,0x35,0xfe,0x1b,0x26,0x35,0xff,0x1b,0x26,0x35,0xfe,0x1b,0x26,0x36,0xff,0x1b,0x25,0x35,0xf2,
    0x1b,0x26,0x36,0xee,0x1b,0x26,0x36,0xff,0x1b,0x26,0x35,0xfe,0x1b,0x26,0x35,0xff,0x1b,0x25,0x35,0xfe,0x1b,0x26,0x36,0xff,0x1a,0x25,0x35,0xee,0x1a,0x25,0x35,0xf2,
    0x1b,0x25,0x35,0xff,0x1a,0x25,0x34,0xfe,0x1a,0x24,0x34,0xff,0x1a,0x24,0x33,0xfe,0x1a,0x24,0x34,0xff,0x1a,0x25,0x34,0xea,0x18,0x23,0x32,0xf6,0x19,0x23,0x32,0xff,
    0x18,0x23,0x31,0xff,0x18,0x22,0x31,0xff,0x18,0x22,0x30,0xfe,0x18,0x22,0x30,0xff,0x19,0x21,0x30,0xe9,0x17,0x20,0x2e,0xfa,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2d,0xff,
    0x15,0x1e,0x2c,0xff,0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x13,0x1d,0x2c,0xe6,0x13,0x1c,0x2a,0xfe,0x13,0x1c,0x29,0xff,0x12,0x1b,0x28,0xff,0x12,0x1b,0x28,0xff,
    0x11,0x1a,0x27,0xff,0x12,0x1b,0x27,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x29,0xff,0x13,0x1c,0x2b,0xe6,0x13,0x1c,0x2a,0xfe,0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,
    0x15,0x1e,0x2c,0xff,0x15,0x1e,0x2d,0xff,0x15,0x1f,0x2d,0xfe,0x16,0x20,0x2f,0xe6,0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,0x17,0x21,0x2f,0xff,0x17,0x21,0x30,0xff,
    0x17,0x22,0x31,0xff,0x17,0x21,0x30,0xfa,0x18,0x23,0x32,0xe8,0x18,0x23,0x32,0xff,0x18,0x23,0x32,0xfe,0x18,0x23,0x33,0xff,0x19,0x23,0x33,0xff,0x19,0x23,0x34,0xff,
    0x18,0x24,0x33,0xf6,0x19,0x25,0x34,0xea,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x1a,0x25,0x35,0xff,0x19,0x24,0x34,0xf2,
    0x19,0x24,0x35,0xee,0x1a,0x25,0x35,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xfe,0x19,0x24,0x34,0xff,0x19,0x24,0x34,0xee,0x19,0x23,0x33,0xf2,
    0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xfe,0x18,0x23,0x33,0xff,0x18,0x23,0x32,0xfe,0x18,0x23,0x32,0xff,0x17,0x22,0x33,0xea,0x17,0x22,0x31,0xf6,0x17,0x22,0x31,0xff,
    0x17,0x21,0x30,0xff,0x17,0x21,0x30,0xff,0x16,0x20,0x2f,0xfe,0x16,0x20,0x2f,0xff,0x15,0x20,0x2f,0xe8,0x15,0x1f,0x2d,0xfa,0x15,0x1f,0x2d,0xff,0x15,0x1e,0x2c,0xff,
    0x14,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,0x14,0x1d,0x2a,0xff,0x13,0x1d,0x2b,0xe6,0x13,0x1c,0x29,0xfe,0x12,0x1b,0x28,0xff,0x12,0x1b,0x28,0xff,0x11,0x1a,0x27,0xff,
    0x11,0x19,0x26,0xff,0x11,0x1a,0x27,0xff,0x12,0x1a,0x27,0xff,0x12,0x1b,0x28,0xff,0x13,0x1c,0x2a,0xe6,0x13,0x1c,0x29,0xfe,0x13,0x1d,0x2a,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x14,0x1e,0x2c,0xff,0x15,0x1e,0x2c,0xfe,0x16,0x20,0x2e,0xe6,0x16,0x1f,0x2e,0xff,0x16,0x20,0x2e,0xff,0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,
    0x17,0x21,0x30,0xff,0x17,0x20,0x2f,0xfa,0x18,0x22,0x31,0xe8,0x17,0x22,0x31,0xff,0x18,0x22,0x31,0xfe,0x18,0x22,0x32,0xff,0x18,0x22,0x32,0xff,0x18,0x23,0x33,0xff,
    0x18,0x23,0x32,0xf6,0x19,0x23,0x33,0xea,0x19,0x23,0x33,0xff,0x19,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x19,0x23,0x33,0xfe,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xf2,
    0x18,0x24,0x34,0xee,0x19,0x24,0x34,0xff,0x19,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x19,0x23,0x33,0xfe,0x19,0x23,0x33,0xff,0x18,0x23,0x33,0xee,0x18,0x22,0x32,0xf2,
    0x18,0x23,0x33,0xff,0x18,0x22,0x32,0xfe,0x18,0x22,0x32,0xff,0x18,0x22,0x31,0xfe,0x18,0x22,0x31,0xff,0x17,0x21,0x32,0xea,0x16,0x21,0x30,0xf6,0x17,0x21,0x30,0xff,
    0x16,0x20,0x2f,0xff,0x16,0x20,0x2f,0xff,0x16,0x20,0x2e,0xfe,0x16,0x1f,0x2e,0xff,0x15,0x1f,0x2e,0xe8,0x15,0x1e,0x2c,0xfa,0x15,0x1e,0x2c,0xff,0x14,0x1d,0x2b,0xff,
    0x14,0x1d,0x2b,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1c,0x2a,0xff,0x13,0x1c,0x2a,0xe6,0x12,0x1b,0x28,0xfe,0x12,0x1b,0x28,0xff,0x11,0x1a,0x27,0xff,0x11,0x1a,0x26,0xff,
];

fn window_conf() -> Conf {
    Conf {
        window_title: "Iron Front: 1910".to_owned(),
        window_width: 1280,
        window_height: 720,
        high_dpi: true,
        icon: Some(macroquad::miniquad::conf::Icon {
            small: ICON_SMALL,
            medium: ICON_MEDIUM,
            big: ICON_BIG,
        }),
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    const LOADING_QUOTES: [&str; 4] = [
        "«Война — это продолжение политики иными средствами.» — Карл фон Клаузевиц",
        "«Дипломатия без оружия — всё равно что музыка без инструментов.» — Фридрих II",
        "«Кто не хочет кормить свою армию, будет кормить чужую.» — Наполеон Бонапарт",
        "«Победа любит подготовку.» — А. В. Суворов",
    ];
    let quote = LOADING_QUOTES[(macroquad::miniquad::date::now().abs() as usize) % LOADING_QUOTES.len()];

    // Кадр 0: мгновенный вывод экрана загрузки вместо чёрного экрана
    draw_loading_screen(0.06, "Loading...", "", None);
    next_frame().await;

    let font = load_ttf_font_from_bytes(include_bytes!("font.ttf")).ok();
    draw_loading_screen(0.20, "Инициализация держав и дипломатии 1910 года...", quote, font.as_ref());
    next_frame().await;

    let mut sim = Sim::new();
    draw_loading_screen(0.45, "Построение политической карты и границ...", quote, font.as_ref());
    next_frame().await;

    let prov_grid = build_province_grid(&sim.provinces);
    draw_loading_screen(0.70, "Размещение портов, флотов и 3D-ландшафта...", quote, font.as_ref());
    next_frame().await;

    sim.apply_coastal_map(&prov_grid);
    draw_loading_screen(0.88, "Генерация текстур и атласа карты мира...", quote, font.as_ref());
    next_frame().await;

    let atlas = MapAtlas::build(&sim.provinces, &sim.countries, &prov_grid);
    draw_loading_screen(1.0, "Готово! Открытие главного меню...", quote, font.as_ref());
    next_frame().await;

    let mut game = GameState::from_parts(font, sim, prov_grid, atlas);

    let mut last_interact = macroquad::miniquad::date::now();
    let mut last_map_refresh = 0.0_f64;
    let mut last_mouse = mouse_position();

    loop {
        let frame_start = macroquad::miniquad::date::now();
        let dt = get_frame_time();
        game.anim_time += dt;
        game.handle_input(dt);
        game.update_simulation(dt);

        let active_gesture = game.pinch_ids.is_some() || game.is_panning;
        // Перерисовка карты (тайлы 4×2 720×720) не чаще раза в 0,5 с и не во время жеста зума
        if game.show_alliances_drawer != game.last_alliances_mode
            || (!active_gesture && game.sim.map_dirty && frame_start - last_map_refresh >= 0.5)
        {
            last_map_refresh = frame_start;
            game.atlas.refresh_mode(
                &game.sim.provinces,
                &game.sim.countries,
                &game.sim.alliances,
                game.show_alliances_drawer,
                &game.prov_grid,
            );
            game.sim.map_dirty = false;
            game.last_alliances_mode = game.show_alliances_drawer;
        }
        if !active_gesture {
            game.sync_daynight();
        }
        if game.started {
            game.sync_build_overlay();
        }

        clear_background(Color::from_rgba(14, 28, 44, 255));
        let full_focus_open = game.started && game.active_tab == 9 && game.sim.peace_conf.is_none();
        if !full_focus_open {
            game.draw_map_3d();
            game.draw_map_overlays_2d();
        }
        game.draw_hud_and_actions();

        let now = macroquad::miniquad::date::now();
        let cur_mouse = mouse_position();
        let mouse_moved = (cur_mouse.0 - last_mouse.0).abs() > 0.5 || (cur_mouse.1 - last_mouse.1).abs() > 0.5;
        last_mouse = cur_mouse;
        let wheel = mouse_wheel();
        let key_nav = is_key_down(KeyCode::W)
            || is_key_down(KeyCode::A)
            || is_key_down(KeyCode::S)
            || is_key_down(KeyCode::D)
            || is_key_down(KeyCode::Up)
            || is_key_down(KeyCode::Down)
            || is_key_down(KeyCode::Left)
            || is_key_down(KeyCode::Right);
        if mouse_moved
            || wheel.0 != 0.0
            || wheel.1 != 0.0
            || key_nav
            || game.mouse_down
            || game.is_panning
            || game.pan_touch_id.is_some()
            || game.pinch_ids.is_some()
            || game.tap_pos.is_some()
            || game.right_click_pos.is_some()
        {
            last_interact = now;
        }

        #[cfg(target_os = "android")]
        {
            let target_fps = if game.settings.eco_fps {
                if now - last_interact < 1.2 || game.active_tab != 0 {
                    40.0
                } else if game.paused || !game.started || game.menu_modal != MenuModal::None {
                    20.0
                } else {
                    24.0
                }
            } else if now - last_interact < 1.2 || game.active_tab != 0 {
                60.0
            } else if game.paused || !game.started || game.menu_modal != MenuModal::None {
                24.0
            } else {
                30.0
            };
            let budget = 1.0 / target_fps - 0.004;
            let spent = now - frame_start;
            if spent < budget {
                std::thread::sleep(std::time::Duration::from_secs_f64(budget - spent));
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            let target_fps = if game.settings.eco_fps {
                if now - last_interact < 2.0 || game.active_tab != 0 {
                    45.0
                } else {
                    24.0
                }
            } else if now - last_interact < 2.0 || game.active_tab != 0 {
                60.0
            } else {
                30.0
            };
            let budget = 1.0 / target_fps - 0.004;
            let spent = now - frame_start;
            if budget - spent > 0.016 {
                std::thread::sleep(std::time::Duration::from_secs_f64(budget - spent));
            }
        }

        next_frame().await;
    }
}
