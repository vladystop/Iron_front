use crate::sim::Country;
use macroquad::prelude::*;

pub const DECISION_COUNT: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum DecisionCategory {
    Politics = 0,
    Exploration = 1,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum DecisionId {
    RaidCommunist = 0,
    RaidDemocratic = 1,
    RaidMonarchist = 2,
    RaidNationalist = 3,
    Propaganda = 4,
    WarBonds = 5,
    ProspectCoal = 6,
    ProspectOil = 7,
    ProspectIron = 8,
    ProspectRubber = 9,
    ProspectTungsten = 10,
    ProspectAluminum = 11,
}

pub struct DecisionDef {
    pub id: DecisionId,
    pub category: DecisionCategory,
    pub cost_pp: f32,
    pub cooldown_days: u16,
    pub title: &'static str,
    pub effect: &'static str,
}

pub const ALL_DECISIONS: [DecisionDef; DECISION_COUNT] = [
    DecisionDef { id: DecisionId::RaidCommunist,   category: DecisionCategory::Politics,    cost_pp: 30.0, cooldown_days: 90,  title: "Рейд против коммунистов",    effect: "Комм. -8% · Прав. +3% · Стаб. -3%" },
    DecisionDef { id: DecisionId::RaidDemocratic,  category: DecisionCategory::Politics,    cost_pp: 30.0, cooldown_days: 90,  title: "Рейд против демократов",     effect: "Дем. -8% · Прав. +3% · Стаб. -3%" },
    DecisionDef { id: DecisionId::RaidMonarchist,  category: DecisionCategory::Politics,    cost_pp: 30.0, cooldown_days: 90,  title: "Рейд против монархистов",    effect: "Монарх. -8% · Прав. +3% · Стаб. -3%" },
    DecisionDef { id: DecisionId::RaidNationalist, category: DecisionCategory::Politics,    cost_pp: 30.0, cooldown_days: 90,  title: "Рейд против националистов",  effect: "Нац. -8% · Прав. +3% · Стаб. -3%" },
    DecisionDef { id: DecisionId::Propaganda,      category: DecisionCategory::Politics,    cost_pp: 40.0, cooldown_days: 120, title: "Пропаганда правящего курса", effect: "Прав. +10% · Стабильность +5%" },
    DecisionDef { id: DecisionId::WarBonds,        category: DecisionCategory::Politics,    cost_pp: 35.0, cooldown_days: 180, title: "Военные облигации (займ)",   effect: "Подд. войны +6% · Винт. +200 · Арт. +40" },
    DecisionDef { id: DecisionId::ProspectCoal,     category: DecisionCategory::Exploration, cost_pp: 40.0, cooldown_days: 150, title: "Геологоразведка угля",       effect: "+16 угля (УГ) в лучшей шахт. пров." },
    DecisionDef { id: DecisionId::ProspectOil,      category: DecisionCategory::Exploration, cost_pp: 45.0, cooldown_days: 150, title: "Бурение нефтяных скважин",   effect: "+14 нефти (НФ) в нефтяном регионе" },
    DecisionDef { id: DecisionId::ProspectIron,     category: DecisionCategory::Exploration, cost_pp: 40.0, cooldown_days: 150, title: "Поиск железной руды",        effect: "+14 железа (ЖЛ) в рудном регионе" },
    DecisionDef { id: DecisionId::ProspectRubber,   category: DecisionCategory::Exploration, cost_pp: 45.0, cooldown_days: 150, title: "Каучук / плантации",         effect: "+12 каучука (КЧ) в регионе" },
    DecisionDef { id: DecisionId::ProspectTungsten, category: DecisionCategory::Exploration, cost_pp: 40.0, cooldown_days: 150, title: "Разведка вольфрама",         effect: "+10 вольфрама (ВЛ) в горах" },
    DecisionDef { id: DecisionId::ProspectAluminum, category: DecisionCategory::Exploration, cost_pp: 45.0, cooldown_days: 150, title: "Поиск бокситов (алюминий)",  effect: "+12 алюминия (АЛ) в регионе" },
];

pub enum DecisionUiAction {
    None,
    Close,
    SelectCategory(DecisionCategory),
    Execute(DecisionId),
}

fn d_txt(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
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

fn d_txt_c(text: &str, cx: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let fsz = size.round().max(8.0) as u16;
    let m = measure_text(text, font, fsz, 1.0);
    draw_text_ex(text, cx - m.width * 0.5, y, TextParams { font, font_size: fsz, color, ..Default::default() });
}

fn d_hit(tap: Option<Vec2>, x: f32, y: f32, w: f32, h: f32) -> bool {
    tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false)
}

pub fn draw_decisions_panel(
    country: &Country,
    resources: (u32, u32, u32, u32, u32, u32),
    active_cat: DecisionCategory,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> DecisionUiAction {
    let mut act = DecisionUiAction::None;

    let dx = 10.0 * s;
    let dy = 66.0 * s;
    let dw = 468.0 * s;
    let dh = 368.0 * s;

    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 128));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 22, 246));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 242));

    // Шапка
    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 34, 250));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 230));
    d_txt("РЕШЕНИЯ", dx + 12.0 * s, dy + 19.5 * s, 14.0 * s, GOLD, font);
    d_txt(
        &format!("ПВ: {:.0}  ·  Стаб.: {:.0}%  ·  Подд. войны: {:.0}%", country.pp, country.stability, country.war_support),
        dx + 104.0 * s,
        dy + 19.0 * s,
        10.6 * s,
        Color::from_rgba(182, 224, 246, 255),
        font,
    );
    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(44, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(168, 108, 92, 230));
    d_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if d_hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return DecisionUiAction::Close;
    }

    // Полоса 6 суммарных ресурсов страны
    let ry_bar = dy + 32.0 * s;
    let rw_bar = dw - 16.0 * s;
    draw_rectangle(dx + 8.0 * s, ry_bar, rw_bar, 20.0 * s, Color::from_rgba(20, 26, 32, 240));
    draw_rectangle_lines(dx + 8.0 * s, ry_bar, rw_bar, 20.0 * s, 0.9 * s, Color::from_rgba(74, 86, 98, 210));
    let res_items = [
        ("УГ", resources.0, Color::from_rgba(232, 186, 98, 255)),
        ("НФ", resources.1, Color::from_rgba(248, 214, 102, 255)),
        ("ЖЛ", resources.2, Color::from_rgba(162, 214, 242, 255)),
        ("КЧ", resources.3, Color::from_rgba(116, 232, 148, 255)),
        ("ВЛ", resources.4, Color::from_rgba(212, 178, 248, 255)),
        ("АЛ", resources.5, Color::from_rgba(148, 224, 248, 255)),
    ];
    let cell_w = rw_bar / 6.0;
    for (i, (lbl, val, col)) in res_items.iter().enumerate() {
        d_txt_c(&format!("{}: {}", lbl, val), dx + 8.0 * s + (i as f32 + 0.5) * cell_w, ry_bar + 13.5 * s, 9.8 * s, *col, font);
    }

    // 2 категории: ПОЛИТИКА | РАЗВЕДКА 1910
    let ty = dy + 56.0 * s;
    let th = 26.0 * s;
    let tw = (dw - 20.0 * s) * 0.5;
    for (ci, (cat, lbl)) in [
        (DecisionCategory::Politics, "ВНУТР. ПОЛИТИКА И РЕЙДЫ"),
        (DecisionCategory::Exploration, "ГЕОЛОГОРАЗВЕДКА 1910"),
    ]
    .iter()
    .enumerate()
    {
        let tx = dx + 8.0 * s + ci as f32 * (tw + 4.0 * s);
        let is_act = *cat == active_cat;
        draw_rectangle(tx, ty, tw, th, if is_act { Color::from_rgba(68, 56, 32, 250) } else { Color::from_rgba(24, 30, 38, 244) });
        if is_act {
            draw_rectangle(tx, ty + th - 2.2 * s, tw, 2.2 * s, GOLD);
        }
        draw_rectangle_lines(tx, ty, tw, th, if is_act { 1.3 * s } else { 0.9 * s }, if is_act { GOLD } else { Color::from_rgba(74, 86, 98, 215) });
        d_txt_c(lbl, tx + tw * 0.5, ty + 17.0 * s, 10.2 * s, if is_act { GOLD } else { LIGHTGRAY }, font);
        if d_hit(tap, tx, ty, tw, th) {
            act = DecisionUiAction::SelectCategory(*cat);
        }
    }

    // Список решений выбранной категории (6 крупных карточек)
    let list_y = dy + 88.0 * s;
    let ch = 41.0 * s;
    let cgap = 4.5 * s;
    let cw = dw - 16.0 * s;
    let mut ri = 0usize;
    for d in ALL_DECISIONS.iter().filter(|d| d.category == active_cat) {
        let cy = list_y + ri as f32 * (ch + cgap);
        ri += 1;
        let cd = country.decision_cd[d.id as usize];
        let can_do = cd == 0 && country.pp >= d.cost_pp;

        draw_rectangle(dx + 8.0 * s, cy, cw, ch, if can_do { Color::from_rgba(24, 32, 36, 246) } else { Color::from_rgba(19, 22, 26, 232) });
        draw_rectangle_lines(dx + 8.0 * s, cy, cw, ch, 1.0 * s, if can_do { Color::from_rgba(128, 146, 118, 225) } else { Color::from_rgba(58, 64, 72, 200) });

        d_txt(d.title, dx + 16.0 * s, cy + 16.5 * s, 11.4 * s, if can_do { GOLD } else { LIGHTGRAY }, font);
        d_txt(d.effect, dx + 16.0 * s, cy + 32.5 * s, 9.4 * s, Color::from_rgba(182, 206, 220, 240), font);

        let bw = 96.0 * s;
        let bh = 29.0 * s;
        let bx = dx + dw - 16.0 * s - bw;
        let by = cy + (ch - bh) * 0.5;
        let (blbl, bbg, bbrd) = if cd > 0 {
            (format!("{} дн.", cd), Color::from_rgba(38, 36, 32, 230), GRAY)
        } else if can_do {
            (format!("{} ПВ", d.cost_pp as u32), Color::from_rgba(48, 86, 54, 248), GOLD)
        } else {
            (format!("{} ПВ", d.cost_pp as u32), Color::from_rgba(38, 32, 32, 232), Color::from_rgba(138, 88, 82, 220))
        };
        draw_rectangle(bx, by, bw, bh, bbg);
        draw_rectangle_lines(bx, by, bw, bh, 1.2 * s, bbrd);
        d_txt_c(&blbl, bx + bw * 0.5, by + 18.8 * s, 10.6 * s, if can_do { WHITE } else { LIGHTGRAY }, font);
        if can_do && d_hit(tap, bx, by, bw, bh) {
            act = DecisionUiAction::Execute(d.id);
        }
    }

    act
}
