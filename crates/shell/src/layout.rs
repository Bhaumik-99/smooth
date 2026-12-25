//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{BarAlign, Density, Dock, Edge, Island};
use smooth_core::layout::{fit_apps, grow, row, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::PILL_H + MARGIN * 2.0 - 4.0;

fn spacing(st: &State) -> (f32, f32) {
    let base_margin = match st.cfg.look.density {
        Density::Compact => 5.0,
        Density::Normal => MARGIN,
        Density::Spacious => 12.0,
    };
    let base_gap = match st.cfg.look.density {
        Density::Compact => 5.0,
        Density::Normal => GAP,
        Density::Spacious => 12.0,
    };
    match st.cfg.bar.dock {
        Dock::Islands => (base_gap, base_margin),
        Dock::Unified => (2.0, base_margin),
        Dock::Full => (2.0, 2.0),
    }
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let (gap, margin) = spacing(st);
    let order = &st.cfg.bar.order;
    let pos = &st.cfg.bar.positions;
    let docked: Vec<Island> = order.iter().copied().filter(|i| !pos.contains_key(i)).collect();
    let floating: Vec<Island> = order.iter().copied().filter(|i| pos.contains_key(i)).collect();
    let mid = docked.iter().position(|i| *i == Island::Pill).unwrap_or(docked.len() / 2);
    let mut items: Vec<_> = docked.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // The apps take what the others leave.
    let n = bar::tasks_for(st, ctx.monitor).len();
    let slot = bar::slot_w(st);
    if docked.contains(&Island::Apps) {
        loop {
            let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + gap).sum();
            let (least, room) = (10.0 + slot, ctx.w - margin * 2.0 - others);
            ctx.apps = fit_apps(n, slot, least, room);
            if ctx.apps >= n.min(4) && room >= least {
                break;
            }
            // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
            let far = |i: &Item<Island>| docked.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
            let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
            items.retain(|i| i.kind != out);
        }
        for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
            i.w = bar::size(st, sh, *ctx, Island::Apps).0;
        }
    } else {
        ctx.apps = fit_apps(n, slot, 10.0 + slot, ctx.w - margin * 2.0);
    }
    let docked_grown = grown.filter(|(i, _)| docked.contains(i));
    let mut placed = row(&items, ctx.w, gap);
    if st.cfg.bar.dock == Dock::Full && docked_grown.is_none() && placed.len() >= 2 {
        // Spread the outer islands gently toward the edges for a full-width taskbar feel.
        let total: f32 = placed.iter().map(|p| p.w).sum::<f32>() + gap * (placed.len() - 1) as f32;
        let extra = (ctx.w - margin * 2.0 - total).max(0.0);
        if extra > 4.0 {
            let mut x = margin;
            let step = extra / (placed.len() - 1) as f32;
            for p in &mut placed {
                p.x = x.round();
                x += p.w + gap + step;
            }
        }
    } else if docked_grown.is_none() && !placed.is_empty() {
        let shift = match st.cfg.bar.align {
            BarAlign::Center => 0.0,
            BarAlign::Left => margin - placed[0].x,
            BarAlign::Right => {
                let last = placed.last().unwrap();
                (ctx.w - margin) - (last.x + last.w)
            }
        };
        if shift.abs() > 0.5 {
            for p in &mut placed {
                p.x = (p.x + shift).round();
            }
        }
    }
    if let Some((i, s)) = docked_grown {
        // A panel stays over its island, and one from the side opens away from the pill.
        let at = docked.iter().position(|o| *o == i).unwrap_or(mid);
        let hold = match at.cmp(&mid) {
            Ordering::Less => 1.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 0.0,
        };
        placed = grow(&placed, i, s.0, hold, ctx.w, gap, margin);
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let bh = bar::bar_h(st);
    let ph = bar::pill_base_h(st);
    let line = if bottom { ctx.h - margin - ph / 2.0 } else { margin + ph / 2.0 };
    let place = |p: Placed<Island>| {
        let rest = if p.kind == Island::Pill { ph } else { bh };
        let h = match docked_grown {
            Some((i, s)) if i == p.kind => s.1,
            _ if p.kind == Island::Pill => bar::size(st, sh, *ctx, Island::Pill).1,
            _ => bh,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + rest / 2.0 - h } else { line - rest / 2.0 }, p.w, h))
    };
    let mut out: Vec<(Island, Rect)> = placed.into_iter().map(place).collect();
    for i in floating {
        let Some(&(rx, ry)) = pos.get(&i) else { continue };
        let (bw, bh_i) = bar::size(st, sh, *ctx, i);
        let (w, h) = match grown {
            Some((g, s)) if g == i => s,
            _ => (bw, bh_i),
        };
        let cx = rx * ctx.w;
        let cy = ry * ctx.h;
        let x = (cx - w / 2.0).clamp(margin, (ctx.w - w - margin).max(margin)).round();
        // When a floating island grows into a panel, expand downward if near the top, upward otherwise.
        let y = if grown.is_some_and(|(g, _)| g == i) {
            if cy < ctx.h * 0.45 {
                (cy - bh_i / 2.0).clamp(margin, (ctx.h - h - margin).max(margin)).round()
            } else {
                (cy + bh_i / 2.0 - h).clamp(margin, (ctx.h - h - margin).max(margin)).round()
            }
        } else {
            (cy - h / 2.0).clamp(margin, (ctx.h - h - margin).max(margin)).round()
        };
        out.push((i, rect(x, y, w, h)));
    }
    out
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::PILL_H;
    let open_up = if from.cy() < ctx.h * 0.4 {
        false
    } else if from.cy() > ctx.h * 0.6 {
        true
    } else {
        st.cfg.bar.edge == Edge::Bottom
    };
    let y = if open_up { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom() + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        st.cfg.bar.order = Island::ALL.to_vec();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
