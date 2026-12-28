use crate::sim::Country;
use macroquad::prelude::*;

pub const FOCUS_COUNT: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FocusReward {
    Pp(f32),
    Stab(f32),
    WarSup(f32),
    ArmyXp(f32),
    Rifles(f32),
    Artillery(f32),
    ResearchSlot,
    Resource { kind: u8, amount: u16 }, // 0=coal,1=oil,2=iron,3=rubber,4=tung,5=alum
}

#[derive(Clone, Copy)]
pub struct FocusDef {
    pub idx: usize,
    pub days: u16,
    pub prereq: Option<usize>,
    pub title: &'static str,
    pub hint: &'static str,
    pub rewards: &'static [FocusReward],
}

pub fn focuses_for_country(cid: usize) -> &'static [FocusDef; FOCUS_COUNT] {
    use FocusReward::*;
    static RUS: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Реформа Столыпина",    hint: "+25 ПВ · +6% стаб.",             rewards: &[Pp(25.0), Stab(6.0)] },
        FocusDef { idx: 1, days: 55, prereq: Some(0), title: "Индустрия Урала",      hint: "+16 ЖЛ · +12 УГ",                rewards: &[Resource { kind: 2, amount: 16 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx: 2, days: 55, prereq: Some(0), title: "Большая программа",    hint: "+250 винт. · +60 арт. · +20 оп.",rewards: &[Rifles(250.0), Artillery(60.0), ArmyXp(20.0)] },
        FocusDef { idx: 3, days: 60, prereq: Some(1), title: "Академия наук",        hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 4, days: 50, prereq: Some(2), title: "Союз с Францией",      hint: "+40 ПВ · +8% подд. войны",       rewards: &[Pp(40.0), WarSup(8.0)] },
        FocusDef { idx: 5, days: 55, prereq: Some(2), title: "Реорганизация Генштаба",hint: "+30 опыта · +5% стаб.",         rewards: &[ArmyXp(30.0), Stab(5.0)] },
    ];
    static GER: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Рурский бум",          hint: "+18 УГ · +16 ЖЛ",                rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 16 }] },
        FocusDef { idx: 1, days: 60, prereq: Some(0), title: "Институты Вильгельма", hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 2, days: 55, prereq: None,    title: "Флот Тирпица",         hint: "+25 опыт · +35 ПВ",              rewards: &[ArmyXp(25.0), Pp(35.0)] },
        FocusDef { idx: 3, days: 55, prereq: Some(0), title: "План Шлиффена",        hint: "+280 винт. · +70 арт. · +8% ВП", rewards: &[Rifles(280.0), Artillery(70.0), WarSup(8.0)] },
        FocusDef { idx: 4, days: 50, prereq: Some(3), title: "Тройственный союз",    hint: "+40 ПВ · +6% стаб.",             rewards: &[Pp(40.0), Stab(6.0)] },
        FocusDef { idx: 5, days: 55, prereq: Some(0), title: "Сталь Круппа",         hint: "+12 ЖЛ · +12 АЛ",                rewards: &[Resource { kind: 2, amount: 12 }, Resource { kind: 5, amount: 12 }] },
    ];
    static AUH: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Единство империи",     hint: "+10% стаб. · +25 ПВ",            rewards: &[Stab(10.0), Pp(25.0)] },
        FocusDef { idx: 1, days: 55, prereq: Some(0), title: "Заводы Шкода",         hint: "+80 арт. · +200 винт.",          rewards: &[Artillery(80.0), Rifles(200.0)] },
        FocusDef { idx: 2, days: 50, prereq: None,    title: "Галицийская нефть",    hint: "+16 НФ · +12 УГ",                rewards: &[Resource { kind: 1, amount: 16 }, Resource { kind: 0, amount: 12 }] },
        FocusDef { idx: 3, days: 60, prereq: Some(2), title: "Венская академия",     hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 4, days: 55, prereq: Some(1), title: "Реформа Конрада",      hint: "+25 опыта · +6% подд. войны",    rewards: &[ArmyXp(25.0), WarSup(6.0)] },
        FocusDef { idx: 5, days: 50, prereq: Some(4), title: "Балканская политика",  hint: "+40 ПВ · +6% подд. войны",       rewards: &[Pp(40.0), WarSup(6.0)] },
    ];
    static FRA: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Закон о 3 годах",      hint: "+220 винт. · +8% подд. войны",   rewards: &[Rifles(220.0), WarSup(8.0)] },
        FocusDef { idx: 1, days: 55, prereq: Some(0), title: "Укрепления Вердена",   hint: "+6% стаб. · +25 ПВ",             rewards: &[Stab(6.0), Pp(25.0)] },
        FocusDef { idx: 2, days: 50, prereq: None,    title: "Бокситы Прованса",     hint: "+16 АЛ · +10 ЖЛ",                rewards: &[Resource { kind: 5, amount: 16 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx: 3, days: 60, prereq: Some(2), title: "Сорбонна и наука",     hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 4, days: 55, prereq: Some(0), title: "План XVII",            hint: "+25 опыта · +60 арт.",           rewards: &[ArmyXp(25.0), Artillery(60.0)] },
        FocusDef { idx: 5, days: 50, prereq: Some(4), title: "Укрепить Антанту",     hint: "+40 ПВ · +6% стаб.",             rewards: &[Pp(40.0), Stab(6.0)] },
    ];
    static BRI: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Морской закон 1910",   hint: "+25 опыт · +40 ПВ",              rewards: &[ArmyXp(25.0), Pp(40.0)] },
        FocusDef { idx: 1, days: 50, prereq: None,    title: "Уголь Уэльса",         hint: "+18 УГ · +10 ЖЛ",                rewards: &[Resource { kind: 0, amount: 18 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx: 2, days: 60, prereq: Some(1), title: "Оксфордский совет",    hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 3, days: 55, prereq: Some(0), title: "Нефть Персии",         hint: "+18 НФ · +10 КЧ",                rewards: &[Resource { kind: 1, amount: 18 }, Resource { kind: 3, amount: 10 }] },
        FocusDef { idx: 4, days: 55, prereq: Some(0), title: "Экспед. силы (BEF)",   hint: "+260 винт. · +50 арт.",          rewards: &[Rifles(260.0), Artillery(50.0)] },
        FocusDef { idx: 5, days: 50, prereq: Some(4), title: "Имперская конфер.",    hint: "+8% стаб. · +8% подд. войны",    rewards: &[Stab(8.0), WarSup(8.0)] },
    ];
    static OTT: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Реформы младотурок",   hint: "+8% стаб. · +25 ПВ",             rewards: &[Stab(8.0), Pp(25.0)] },
        FocusDef { idx: 1, days: 55, prereq: Some(0), title: "Багдадская ж/д",       hint: "+14 НФ · +10 УГ",                rewards: &[Resource { kind: 1, amount: 14 }, Resource { kind: 0, amount: 10 }] },
        FocusDef { idx: 2, days: 55, prereq: Some(0), title: "Воен. миссия Германии",hint: "+220 винт. · +45 арт. · +20 оп.",rewards: &[Rifles(220.0), Artillery(45.0), ArmyXp(20.0)] },
        FocusDef { idx: 3, days: 60, prereq: Some(1), title: "Универс. Стамбула",    hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 4, days: 50, prereq: Some(2), title: "Османизм и армия",     hint: "+8% подд. войны · +25 ПВ",       rewards: &[WarSup(8.0), Pp(25.0)] },
        FocusDef { idx: 5, days: 55, prereq: Some(2), title: "Щит проливов",         hint: "+35 ПВ · +6% стаб.",             rewards: &[Pp(35.0), Stab(6.0)] },
    ];
    static GENERIC: [FocusDef; 6] = [
        FocusDef { idx: 0, days: 45, prereq: None,    title: "Внутренняя реформа",   hint: "+30 ПВ · +6% стаб.",             rewards: &[Pp(30.0), Stab(6.0)] },
        FocusDef { idx: 1, days: 50, prereq: Some(0), title: "Развитие шахт",        hint: "+12 УГ · +10 ЖЛ",                rewards: &[Resource { kind: 0, amount: 12 }, Resource { kind: 2, amount: 10 }] },
        FocusDef { idx: 2, days: 50, prereq: Some(0), title: "Модернизация армии",   hint: "+180 винт. · +35 арт.",          rewards: &[Rifles(180.0), Artillery(35.0)] },
        FocusDef { idx: 3, days: 60, prereq: Some(1), title: "Научный институт",     hint: "+1 научная ячейка",              rewards: &[ResearchSlot, Pp(15.0)] },
        FocusDef { idx: 4, days: 50, prereq: Some(2), title: "Оборонная доктрина",   hint: "+20 опыта · +6% подд. войны",    rewards: &[ArmyXp(20.0), WarSup(6.0)] },
        FocusDef { idx: 5, days: 55, prereq: Some(2), title: "Государственный займ", hint: "+40 ПВ · +5% стаб.",             rewards: &[Pp(40.0), Stab(5.0)] },
    ];
    match cid {
        0 => &RUS,
        1 => &GER,
        2 => &AUH,
        3 => &FRA,
        4 => &BRI,
        5 => &OTT,
        _ => &GENERIC,
    }
}

pub enum FocusUiAction {
    None,
    Close,
    Start(usize),
}

fn f_txt(text: &str, x: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    draw_text_ex(text, x, y, TextParams { font, font_size: size.round().max(8.0) as u16, color, ..Default::default() });
}

fn f_txt_c(text: &str, cx: f32, y: f32, size: f32, color: Color, font: Option<&Font>) {
    let fsz = size.round().max(8.0) as u16;
    let m = measure_text(text, font, fsz, 1.0);
    draw_text_ex(text, cx - m.width * 0.5, y, TextParams { font, font_size: fsz, color, ..Default::default() });
}

fn f_hit(tap: Option<Vec2>, x: f32, y: f32, w: f32, h: f32) -> bool {
    tap.map(|p| p.x >= x && p.x <= x + w && p.y >= y && p.y <= y + h).unwrap_or(false)
}

pub fn draw_focus_panel(
    cid: usize,
    country: &Country,
    s: f32,
    tap: Option<Vec2>,
    font: Option<&Font>,
) -> FocusUiAction {
    let mut act = FocusUiAction::None;
    let list = focuses_for_country(cid);

    let dx = 10.0 * s;
    let dy = 66.0 * s;
    let dw = 468.0 * s;
    let dh = 340.0 * s;

    draw_rectangle(dx + 3.0 * s, dy + 4.0 * s, dw, dh, Color::from_rgba(0, 0, 0, 128));
    draw_rectangle(dx, dy, dw, dh, Color::from_rgba(14, 18, 22, 248));
    draw_rectangle_lines(dx, dy, dw, dh, 1.8 * s, Color::from_rgba(168, 140, 78, 242));

    draw_rectangle(dx + 2.0 * s, dy + 2.0 * s, dw - 4.0 * s, 26.0 * s, Color::from_rgba(24, 30, 34, 250));
    draw_line(dx, dy + 28.0 * s, dx + dw, dy + 28.0 * s, 1.2 * s, Color::from_rgba(140, 118, 70, 230));
    f_txt(&format!("НАЦ. ФОКУСЫ · {}", country.name), dx + 12.0 * s, dy + 19.5 * s, 13.0 * s, GOLD, font);

    let cx_btn = dx + dw - 30.0 * s;
    draw_rectangle(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, Color::from_rgba(44, 34, 34, 245));
    draw_rectangle_lines(cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s, 1.0 * s, Color::from_rgba(168, 108, 92, 230));
    f_txt_c("X", cx_btn + 12.0 * s, dy + 18.0 * s, 11.5 * s, WHITE, font);
    if f_hit(tap, cx_btn, dy + 4.0 * s, 24.0 * s, 20.0 * s) {
        return FocusUiAction::Close;
    }

    let list_y = dy + 36.0 * s;
    let ch = 44.0 * s;
    let cgap = 5.0 * s;
    let cw = dw - 16.0 * s;

    for (ri, f) in list.iter().enumerate() {
        let cy = list_y + ri as f32 * (ch + cgap);
        let done = (country.focus_done & (1u16 << f.idx)) != 0;
        let running = country.active_focus == Some(f.idx as u8);
        let pre_ok = f.prereq.map(|p| (country.focus_done & (1u16 << p)) != 0).unwrap_or(true);
        let can_start = !done && !running && country.active_focus.is_none() && pre_ok;

        let (bg, brd) = if done {
            (Color::from_rgba(30, 48, 34, 246), Color::from_rgba(104, 206, 118, 235))
        } else if running {
            (Color::from_rgba(24, 46, 56, 248), GOLD)
        } else if can_start {
            (Color::from_rgba(28, 34, 42, 246), Color::from_rgba(148, 162, 178, 225))
        } else {
            (Color::from_rgba(19, 22, 26, 230), Color::from_rgba(58, 64, 72, 200))
        };
        draw_rectangle(dx + 8.0 * s, cy, cw, ch, bg);
        draw_rectangle_lines(dx + 8.0 * s, cy, cw, ch, if running { 1.4 * s } else { 1.0 * s }, brd);

        f_txt(f.title, dx + 16.0 * s, cy + 17.5 * s, 11.8 * s, if done || running || can_start { GOLD } else { GRAY }, font);
        f_txt(f.hint, dx + 16.0 * s, cy + 33.5 * s, 9.6 * s, Color::from_rgba(182, 208, 224, 240), font);

        if running {
            let pct = (country.focus_progress / f.days as f32).clamp(0.0, 1.0);
            draw_rectangle(dx + 16.0 * s, cy + ch - 5.0 * s, cw - 122.0 * s, 3.0 * s, Color::from_rgba(14, 22, 28, 255));
            draw_rectangle(dx + 16.0 * s, cy + ch - 5.0 * s, (cw - 122.0 * s) * pct, 3.0 * s, GOLD);
        }

        let bw = 96.0 * s;
        let bh = 28.0 * s;
        let bx = dx + dw - 16.0 * s - bw;
        let by = cy + (ch - bh) * 0.5;
        let (blbl, bbg, bbrd) = if done {
            ("ГОТОВО".to_string(), Color::from_rgba(32, 54, 36, 235), Color::from_rgba(104, 206, 118, 220))
        } else if running {
            let left = (f.days as f32 - country.focus_progress).max(0.0).ceil() as u32;
            (format!("{} дн.", left), Color::from_rgba(44, 62, 74, 246), GOLD)
        } else if can_start {
            (format!("НАЧАТЬ ({}д)", f.days), Color::from_rgba(48, 86, 54, 248), GOLD)
        } else {
            ("ЗАКРЫТО".to_string(), Color::from_rgba(34, 36, 40, 225), DARKGRAY)
        };
        draw_rectangle(bx, by, bw, bh, bbg);
        draw_rectangle_lines(bx, by, bw, bh, 1.2 * s, bbrd);
        f_txt_c(&blbl, bx + bw * 0.5, by + 18.0 * s, 9.6 * s, if can_start || running { WHITE } else { LIGHTGRAY }, font);
        if can_start && f_hit(tap, bx, by, bw, bh) {
            act = FocusUiAction::Start(f.idx);
        }
    }

    act
}
