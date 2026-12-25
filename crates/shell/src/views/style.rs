//! Compact 3-tab UI Style Studio popover opened directly from the bar.
use super::settings::island_name;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::i18n::tr;
use smooth_core::Rect;
use std::rc::Rc;

const W: f32 = 424.0;
const PAD: f32 = 16.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = content_height(st) + PAD * 2.0 + 82.0;
    (W.min(ctx.w - 24.0), h.min(ctx.h - 92.0))
}

fn content_height(st: &State) -> f32 {
    match st.style_tab {
        StyleTab::Look => 10.0 * 62.0 + 82.0 + 2.0 * 44.0 + 16.0,
        StyleTab::Bar => {
            let mut h = 8.0 * 62.0 + 4.0 * 44.0 + 16.0;
            if st.cfg.bar.hide != Hide::Never {
                h += 2.0 * 62.0;
            }
            h
        }
        StyleTab::Islands => {
            let opt = Island::ALL.iter().filter(|i| !i.fixed()).count();
            let active = st.cfg.bar.order.len();
            let reset = if st.cfg.bar.positions.is_empty() { 0.0 } else { 44.0 };
            26.0 + opt.div_ceil(2) as f32 * 44.0 + 12.0 + 26.0 + active as f32 * 44.0 + reset + 16.0
        }
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(34.0);
    ui.icon_button(head.cut_right(32.0).center(30.0, 30.0), g::CLOSE, tr("Close"), Act::Close);
    ui.icon_button(head.cut_right(34.0).center(30.0, 30.0), g::SETTINGS, tr("All settings"), Act::Open(What::Settings(Page::Look)));
    ui.p.icon(g::BRUSH, head.cut_left(22.0), 15.0, c.accent);
    head.cut_left(8.0);
    ui.text(tr("UI style"), head, 16.0, 600, c.text);
    a.cut_top(8.0);
    let tabs = [
        (tr("Look").to_string(), st.style_tab == StyleTab::Look, Act::StyleTab(StyleTab::Look)),
        (tr("Bar").to_string(), st.style_tab == StyleTab::Bar, Act::StyleTab(StyleTab::Bar)),
        (tr("Islands").to_string(), st.style_tab == StyleTab::Islands, Act::StyleTab(StyleTab::Islands)),
    ];
    ui.segments(a.cut_top(34.0), &tabs);
    a.cut_top(8.0);
    ui.out.body = Some((a, content_height(st)));
}

macro_rules! segs {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label.to_string(), $cur == $val, Act::Set(Rc::new(|c: &mut Config| c.$a.$b = $val)))),+]
    };
}

fn pick(ui: &mut Ui, a: &mut Rect, label: &str, items: &[(String, bool, Act)]) {
    ui.text(label, a.cut_top(22.0).inset(4.0, 0.0), 12.0, 600, ui.c.dim);
    ui.segments(a.cut_top(34.0), items);
    a.cut_top(6.0);
}

type Toggle<'a> = (&'a str, bool, fn(&mut Config));

fn toggle_grid(ui: &mut Ui, a: &mut Rect, toggles: &[Toggle]) {
    let c = ui.c;
    for pair in toggles.chunks(2) {
        let cols = a.cut_top(40.0).columns(2, 8.0);
        for ((label, on, f), r) in pair.iter().zip(cols) {
            ui.p.fill(r, 12.0, if *on { c.accent.alpha(0.22) } else { c.card });
            let mut q = r.inset(12.0, 0.0);
            if *on {
                ui.p.icon(g::CHECK, q.cut_right(18.0), 12.0, c.accent);
            }
            ui.text(label, q, 12.5, if *on { 600 } else { 400 }, c.text);
            ui.spot(r, label, 12.0, Act::Set(Rc::new(*f))).role = Role::Toggle(*on);
        }
        a.cut_top(4.0);
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let cfg = &st.cfg;
    let mut a = ui.p.area();

    match st.style_tab {
        StyleTab::Look => {
            pick(ui, &mut a, tr("Theme"), segs!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Auto") => Theme::Auto));
            pick(
                ui,
                &mut a,
                tr("Style preset"),
                segs!(cfg.look.preset, look.preset; tr("Default") => Preset::Default, tr("OLED") => Preset::Oled, tr("Frosted") => Preset::Frosted, tr("Flat") => Preset::Flat, tr("Contrast") => Preset::Contrast),
            );
            pick(ui, &mut a, tr("Background"), segs!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid));

            ui.text(tr("Tint"), a.cut_top(22.0).inset(4.0, 0.0), 12.0, 600, c.dim);
            ui.slider(a.cut_top(34.0), (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            a.cut_top(6.0);

            // Accent colour palette (Auto + 12 rich swatches across 2 rows)
            ui.text(tr("Accent"), a.cut_top(22.0).inset(4.0, 0.0), 12.0, 600, c.dim);
            let cur = cfg.look.accent.clone();
            let palette = [["", "#7aa2f7", "#6366f1", "#a78bfa", "#ec4899", "#f43f5e", "#fb923c"], ["#facc15", "#84cc16", "#4ade80", "#10b981", "#2dd4bf", "#38bdf8", "#e2e8f0"]];
            for row_hex in palette {
                let row = a.cut_top(30.0);
                let cols = row.columns(row_hex.len(), 6.0);
                for (hex, slot) in row_hex.iter().zip(cols) {
                    let r = slot.center(26.0, 26.0);
                    let col = smooth_core::color::Color::parse(hex).unwrap_or(st.accent);
                    ui.p.circle(r.cx(), r.cy(), 10.0, col);
                    if hex.is_empty() {
                        ui.center("A", r, 11.0, 600, smooth_core::color::rgb(0x101014));
                    }
                    if *hex == cur {
                        ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
                    }
                    let v = hex.to_string();
                    let name = if hex.is_empty() { tr("Automatic") } else { hex };
                    ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
                }
            }
            a.cut_top(6.0);

            pick(ui, &mut a, tr("Corners"), segs!(cfg.look.corners, look.corners; tr("Pill shape") => Corners::Pill, tr("Rounded") => Corners::Rounded, tr("Sharp") => Corners::Sharp));
            pick(ui, &mut a, tr("Density"), segs!(cfg.look.density, look.density; tr("Compact") => Density::Compact, tr("Normal") => Density::Normal, tr("Spacious") => Density::Spacious));
            pick(
                ui,
                &mut a,
                tr("Shadow depth"),
                segs!(cfg.look.shadow_level, look.shadow_level; tr("Off") => Shadow::Off, tr("Soft") => Shadow::Soft, tr("Normal") => Shadow::Normal, tr("Deep") => Shadow::Deep),
            );
            pick(ui, &mut a, tr("Size"), segs!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            pick(ui, &mut a, tr("Character"), segs!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            pick(ui, &mut a, tr("Speed"), segs!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));

            a.cut_top(4.0);
            toggle_grid(
                ui,
                &mut a,
                &[
                    (tr("Glass border"), cfg.look.rim, |c| c.look.rim ^= true),
                    (tr("Neutral glass"), cfg.look.mono_glass, |c| c.look.mono_glass ^= true),
                    (tr("Album art tint"), cfg.look.album_colour, |c| c.look.album_colour ^= true),
                    (tr("Scroll long titles"), cfg.look.marquee, |c| c.look.marquee ^= true),
                ],
            );
        }
        StyleTab::Bar => {
            pick(ui, &mut a, tr("Place on the screen"), segs!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            pick(ui, &mut a, tr("Bar layout"), segs!(cfg.bar.dock, bar.dock; tr("Islands") => Dock::Islands, tr("Unified") => Dock::Unified, tr("Full") => Dock::Full));
            pick(ui, &mut a, tr("Bar alignment"), segs!(cfg.bar.align, bar.align; tr("Left") => BarAlign::Left, tr("Center") => BarAlign::Center, tr("Right") => BarAlign::Right));
            pick(ui, &mut a, tr("Bar height"), segs!(cfg.bar.height, bar.height; tr("Slim") => BarHeight::Slim, tr("Normal") => BarHeight::Normal, tr("Tall") => BarHeight::Tall));
            pick(
                ui,
                &mut a,
                tr("Pill when idle"),
                segs!(cfg.bar.pill_idle, bar.pill_idle; tr("Greeting") => PillIdle::Greeting, tr("Minimal") => PillIdle::Minimal, tr("Clock") => PillIdle::Clock, tr("Window") => PillIdle::Window, tr("Search") => PillIdle::Search),
            );
            pick(
                ui,
                &mut a,
                tr("Active indicator"),
                segs!(cfg.bar.indicator, bar.indicator; tr("Pill") => Indicator::Pill, tr("Dot") => Indicator::Dot, tr("Line") => Indicator::Line, tr("Glow") => Indicator::Glow, tr("None") => Indicator::None),
            );
            pick(ui, &mut a, tr("Hide by itself"), segs!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always));

            if cfg.bar.hide != Hide::Never {
                let cur = cfg.bar.reveal_px;
                let items = [
                    (tr("Edge").to_string(), cur <= 16.0, Act::Set(Rc::new(|c| c.bar.reveal_px = 12.0))),
                    (tr("Near").to_string(), cur > 16.0 && cur <= 48.0, Act::Set(Rc::new(|c| c.bar.reveal_px = 36.0))),
                    (tr("Wide").to_string(), cur > 48.0, Act::Set(Rc::new(|c| c.bar.reveal_px = 64.0))),
                ];
                pick(ui, &mut a, tr("Reveal sensitivity"), &items);
                pick(ui, &mut a, tr("Stay visible for"), segs!(cfg.bar.hold_secs, bar.hold_secs; "1 s" => 1, "3 s" => 3, "5 s" => 5, "10 s" => 10));
            }

            pick(ui, &mut a, tr("Clock"), segs!(cfg.general.clock, general.clock; tr("Auto") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));

            a.cut_top(4.0);
            toggle_grid(
                ui,
                &mut a,
                &[
                    (tr("Show seconds"), cfg.bar.show_seconds, |c| c.bar.show_seconds ^= true),
                    (tr("Show date"), cfg.bar.show_date, |c| c.bar.show_date ^= true),
                    (tr("App badges"), cfg.bar.app_badges, |c| c.bar.app_badges ^= true),
                    (tr("Magnify icons"), cfg.bar.magnify, |c| c.bar.magnify ^= true),
                    (tr("Hover previews"), cfg.bar.previews, |c| c.bar.previews ^= true),
                    (tr("On every screen"), cfg.bar.all_screens, |c| c.bar.all_screens ^= true),
                    (tr("Blank area → desktop"), cfg.bar.blank_home, |c| c.bar.blank_home ^= true),
                ],
            );
        }
        StyleTab::Islands => {
            ui.text(tr("Islands"), a.cut_top(24.0).inset(4.0, 0.0), 12.0, 600, c.dim);
            let optional: Vec<Island> = Island::ALL.iter().copied().filter(|i| !i.fixed()).collect();
            for pair in optional.chunks(2) {
                let cols = a.cut_top(40.0).columns(2, 8.0);
                for (i, r) in pair.iter().copied().zip(cols) {
                    let on = cfg.bar.order.contains(&i);
                    ui.p.fill(r, 12.0, if on { c.accent.alpha(0.22) } else { c.card });
                    let mut q = r.inset(12.0, 0.0);
                    if on {
                        ui.p.icon(g::CHECK, q.cut_right(18.0), 12.0, c.accent);
                    }
                    ui.text(island_name(i), q, 12.5, if on { 600 } else { 400 }, c.text);
                    ui.spot(r, island_name(i), 12.0, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) }))).role = Role::Toggle(on);
                }
                a.cut_top(4.0);
            }
            a.cut_top(10.0);
            ui.text(tr("Bar order"), a.cut_top(24.0).inset(4.0, 0.0), 12.0, 600, c.dim);
            let total = cfg.bar.order.len();
            for (idx, i) in cfg.bar.order.iter().copied().enumerate() {
                let r = a.cut_top(40.0).inset(0.0, 2.0);
                ui.p.fill(r, 12.0, c.card);
                let mut q = r.inset(12.0, 0.0);
                let right = q.cut_right(30.0).center(28.0, 28.0);
                q.cut_right(4.0);
                let left = q.cut_right(30.0).center(28.0, 28.0);
                if idx > 0 {
                    ui.icon_button(left, g::LEFT, tr("Move left"), Act::MoveIsland(i, -1));
                }
                if idx + 1 < total {
                    ui.icon_button(right, g::RIGHT, tr("Move right"), Act::MoveIsland(i, 1));
                }
                ui.text(island_name(i), q, 12.5, 400, c.text);
            }
            if !cfg.bar.positions.is_empty() {
                a.cut_top(8.0);
                ui.button(a.cut_top(34.0), Some(g::RESTART), tr("Reset island positions"), Kind::Normal, Act::ResetPositions);
            }
        }
    }
}
