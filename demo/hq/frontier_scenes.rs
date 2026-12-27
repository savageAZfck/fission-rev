// FISSION-REV frontier film (48 s, 4K60): five paired acts covering ten
// frontier modules, with continuous eased motion and crossfaded act changes.
use crate::gfx::*;

pub const T_S1: f32 = 3.0;
pub const T_S2: f32 = 11.0;
pub const T_S3: f32 = 19.0;
pub const T_S4: f32 = 27.0;
pub const T_S5: f32 = 35.0;
pub const T_OUTRO: f32 = 43.0;

const ROSE: Col = [1.00, 0.44, 0.64];
const WARM: Col = [1.00, 0.58, 0.32];
const CYAN: Col = [0.34, 0.88, 0.96];
const FILM_W: f32 = 1920.0;
const FILM_H: f32 = 1080.0;
const GOLD: Col = [0.98, 0.78, 0.30];

// Full-frame layout (logical 1920x1080 space).
const LX: f32 = 44.0;
const LY: f32 = 118.0;
const LW: f32 = 1232.0;
const LH: f32 = 894.0;
const RX: f32 = 1296.0;
const RY: f32 = 118.0;
const RW: f32 = 580.0;
const RH: f32 = 894.0;
const CARD_W: f32 = 590.0;
const CARD_X0: f32 = 62.0;
const CARD_X1: f32 = 666.0;
const CARD_Y: f32 = 194.0;
const CARD_H: f32 = 794.0;
const CROSS: f32 = 0.45;

fn ramp(tl: f32, a: f32, b: f32) -> f32 {
    smoothstep(a, b, tl)
}

fn wrap01(x: f32) -> f32 {
    x - x.floor()
}

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 28.0, y + 28.0, 4.0, 38.0, accent, 1.0);
    c.text(x + 48.0, y + 52.0, 27.0, &pre.f_display, title, 0.5, WHITE, 0.99, Align::Left);
    c.text(x + 48.0, y + 80.0, 10.2, &pre.f_mono, sub, 0.55, MUTED, 0.94, Align::Left);
    c.add_rect(x + 28.0, y + 98.0, w - 56.0, 0.9, accent, 0.30);
}

fn subcard(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, title: &str, sub: &str, accent: Col, tl: f32) {
    c.rrect(x, y, w, h, 14.0, [0.018, 0.032, 0.058], 0.86);
    c.rrect_topglow(x, y, w, h, 14.0, accent, 0.16);
    c.rrect_stroke(x, y, w, h, 14.0, 0.9, accent, 0.42);
    c.add_rect(x + 22.0, y + 24.0, 4.0, 30.0, accent, 0.98);
    c.text(x + 38.0, y + 46.0, 19.0, &pre.f_display, title, 0.7, WHITE, 0.98, Align::Left);
    c.text(x + 38.0, y + 71.0, 9.4, &pre.f_mono, sub, 0.55, MUTED, 0.94, Align::Left);
    c.add_rect(x + 22.0, y + 90.0, w - 44.0, 0.8, accent, 0.24);
    // Slow moving glint along the header rule.
    let gx = x + 24.0 + wrap01(tl * 0.11 + x * 0.0007) * (w - 52.0);
    c.glow(gx, y + 90.0, 25.0, accent, 0.26);
    c.add_rect(gx - 22.0, y + 89.4, 44.0, 1.2, lerp3(accent, WHITE, 0.5), 0.35);
}

fn pill(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32, size: f32) {
    if alpha <= 0.002 {
        return;
    }
    let w = pre.f_mono.width(size, s, 0.35) + 26.0;
    c.rrect(x, y, w, size * 2.35, 8.0, mulc(col, 0.12), 0.88 * alpha);
    c.rrect_stroke(x, y, w, size * 2.35, 8.0, 0.8, col, 0.44 * alpha);
    c.text(x + 13.0, y + size * 1.58, size, &pre.f_mono, s, 0.35, col, 0.97 * alpha, Align::Left);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col, marker: Option<f32>) {
    c.rrect(x, y, w, h, h * 0.5, [0.06, 0.10, 0.15], 0.94);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.34, 0.48, 0.62], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.86);
        c.glow(x + fw.min(w - 2.0), y + h * 0.5, h * 2.2, accent, 0.32);
        c.rrect(x, y, fw.max(h), h * 0.42, h * 0.22, lerp3(accent, WHITE, 0.4), 0.36);
    }
    if let Some(t) = marker {
        let mx = x + w * clamp01(t);
        c.add_rect(mx - 1.2, y - 5.0, 2.4, h + 10.0, WHITE, 0.86);
    }
}

fn plot_curve<F: Fn(f32) -> f32>(c: &mut Canvas, x0: f32, y0: f32, w: f32, h: f32, col: Col, alpha: f32, width: f32, samples: usize, f: F) {
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=samples {
        let u = i as f32 / samples as f32;
        let x = x0 + w * u;
        let y = y0 + h * 0.5 - f(u) * h * 0.45;
        if let Some((px, py)) = prev {
            c.line(px, py, x, y, col, alpha, width);
        }
        prev = Some((x, y));
    }
}

fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    (cx + xr * s, cy + yr * s * 0.42 - z * s * 0.88, yr * 0.55 + z * 0.65)
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(10.0, label, 0.7);
    c.text(x - w, y, 10.0, &pre.f_mono, label, 0.7, MUTED, 0.90 * alpha, Align::Left);
    c.glow(x - w - 16.0, y - 4.0, 8.0, col, 0.55 * alpha);
    c.rrect(x - w - 20.0, y - 8.0, 6.0, 6.0, 1.5, col, 0.96 * alpha);
}

fn tag_line(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32) {
    c.tag(x, y, 10.5, &pre.f_mono, s, col, alpha);
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    // Very soft moving color fields (small enough to stay fast at 4K).
    let ax = 240.0 + 80.0 * (t * 0.11).sin();
    let ay = 180.0 + 40.0 * (t * 0.17).cos();
    c.glow(ax, ay, 230.0, mulc(accent, 0.55), 0.075);
    let bx = FILM_W - 260.0 + 70.0 * (t * 0.09 + 1.4).sin();
    let by = FILM_H - 190.0 + 36.0 * (t * 0.13).cos();
    c.glow(bx, by, 220.0, [0.24, 0.38, 0.72], 0.065);

    // Parallax dust.
    for i in 0..28 {
        let fi = i as f32;
        let x = wrap01(0.13 * fi + 0.021 * fi * fi + t * (0.004 + 0.001 * (i % 3) as f32)) * FILM_W;
        let y = (0.17 * fi * 1.37 + 22.0 * (t * 0.23 + fi).sin()).rem_euclid(FILM_H - 80.0) + 40.0;
        let k = 0.12 + 0.10 * (t * 0.7 + fi * 1.3).sin();
        c.dot(x, y, 1.3 + 0.5 * (i % 2) as f32, [0.72, 0.84, 1.0], k.max(0.03));
    }
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        let x = (s.x + t * 2.2).rem_euclid(FILM_W);
        let y = (s.y + 3.0 * (t * 0.2 + s.phase).sin()).clamp(12.0, FILM_H - 12.0);
        c.glow(x, y, s.rad * 3.2, col, s.bright * tw * 0.48);
    }
    // Low shimmering horizon lines.
    for i in 0..4 {
        let y = 988.0 + i as f32 * 9.0;
        let a = 0.10 + 0.05 * (t * 0.6 + i as f32 * 0.9).sin();
        c.add_rect(44.0, y, 1832.0, 0.6, lerp3(accent, [0.30, 0.48, 0.70], 0.7), a);
    }
}

// ------------------------------------------------------------ receipt rail

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(c: &mut Canvas, pre: &Pre, x: f32, right: f32, y: f32, tl: f32, reveal: f32, row: &RowSpec, accent: Col) {
    let p = ease_out_cubic(((tl - reveal) / 0.52).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -14.0;
    c.rrect(x + slide, y + 13.0, 8.0, 8.0, 2.2, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 23.0, 12.6, &pre.f_medium, row.label, 0.7, [0.64, 0.76, 0.89], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 23.5, 15.2, &pre.f_mono, row.value, 0.35, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 46.0, right - x, 0.7, accent, 0.13 * alpha);
}

#[allow(clippy::too_many_arguments)]
fn draw_receipts(
    c: &mut Canvas,
    pre: &Pre,
    tl: f32,
    accent: Col,
    title: &str,
    subtitle: &str,
    rows: &[RowSpec],
    status: &str,
    progress: f32,
    chip: &str,
    stat_label: &str,
    stat_value: &str,
) {
    c.panel(RX, RY, RW, RH, accent);
    panel_header(c, pre, RX, RY, RW, title, subtitle, accent);
    let x = RX + 28.0;
    let right = RX + RW - 28.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, RY + 114.0 + i as f32 * 54.0, tl, 0.16 + i as f32 * 0.075, row, accent);
    }
    let sy = RY + 652.0;
    c.text(x, sy + 20.0, 18.5, &pre.f_display, status, 0.7, accent, 0.98, Align::Left);
    bar(c, x, sy + 32.0, right - x, 10.0, progress, accent, None);

    // Key metric tile.
    let ky = RY + 708.0;
    c.rrect(x, ky, right - x, 82.0, 11.0, [0.012, 0.024, 0.044], 0.92);
    c.rrect_stroke(x, ky, right - x, 82.0, 11.0, 0.8, accent, 0.30);
    c.text(x + 16.0, ky + 22.0, 8.6, &pre.f_mono, stat_label, 0.55, MUTED, 0.92, Align::Left);
    c.text(x + 16.0, ky + 56.0, 21.0, &pre.f_display, stat_value, 0.8, lerp3(accent, WHITE, 0.42), 0.98, Align::Left);

    // Bottom evidence chip.
    let cy = RY + 808.0;
    c.rrect(x, cy, right - x, 40.0, 9.0, mulc(accent, 0.10), 0.90);
    c.rrect_stroke(x, cy, right - x, 40.0, 9.0, 0.8, accent, 0.38);
    c.text(x + 14.0, cy + 25.0, 9.4, &pre.f_mono, chip, 0.45, [0.86, 0.94, 1.0], 0.94, Align::Left);
    c.text(x, RY + RH - 22.0, 8.8, &pre.f_mono, "FAIL-CLOSED PROOF HARNESS / OFFLINE VERIFY / SHA-256 BOUND", 0.65, DIM, 0.88, Align::Left);
}

// ------------------------------------------------------------ Act 1

fn draw_lifetime(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "LIFETIME REWIND", "16 PINS / 8 RODS / 60 YEARS", accent, tl);
    let fwd = ease_in_out(clamp01(tl / 4.7));
    let rew = ease_in_out(ramp(tl, 4.8, 6.7));
    let tick = 720.0 * fwd - 283.0 * rew;
    let in_rewind = rew * (1.0 - ramp(tl, 6.9, 7.5));
    let cx = x + 244.0;
    let cy = y + 372.0;
    let rot = 0.35 + tl * 0.17 + rew * 0.22;
    c.set_clip(x + 14.0, y + 98.0, w - 28.0, h - 150.0);
    c.glow(cx, cy - 58.0, 165.0, [0.08, 0.22, 0.38], 0.22);
    c.rrect(cx - 150.0, cy - 190.0, 300.0, 372.0, 14.0, [0.015, 0.030, 0.052], 0.62);
    c.rrect_stroke(cx - 150.0, cy - 190.0, 300.0, 372.0, 14.0, 0.8, accent, 0.20);
    // Guide rods.
    for (ix, iy) in [(0usize, 0usize), (1, 0), (0, 1), (1, 1)] {
        let a = iso((ix as f32 - 0.5) * 1.35, (iy as f32 - 0.5) * 1.35, 3.85, cx, cy, 82.0, rot);
        let b = iso((ix as f32 - 0.5) * 1.35, (iy as f32 - 0.5) * 1.35, -0.45, cx, cy, 82.0, rot);
        c.line(a.0, a.1, b.0, b.1, [0.34, 0.62, 0.82], 0.30, 1.2);
    }
    let mut pins: Vec<(f32, f32, f32, usize)> = Vec::new();
    for ix in 0..2 {
        for iy in 0..2 {
            for iz in 0..4 {
                let (sx, sy, d) = iso((ix as f32 - 0.5) * 1.35, (iy as f32 - 0.5) * 1.35, iz as f32 * 0.92, cx, cy, 82.0, rot);
                pins.push((sx, sy, d, ix + iy * 2 + iz * 4));
            }
        }
    }
    pins.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for &(sx, sy, _d, idx) in &pins {
        let heat = (idx % 4) as f32 / 3.0;
        let col = lerp3(accent, WARM, heat * 0.48 + in_rewind * 0.22);
        let pk = 0.60 + 0.40 * pulse(tl + idx as f32 * 0.09, 1.0);
        c.glow(sx, sy - 14.0, 35.0, col, 0.25 + 0.15 * pk);
        c.rrect(sx - 14.0, sy - 28.0, 28.0, 38.0, 6.0, [0.045, 0.08, 0.12], 0.96);
        c.rrect_stroke(sx - 14.0, sy - 28.0, 28.0, 38.0, 6.0, 1.0, col, 0.72);
        c.add_rect(sx - 4.0, sy - 22.0, 8.0, 27.0, lerp3(col, WHITE, 0.36), 0.82 * pk);
    }
    // Quickening/slow wavy pulse between the pin lattice.
    let sweep = wrap01(tl * 0.24);
    let sy = y + 180.0 + sweep * 360.0;
    c.add_rect(cx - 140.0, sy, 280.0, 1.0, lerp3(accent, WHITE, 0.25), 0.20 * (1.0 - (sweep - 0.5).abs() * 1.8).max(0.0));
    c.reset_clip();
    c.tag(x + 30.0, y + 580.0, 9.2, &pre.f_mono, "2x2x4 FUEL PINS / 8 CONTROL RODS", [0.76, 0.92, 1.0], 0.94);

    // Eight control rods (animated smooth).
    let rod_x = x + w - 128.0;
    for r in 0..8 {
        let rr = r as f32;
        let f_fwd = 0.36 + 0.20 * (tl * 0.5 + rr * 0.31).sin() + 0.10 * (1.0 - clamp01(tl / 5.0));
        let f_rew = 0.78 - 0.045 * rr;
        let frac = f_fwd * (1.0 - rew) + f_rew * rew + 0.02 * (tl * 0.8 + rr).sin() * (1.0 - rew);
        let ry = y + 160.0 + rr * 38.0;
        c.text(rod_x - 14.0, ry + 13.0, 8.8, &pre.f_mono, &format!("R{}", r), 0.35, [0.62, 0.86, 0.98], 0.86, Align::Right);
        bar(c, rod_x, ry, 82.0, 8.0, frac, lerp3(accent, A2, in_rewind), None);
    }

    // Timeline.
    let tx = x + 36.0;
    let tw = w - 72.0;
    let ty = y + h - 168.0;
    c.text(tx, ty - 12.0, 9.2, &pre.f_mono, "720 MONTHLY TICKS / 60 YEARS", 0.55, MUTED, 0.90, Align::Left);
    c.text(tx + tw, ty - 12.0, 12.0, &pre.f_mono, &format!("TICK {:03}", tick.round() as i32), 0.5, lerp3(accent, A2, in_rewind), 0.98, Align::Right);
    c.add_rect(tx, ty + 8.0, tw, 0.7, [0.28, 0.42, 0.58], 0.36);
    let cp = tx + tw * 437.0 / 720.0;
    c.add_rect(cp, ty - 2.0, 1.4, 30.0, WARM, 0.75);
    let px = tx + tw * clamp01(tick / 720.0);
    c.glow(px, ty + 8.0, 26.0, lerp3(accent, A2, in_rewind), 0.62);
    c.dot(px, ty + 8.0, 4.0, WHITE, 0.96);
    c.text(cp, ty + 34.0, 8.8, &pre.f_mono, "REWIND 437", 0.4, WARM, 0.94, Align::Center);
    bar(c, tx, ty + 50.0, tw, 10.0, tick / 720.0, lerp3(accent, A2, in_rewind), Some(437.0 / 720.0));
    c.text(x + 34.0, y + h - 24.0, 9.0, &pre.f_mono, "ENERGY DELTA 0 / REWIND DELTA 0 / SNAPSHOTS 0", 0.45, [0.64, 0.88, 0.99], 0.92, Align::Left);
}

fn nl_a(u: f32, tl: f32) -> f32 {
    0.55 * (u * 5.2 + tl * 0.85).sin() + 0.22 * (u * 11.0 - tl * 0.45).sin()
}
fn nl_b(u: f32, tl: f32) -> f32 {
    0.48 * (u * 4.1 - tl * 0.62).cos() + 0.20 * (u * 9.0 + 0.4).sin()
}
fn nl_out(u: f32, tl: f32) -> f32 {
    let a = nl_a(u, tl);
    let b = nl_b(u, tl);
    0.46 * a + 0.36 * b + 0.30 * a * b
}

fn draw_nonlinear(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "NONLINEAR MULTIPHYSICS", "STATE x STATE / EXACT REVERSE + ENTHALPY", accent, tl);
    let inner = w - 68.0;
    let ix = x + 34.0;
    let bw = (inner - 14.0) * 0.5;
    for (k, (lab, col, is_b)) in [("INPUT X", A1, false), ("INPUT Y", WARM, true)].iter().enumerate() {
        let bx = ix + k as f32 * (bw + 14.0);
        let by = y + 110.0;
        c.rrect(bx, by, bw, 128.0, 10.0, [0.012, 0.024, 0.042], 0.80);
        c.rrect_stroke(bx, by, bw, 128.0, 10.0, 0.8, *col, 0.34);
        c.text(bx + 12.0, by + 24.0, 9.0, &pre.f_mono, lab, 0.45, *col, 0.94, Align::Left);
        if *is_b {
            plot_curve(c, bx + 12.0, by + 34.0, bw - 24.0, 78.0, *col, 0.90, 1.5, 90, |u| nl_b(u, tl));
        } else {
            plot_curve(c, bx + 12.0, by + 34.0, bw - 24.0, 78.0, *col, 0.90, 1.5, 90, |u| nl_a(u, tl));
        }
    }
    // Triangular shear coupling.
    let nx0 = x + 118.0;
    let nx1 = x + w - 118.0;
    let ny = y + 278.0;
    c.tag(x + 34.0, ny - 14.0, 9.0, &pre.f_mono, "TRIANGULAR SHEAR / REVERSIBLE COUPLING", [0.86, 0.92, 1.0], 0.90);
    for r in 0..4 {
        let yy = ny + 12.0 + r as f32 * 42.0;
        let col = lerp3(A1, WARM, r as f32 / 3.0 * 0.58);
        c.line(nx0, yy, nx1, yy, col, 0.36, 1.2);
        c.line(nx1, yy, nx0 + 72.0, yy + 42.0, col, 0.22, 1.0);
        for j in 0..3 {
            let u = wrap01(tl * 0.30 + r as f32 * 0.21 + j as f32 * 0.33);
            let px = nx0 + (nx1 - nx0) * u;
            c.glow(px, yy, 9.0, col, 0.30);
            c.dot(px, yy, 3.2, lerp3(col, WHITE, 0.45), 0.90);
        }
        c.dot(nx0, yy, 4.2, col, 0.94);
    }
    c.text(x + w * 0.5, ny + 196.0, 10.0, &pre.f_mono, "STATE X  <->  STATE Y  <->  ENTHALPY", 0.55, [0.84, 0.92, 1.0], 0.94, Align::Center);
    // Output comparison.
    let ox = x + 34.0;
    let oy = y + 486.0;
    let ow = inner;
    c.rrect(ox, oy, ow, 170.0, 10.0, [0.012, 0.024, 0.042], 0.80);
    c.rrect_stroke(ox, oy, ow, 170.0, 10.0, 0.8, accent, 0.32);
    c.text(ox + 12.0, oy + 22.0, 8.8, &pre.f_mono, "NONLINEAR RESPONSE VS LINEAR SUPERPOSITION", 0.45, MUTED, 0.94, Align::Left);
    plot_curve(c, ox + 14.0, oy + 36.0, ow - 28.0, 112.0, WARM, 0.34, 1.1, 110, |u| 0.42 * (nl_a(u, tl) + nl_b(u, tl)));
    plot_curve(c, ox + 14.0, oy + 36.0, ow - 28.0, 112.0, accent, 0.94, 1.8, 110, |u| nl_out(u, tl));
    let px = ox + 14.0 + ow - 28.0 * (0.5 + 0.5 * (tl * 1.1).sin());
    c.glow(px, oy + 92.0, 18.0, accent, 0.32);
    pill(c, pre, x + 34.0, y + 674.0, "SUPERPOSITION FAILS 1", WARM, 0.97, 9.4);
    pill(c, pre, x + 310.0, y + 674.0, "EXACT REVERSE + ENTHALPY", accent, 0.97, 9.4);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "LINEAR COMPANION: ANE 34 / VERILOG 152,087 GATES / 3-PLANE", 0.45, [0.68, 0.88, 0.98], 0.92, Align::Left);
}

fn draw_act1(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A1;
    c.panel(LX, LY, LW, LH, accent);
    c.set_clip(LX + 2.0, LY + 2.0, LW - 4.0, LH - 4.0);
    tag_line(c, pre, LX + 26.0, LY + 44.0, "ACT 01 / TIME + NONLINEAR PHYSICS", [0.76, 0.92, 1.0], 0.94);
    legend(c, pre, LX + LW - 26.0, LY + 44.0, accent, "EXACT REWIND", 1.0);
    draw_lifetime(c, pre, CARD_X0, CARD_Y, CARD_W, CARD_H, tl, accent);
    draw_nonlinear(c, pre, CARD_X1, CARD_Y, CARD_W, CARD_H, tl, WARM);
    c.reset_clip();
    c.rrect_stroke(LX, LY, LW, LH, 16.0, 1.0, accent, 0.48);

    let rows = [
        RowSpec { label: "LIFETIME HORIZON", value: "720 TICKS / 60 YEARS", vcol: [0.78, 0.94, 1.0], vk: 0.96 },
        RowSpec { label: "REWIND CHECKPOINT", value: "TICK 437 / 283 UNCALL", vcol: [0.78, 0.94, 1.0], vk: 0.96 },
        RowSpec { label: "ENERGY / REWIND DELTA", value: "0 / 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "NONLINEAR GATE", value: "STATE x STATE", vcol: WARM, vk: 0.98 },
        RowSpec { label: "SUPERPOSITION WITNESS", value: "FAILS 1", vcol: A4, vk: 0.98 },
        RowSpec { label: "NONLINEAR REVERSE", value: "EXACT / ENTHALPY", vcol: A3, vk: 0.98 },
        RowSpec { label: "TRANSPORT COMPANION", value: "ANE + VERILOG", vcol: A3, vk: 0.98 },
        RowSpec { label: "CORE LANES", value: "74 / 34", vcol: [0.78, 0.94, 1.0], vk: 0.96 },
    ];
    let p = ramp(tl, 0.3, 2.3);
    let status = "FORWARD LIFETIME / NO SNAPSHOTS";
    let prog = clamp01(tl / 7.2);
    draw_receipts(c, pre, tl, accent, "LIFETIME + NONLINEAR", "EXACT REWIND / STATE x STATE PROOF", &rows, status, prog, "VERILOG 340,447 GATES / ANE 74 FIELDS / 3-PLANE PARITY", "PROOF WINDOW", "MAX|DELTA| 0 / 340,447 GATES");
    let _ = p;
}

// ------------------------------------------------------------ Act 2

fn draw_pq_treaty(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "BLIND PQ TREATY", "45 LANES / LAMPORT SHA-256 OTS", accent, tl);
    let cx = x + 150.0;
    let cy = y + 328.0;
    let glow = 0.5 + 0.5 * (tl * 0.9).sin();
    c.glow(cx, cy, 148.0, [0.24, 0.10, 0.36], 0.24);
    c.rrect(cx - 68.0, cy - 132.0, 136.0, 264.0, 18.0, [0.050, 0.074, 0.125], 0.96);
    c.rrect_stroke(cx - 68.0, cy - 132.0, 136.0, 264.0, 18.0, 1.2, accent, 0.82);
    c.rrect(cx - 82.0, cy - 150.0, 164.0, 24.0, 8.0, [0.074, 0.10, 0.17], 0.96);
    c.rrect(cx - 82.0, cy + 126.0, 164.0, 24.0, 8.0, [0.074, 0.10, 0.17], 0.96);
    for i in 0..4 {
        let yy = cy - 104.0 + i as f32 * 58.0;
        c.rrect(cx - 42.0, yy, 84.0, 28.0, 6.0, [0.10, 0.16, 0.23], 0.94);
        c.glow(cx, yy + 14.0, 30.0, A4, 0.22 + 0.10 * glow);
        c.add_rect(cx - 28.0, yy + 12.0, 56.0, 4.0, lerp3(A4, WHITE, 0.30), 0.86);
    }
    let sx = cx + (tl * 0.7).sin() * 64.0;
    c.glow(sx, cy, 30.0, A4, 0.52);
    c.add_rect(sx - 1.3, cy - 136.0, 2.6, 272.0, [1.0, 0.86, 0.52], 0.90);
    c.tag(cx - 68.0, cy + 190.0, 9.0, &pre.f_mono, "SEALED CASK / BLIND OPERATOR", accent, 0.94);

    // Lamport key grid.
    let gx = x + 276.0;
    let gy = y + 140.0;
    let gw = 282.0;
    c.text(gx, gy, 9.0, &pre.f_mono, "LAMPORT KEY / 514 PK LINES", 0.45, [0.92, 0.84, 1.0], 0.94, Align::Left);
    for row in 0..8 {
        for col in 0..13 {
            let on = ((row * 31 + col * 17 + row * col * 5) % 13) < 7;
            let pulse_k = 0.58 + 0.42 * pulse(tl + (row * 11 + col) as f32 * 0.07, 0.9);
            let colr = if on { accent } else { [0.23, 0.19, 0.37] };
            c.rrect(gx + col as f32 * 21.3, gy + 14.0 + row as f32 * 21.3, 17.0, 17.0, 3.5, colr, if on { 0.32 + 0.42 * pulse_k } else { 0.58 });
        }
    }
    // Dismantlement hash chain.
    let by = y + 348.0;
    c.text(gx, by - 12.0, 9.0, &pre.f_mono, "DISMANTLEMENT CHAIN / 3 EVENTS", 0.45, [0.92, 0.84, 1.0], 0.94, Align::Left);
    for i in 0..3 {
        let bx = gx + i as f32 * 94.0;
        let lit = ramp(tl, 1.0 + i as f32 * 1.3, 1.8 + i as f32 * 1.3);
        c.rrect(bx, by, 82.0, 68.0, 9.0, [0.03, 0.045, 0.085], 0.94);
        c.rrect_stroke(bx, by, 82.0, 68.0, 9.0, 0.9, lerp3([0.35, 0.30, 0.48], accent, lit), 0.52 + 0.36 * lit);
        c.glow(bx + 41.0, by + 34.0, 40.0, accent, 0.16 * lit);
        c.text(bx + 12.0, by + 25.0, 10.0, &pre.f_mono, &format!("E{}", i + 1), 0.4, WHITE, 0.95, Align::Left);
        c.add_rect(bx + 12.0, by + 36.0, 54.0, 5.0, accent, 0.24 + 0.68 * lit);
        c.add_rect(bx + 12.0, by + 48.0, 34.0, 5.0, accent, 0.20 + 0.56 * lit);
        if i < 2 {
            c.line(bx + 82.0, by + 34.0, bx + 93.0, by + 34.0, accent, 0.68, 1.5);
        }
    }
    let px = x + 276.0;
    pill(c, pre, px, y + 462.0, "REUSE REJECTED 1", ARED, 0.97, 9.4);
    pill(c, pre, px, y + 508.0, "WRONG KEY COLLISIONS 0", A3, 0.97, 9.4);
    pill(c, pre, px, y + 554.0, "TEMPLATE ABSENT", A4, 0.97, 9.4);
    // Sealed leak-meter.
    let mx = x + 34.0;
    let my = y + 646.0;
    c.text(mx, my, 9.0, &pre.f_mono, "PUBLIC TRANSCRIPT LEAK", 0.45, MUTED, 0.92, Align::Left);
    c.text(x + w - 34.0, my, 10.0, &pre.f_mono, "0 BYTES", 0.45, A3, 0.96, Align::Right);
    bar(c, mx, my + 12.0, w - 68.0, 10.0, 0.0, A3, None);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "45 LANES / 3-EVENT CHAIN / VERILOG 97,051 GATES", 0.4, [0.88, 0.82, 1.0], 0.90, Align::Left);
    let _ = gw;
}

fn draw_tomography(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "SEALED TOMOGRAPHY", "8 VOXELS / 8 SPARSE DETECTORS", accent, tl);
    let cx = x + w * 0.5;
    let cy = y + 322.0;
    let rot = 0.30 + tl * 0.18;
    let div = ramp(tl, 2.6, 3.4);
    c.glow(cx, cy - 14.0, 155.0, [0.06, 0.26, 0.34], 0.22);
    // Detector ring.
    let rx = 232.0;
    let ry = 172.0;
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + 0.25 + tl * 0.05;
        let dx = cx + a.cos() * rx;
        let dy = cy + a.sin() * ry;
        let scan_phase = wrap01(tl * 0.16 + 0.10);
        let da = wrap01((a - 0.25) / std::f32::consts::TAU);
        let dist = (da - scan_phase).abs().min(1.0 - (da - scan_phase).abs());
        let scanning = clamp01(1.0 - dist * 7.0);
        c.line(dx, dy, cx, cy, lerp3([0.28, 0.52, 0.62], accent, scanning), 0.16 + 0.50 * scanning, 1.2 + 0.6 * scanning);
        c.glow(dx, dy, 12.0 + 8.0 * scanning, accent, 0.24 + 0.38 * scanning);
        c.dot(dx, dy, 5.0, lerp3(accent, WHITE, scanning), 0.88);
        c.text(dx + if dx < cx { -14.0 } else { 14.0 }, dy + 4.0, 8.0, &pre.f_mono, &format!("D{}", i), 0.0, MUTED, 0.86, Align::Center);
    }
    // Scanning beam.
    let beam_a = wrap01(tl * 0.16 + 0.10) * std::f32::consts::TAU + 0.25;
    c.line(cx, cy, cx + beam_a.cos() * rx, cy + beam_a.sin() * ry, accent, 0.26, 1.1);
    // Voxels.
    let mut vox: Vec<(f32, f32, f32, usize)> = Vec::new();
    for ix in 0..2 {
        for iy in 0..2 {
            for iz in 0..2 {
                let (sx, sy, d) = iso((ix as f32 - 0.5) * 1.15, (iy as f32 - 0.5) * 1.15, iz as f32, cx, cy + 22.0, 76.0, rot);
                vox.push((sx, sy, d, ix + iy * 2 + iz * 4));
            }
        }
    }
    vox.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for &(sx, sy, _d, idx) in &vox {
        let diverted = idx == 2;
        let base_col = lerp3(accent, A3, (idx as f32 / 7.0) * 0.44);
        let col = lerp3(base_col, ARED, if diverted { div } else { 0.0 });
        let pk = 0.55 + 0.45 * pulse(tl + idx as f32 * 0.11, 1.2);
        c.glow(sx, sy - 8.0, 44.0, col, if diverted { 0.22 + 0.20 * div * pk } else { 0.20 });
        c.rrect(sx - 26.0, sy - 32.0, 52.0, 48.0, 8.0, [0.035, 0.070, 0.088], 0.95);
        c.rrect_stroke(sx - 26.0, sy - 32.0, 52.0, 48.0, 8.0, 1.0, col, 0.74);
        c.add_rect(sx - 11.0, sy - 25.0, 22.0, 34.0, lerp3(col, WHITE, 0.30), 0.42 + 0.22 * pk);
        if diverted && div > 0.01 {
            c.add_rect(sx - 16.0, sy - 15.0, 32.0, 2.8, ARED, 0.96 * div);
            c.add_rect(sx - 1.4, sy - 30.0, 2.8, 32.0, ARED, 0.96 * div);
        }
    }
    let bx = cx;
    let by = cy + 4.0;
    c.brackets(bx, by, 176.0, lerp3(accent, ARED, div), 0.30 + 0.42 * div, 18.0, 1.5);
    // Status caption crossfade.
    let cap_y = y + 562.0;
    c.text(cx, cap_y, 10.0, &pre.f_mono, "INVERSE SHEAR / 8 VOXELS", 0.45, accent, 0.95 * (1.0 - div), Align::Center);
    c.text(cx, cap_y, 10.0, &pre.f_mono, "DIVERSION DETECTED / PIN 2", 0.45, [1.0, 0.68, 0.60], 0.96 * div, Align::Center);

    // Reconstruction error comparison.
    let ex = x + 34.0;
    let ew = w - 68.0;
    let ey = y + 604.0;
    c.rrect(ex, ey, ew, 122.0, 10.0, [0.012, 0.024, 0.042], 0.78);
    c.rrect_stroke(ex, ey, ew, 122.0, 10.0, 0.8, accent, 0.28);
    c.text(ex + 14.0, ey + 22.0, 8.8, &pre.f_mono, "RECONSTRUCTION ERROR", 0.45, MUTED, 0.92, Align::Left);
    c.text(ex + 14.0, ey + 54.0, 9.2, &pre.f_mono, "VALID", 0.45, A3, 0.94, Align::Left);
    bar(c, ex + 84.0, ey + 42.0, ew - 166.0, 10.0, 0.02, A3, None);
    c.text(ex + ew - 14.0, ey + 54.0, 10.0, &pre.f_mono, "0", 0.45, A3, 0.96, Align::Right);
    c.text(ex + 14.0, ey + 92.0, 9.2, &pre.f_mono, "DIVERTED", 0.45, ARED, 0.94, Align::Left);
    bar(c, ex + 84.0, ey + 80.0, ew - 166.0, 10.0, 0.10 + 0.34 * div, ARED, None);
    c.text(ex + ew - 14.0, ey + 92.0, 10.0, &pre.f_mono, &format!("{:.1} / PIN 2", 0.4 + 3.6 * div), 0.45, ARED, 0.96, Align::Right);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "VALID ERROR 0 / DIVERTED ERROR 4 -> PIN 2 / REWIND 0", 0.4, [0.68, 0.94, 0.96], 0.92, Align::Left);
}

fn draw_act2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A2;
    c.panel(LX, LY, LW, LH, accent);
    c.set_clip(LX + 2.0, LY + 2.0, LW - 4.0, LH - 4.0);
    tag_line(c, pre, LX + 26.0, LY + 44.0, "ACT 02 / BLIND VERIFY + SEALED IMAGING", [0.94, 0.84, 1.0], 0.94);
    legend(c, pre, LX + LW - 26.0, LY + 44.0, accent, "ZERO LEAK", 1.0);
    draw_pq_treaty(c, pre, CARD_X0, CARD_Y, CARD_W, CARD_H, tl, accent);
    draw_tomography(c, pre, CARD_X1, CARD_Y, CARD_W, CARD_H, tl, CYAN);
    c.reset_clip();
    c.rrect_stroke(LX, LY, LW, LH, 16.0, 1.0, accent, 0.48);

    let rows = [
        RowSpec { label: "PQ KERNEL FIELDS", value: "45", vcol: [0.94, 0.84, 1.0], vk: 0.96 },
        RowSpec { label: "SIGNATURE", value: "LAMPORT SHA-256", vcol: [0.94, 0.84, 1.0], vk: 0.96 },
        RowSpec { label: "ONE-TIME REUSE", value: "REJECTED", vcol: A3, vk: 0.98 },
        RowSpec { label: "DISMANTLEMENT CHAIN", value: "3 EVENTS", vcol: [0.94, 0.84, 1.0], vk: 0.96 },
        RowSpec { label: "PUBLIC TEMPLATE", value: "ABSENT", vcol: A4, vk: 0.98 },
        RowSpec { label: "TOMOGRAPHY", value: "8 VOXELS / 8 DETECTORS", vcol: [0.76, 0.94, 1.0], vk: 0.96 },
        RowSpec { label: "VALID ERROR", value: "0", vcol: A3, vk: 0.98 },
        RowSpec { label: "DIVERTED ERROR", value: "4 -> PIN 2", vcol: ARED, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
    ];
    let status = "DIVERSION DETECTED / PROOF VERIFIED";
    draw_receipts(c, pre, tl, accent, "TREATY + TOMOGRAPHY", "LAMPORT OTS / INVERSE SHEAR / THREE-PLANE", &rows, status, clamp01(tl / 7.2), "PQ 97,051 GATES / TOMOGRAPHY 103,104 GATES / 3-PLANE PARITY", "SEALED VERDICT", "ZERO LEAK / PIN 2 DETECTED");
}

// ------------------------------------------------------------ Act 3

fn draw_autopilot(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "SAFE AUTOPILOT", "40 LANES / 4 FAULT SCENARIOS", accent, tl);
    let prot = ramp(tl, 2.3, 3.8);
    let faults = ["STUCK ROD", "SENSOR SPOOF", "COOLANT LOSS", "DEMAND SURGE"];
    let tw = 258.0;
    let th = 132.0;
    for i in 0..4 {
        let col = i % 2;
        let row = i / 2;
        let tx = x + 32.0 + col as f32 * (tw + 14.0);
        let ty = y + 112.0 + row as f32 * (th + 14.0);
        let fc = lerp3(ARED, A3, prot);
        let pk = 0.72 + 0.28 * pulse(tl + i as f32 * 0.3, 0.9);
        c.rrect(tx, ty, tw, th, 11.0, [0.02, 0.038, 0.062], 0.92);
        c.rrect_stroke(tx, ty, tw, th, 11.0, 0.9, fc, 0.50 + 0.24 * pk);
        c.glow(tx + 42.0, ty + 66.0, 42.0, fc, 0.18);
        for k in 0..4 {
            let bh = 10.0 + 10.0 * ((k + i) % 3) as f32 + 5.0 * (tl * 1.4 + k as f32 + i as f32).sin().abs();
            c.add_rect(tx + 22.0 + k as f32 * 8.0, ty + 84.0 - bh, 4.0, bh, fc, 0.82);
        }
        c.text(tx + 76.0, ty + 42.0, 10.6, &pre.f_mono, &format!("F{}  {}", i + 1, faults[i]), 0.35, WHITE, 0.96, Align::Left);
        c.text(tx + 76.0, ty + 67.0, 9.2, &pre.f_mono, "UNSAFE COMMIT", 0.35, ARED, 0.96 * (1.0 - prot), Align::Left);
        c.text(tx + 76.0, ty + 67.0, 9.2, &pre.f_mono, "ENVELOPE HOLD", 0.35, A3, 0.96 * prot, Align::Left);
        c.add_rect(tx + 18.0, ty + 102.0, tw - 36.0, 0.8, fc, 0.25);
        // Smooth check / cross morph.
        let gx = tx + tw - 38.0;
        let gy = ty + 46.0;
        c.line(gx, gy, gx + 8.0, gy + 9.0, A3, 0.96 * prot, 2.0);
        c.line(gx + 8.0, gy + 9.0, gx + 22.0, gy - 11.0, A3, 0.96 * prot, 2.0);
        c.line(gx + 2.0, gy - 10.0, gx + 20.0, gy + 10.0, ARED, 0.96 * (1.0 - prot), 2.0);
        c.line(gx + 2.0, gy + 10.0, gx + 20.0, gy - 10.0, ARED, 0.96 * (1.0 - prot), 2.0);
    }
    // Comparison cards.
    let by = y + 416.0;
    let bw = tw;
    for (i, (lab, big, sub, col)) in [
        ("NEGATIVE CONTROL", "4", "UNSAFE COMMITS", ARED),
        ("PROTECTED", "0", "UNSAFE / 16 SAFE", A3),
    ].iter().enumerate() {
        let bx = x + 32.0 + i as f32 * (bw + 14.0);
        c.rrect(bx, by, bw, 126.0, 11.0, [0.014, 0.028, 0.05], 0.88);
        c.rrect_stroke(bx, by, bw, 126.0, 11.0, 0.8, *col, 0.36);
        c.text(bx + 16.0, by + 24.0, 8.8, &pre.f_mono, lab, 0.45, *col, 0.94, Align::Left);
        c.text(bx + 16.0, by + 94.0, 54.0, &pre.f_display, big, 0.6, *col, 0.98, Align::Left);
        c.text(bx + 100.0, by + 86.0, 9.4, &pre.f_mono, sub, 0.4, [0.82, 0.90, 1.0], 0.92, Align::Left);
        bar(c, bx + 100.0, by + 60.0, bw - 122.0, 10.0, if i == 0 { 0.30 } else { 0.95 }, *col, None);
        if i == 1 {
            c.glow(bx + bw - 18.0, by + 26.0, 22.0, A3, 0.34 * prot);
        }
    }
    pill(c, pre, x + 32.0, by + 146.0, "2 SCRAMS", A4, 0.97, 9.4);
    pill(c, pre, x + 174.0, by + 146.0, "1 SENSOR REJECT", accent, 0.97, 9.4);
    pill(c, pre, x + 364.0, by + 146.0, "1 LOAD SHED", A3, 0.97, 9.4);
    // Bottom summary strip fills the frame with the signed-alibi evidence.
    c.rrect(x + 32.0, y + 624.0, w - 64.0, 104.0, 11.0, [0.012, 0.024, 0.042], 0.80);
    c.rrect_stroke(x + 32.0, y + 624.0, w - 64.0, 104.0, 11.0, 0.8, accent, 0.28);
    c.text(x + 48.0, y + 650.0, 8.8, &pre.f_mono, "SIGNED ALIBI / 16 SAFE COMMITS / 0 UNSAFE", 0.45, MUTED, 0.92, Align::Left);
    c.text(x + 48.0, y + 684.0, 17.0, &pre.f_mono, "4 SCENARIOS -> PROTECTED ENVELOPE", 0.45, [0.84, 1.0, 0.92], 0.97, Align::Left);
    c.text(x + 48.0, y + 712.0, 8.8, &pre.f_mono, "SHA-256 CHAIN + HMAC VERIFIED / TAMPER REJECTED", 0.45, [0.72, 0.96, 0.84], 0.92, Align::Left);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "ALIBI: SHA-256 CHAIN + HMAC VERIFIED / TAMPER REJECTED", 0.45, [0.72, 0.96, 0.84], 0.92, Align::Left);
}

fn draw_archaeology(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "NEUTRON ARCHAEOLOGY", "8 BINS / BLIND DEPLETION SOLVER", accent, tl);
    let truth = [0.34f32, 0.52, 0.68, 0.82, 0.72, 0.58, 0.42, 0.28];
    let noisy = [0.58f32, 0.30, 0.90, 0.55, 0.92, 0.30, 0.70, 0.12];
    let progress = ease_in_out(ramp(tl, 1.5, 5.1));
    let base = y + 502.0;
    let maxh = 322.0;
    let x0 = x + 54.0;
    let slot = 61.0;
    for g in 0..=4 {
        let yy = base - maxh * g as f32 / 4.0;
        c.add_rect(x0 - 10.0, yy, 486.0, 0.7, [0.26, 0.40, 0.54], 0.16);
        c.text(x0 - 18.0, yy + 4.0, 8.0, &pre.f_mono, &format!("{:.1}", g as f32 * 0.25), 0.0, DIM, 0.80, Align::Right);
    }
    c.add_rect(x0 - 10.0, base, 486.0, 1.2, [0.34, 0.50, 0.64], 0.55);
    let mut diff = 0.0f32;
    for i in 0..8 {
        let bx = x0 + i as f32 * slot;
        let tv = truth[i];
        let ev = tv + (noisy[i] - tv) * (1.0 - progress);
        diff += (ev - tv).abs();
        let th = tv * maxh;
        c.rrect_stroke(bx, base - th, 40.0, th, 5.0, 0.9, [0.72, 0.82, 0.94], 0.46);
        let eh = ev.max(0.0) * maxh;
        let col = lerp3(WARM, A3, progress);
        c.rrect(bx, base - eh, 40.0, eh, 5.0, col, 0.34 + 0.46 * progress);
        c.rrect_topglow(bx, base - eh, 40.0, eh, 5.0, col, 0.22);
        c.add_rect(bx, base - eh, 40.0, 2.0, lerp3(col, WHITE, 0.45), 0.78);
        c.rrect(bx + 14.0, y + 136.0, 12.0, 10.0, 2.5, [0.10, 0.16, 0.22], 0.92);
        c.rrect_stroke(bx + 14.0, y + 136.0, 12.0, 10.0, 2.5, 0.8, A3, 0.62);
        c.text(bx + 20.0, base + 23.0, 8.8, &pre.f_mono, &format!("{}", i + 1), 0.0, MUTED, 0.88, Align::Center);
    }
    let err = (diff * 33.2).round() as i32;
    c.text(x + 34.0, y + 124.0, 9.0, &pre.f_mono, "TRUTH LANES LOCKED / ESTIMATE OVERLAY", 0.45, [0.78, 0.94, 1.0], 0.92, Align::Left);
    c.text(x + w - 34.0, y + 126.0, 15.0, &pre.f_mono, &format!("ERR {:02}", err), 0.5, lerp3(WARM, A3, progress), 0.98, Align::Right);
    let cap_y = y + 584.0;
    let done = ramp(tl, 4.9, 5.5);
    c.text(x + 34.0, cap_y, 10.5, &pre.f_mono, "BLIND SOLVER RUNNING / NOISY BOUND 6", 0.45, WARM, 0.95 * (1.0 - done), Align::Left);
    c.text(x + 34.0, cap_y, 10.5, &pre.f_mono, "BLIND ERROR 62 -> 0", 0.45, A3, 0.96 * done, Align::Left);
    pill(c, pre, x + 34.0, y + 614.0, "NOISY BOUND 6", A4, 0.97, 9.4);
    pill(c, pre, x + 200.0, y + 614.0, "TRUTH LANES UNTOUCHED", accent, 0.97, 9.4);
    c.rrect(x + 34.0, y + 682.0, w - 68.0, 78.0, 10.0, [0.012, 0.024, 0.042], 0.78);
    c.rrect_stroke(x + 34.0, y + 682.0, w - 68.0, 78.0, 10.0, 0.8, accent, 0.26);
    c.text(x + 48.0, y + 706.0, 8.8, &pre.f_mono, "SOLVER READS ONLY ISOTOPE / ESTIMATE LANES", 0.45, MUTED, 0.92, Align::Left);
    c.text(x + 48.0, y + 736.0, 13.0, &pre.f_mono, "8 BINS / ERROR 62 -> 0 / BOUND 6 / REWIND 0", 0.45, [0.74, 0.96, 0.82], 0.96, Align::Left);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "NOISY BOUND 6 / TRUTH ISOLATION / EXACT INVERSE", 0.4, [0.76, 0.92, 1.0], 0.90, Align::Left);
}

fn draw_act3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A3;
    c.panel(LX, LY, LW, LH, accent);
    c.set_clip(LX + 2.0, LY + 2.0, LW - 4.0, LH - 4.0);
    tag_line(c, pre, LX + 26.0, LY + 44.0, "ACT 03 / SAFE CONTROL + HIDDEN HISTORY", [0.84, 1.0, 0.92], 0.94);
    legend(c, pre, LX + LW - 26.0, LY + 44.0, accent, "FAIL-CLOSED", 1.0);
    draw_autopilot(c, pre, CARD_X0, CARD_Y, CARD_W, CARD_H, tl, accent);
    draw_archaeology(c, pre, CARD_X1, CARD_Y, CARD_W, CARD_H, tl, GOLD);
    c.reset_clip();
    c.rrect_stroke(LX, LY, LW, LH, 16.0, 1.0, accent, 0.48);

    let rows = [
        RowSpec { label: "AUTOPILOT FIELDS", value: "40", vcol: [0.86, 1.0, 0.92], vk: 0.96 },
        RowSpec { label: "FAULT SCENARIOS", value: "4", vcol: [0.86, 1.0, 0.92], vk: 0.96 },
        RowSpec { label: "NEGATIVE CONTROL", value: "4 UNSAFE", vcol: ARED, vk: 0.98 },
        RowSpec { label: "PROTECTED", value: "0 UNSAFE / 16 SAFE", vcol: A3, vk: 0.98 },
        RowSpec { label: "SCRAMS / REJECTS", value: "2 / 1 / 1 SHED", vcol: [0.86, 1.0, 0.92], vk: 0.96 },
        RowSpec { label: "ALIBI CHAIN", value: "SHA-256 + HMAC", vcol: A3, vk: 0.98 },
        RowSpec { label: "ARCHAEOLOGY BINS", value: "8", vcol: [0.98, 0.88, 0.62], vk: 0.96 },
        RowSpec { label: "BLIND ERROR", value: "62 -> 0", vcol: A3, vk: 0.98 },
        RowSpec { label: "NOISY BOUND / REWIND", value: "6 / 0", vcol: A4, vk: 0.98 },
    ];
    let status = "ENVELOPE PROTECTED / HISTORY RECOVERED";
    draw_receipts(c, pre, tl, accent, "AUTOPILOT + ARCHAEOLOGY", "ZERO UNSAFE COMMITS / BLIND INVERSION", &rows, status, clamp01(tl / 7.2), "AUTOPILOT 58,300 GATES / ARCHAEOLOGY 26,553 GATES / 3-PLANE", "SAFETY ENVELOPE", "0 UNSAFE / ERROR 62 -> 0");
}

// ------------------------------------------------------------ Act 4

fn draw_mesh_pq(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "BYZANTINE PQ MESH", "5 SHARDS x 32 = 160 ASSEMBLIES", accent, tl);
    let sx0 = x + 30.0;
    let sw = 96.0;
    let gap = 12.0;
    let sy = y + 118.0;
    let sh = 306.0;
    for k in 0..5 {
        let sx = sx0 + k as f32 * (sw + gap);
        let compromised = k == 2;
        let beat = 0.5 + 0.5 * (tl * 1.3 + k as f32 * 0.5).sin();
        let col = if compromised { ARED } else { lerp3(accent, [0.55, 0.58, 0.40], 0.35 - 0.22 * beat) };
        c.rrect(sx, sy, sw, sh, 10.0, [0.022, 0.038, 0.060], 0.92);
        c.rrect_stroke(sx, sy, sw, sh, 10.0, 0.9, col, 0.46 + 0.22 * beat);
        c.glow(sx + sw * 0.5, sy + 16.0, 40.0, col, 0.10 + 0.10 * beat);
        c.text(sx + 10.0, sy + 27.0, 10.4, &pre.f_mono, &format!("S{}", k), 0.35, WHITE, 0.96, Align::Left);
        for r in 0..8 {
            for cix in 0..4 {
                let on = ((r * 5 + cix * 3 + k * 7) % 9) < 6;
                let pulse_v = 0.5 + 0.5 * (tl * 1.7 + k as f32 * 0.7 + r as f32 * 0.29 + cix as f32 * 0.17).sin();
                let cc = if compromised { ARED } else { accent };
                c.rrect(sx + 14.0 + cix as f32 * 17.0, sy + 44.0 + r as f32 * 18.0, 13.0, 13.0, 2.8, cc, if on { 0.30 + 0.46 * pulse_v } else { 0.15 });
            }
        }
        if compromised {
            c.glow(sx + sw * 0.5, sy + 190.0, 38.0, ARED, 0.24);
            c.text(sx + sw * 0.5, sy + 202.0, 30.0, &pre.f_display, "X", 0.0, ARED, 0.95, Align::Center);
            c.text(sx + sw * 0.5, sy + 244.0, 8.4, &pre.f_mono, "REJECT", 0.35, ARED, 0.95, Align::Center);
        } else {
            c.line(sx + sw * 0.5 - 12.0, sy + 180.0, sx + sw * 0.5 - 4.0, sy + 189.0, A3, 0.88, 1.7);
            c.line(sx + sw * 0.5 - 4.0, sy + 189.0, sx + sw * 0.5 + 13.0, sy + 172.0, A3, 0.88, 1.7);
            c.text(sx + sw * 0.5, sy + 252.0, 8.0, &pre.f_mono, "SIG OK", 0.3, A3, 0.90, Align::Center);
        }
        if k < 4 {
            let ax = sx + sw + 2.0;
            c.add_rect(ax, sy + 146.0, 8.0, 1.4, accent, 0.65);
            c.text(ax + 4.0, sy + 138.0, 7.2, &pre.f_mono, "0", 0.0, MUTED, 0.86, Align::Center);
        }
    }
    // Quorum votes.
    let qy = y + 474.0;
    c.text(x + 34.0, qy, 9.4, &pre.f_mono, "QUORUM 3-OF-5 / HONEST 4 / COMPROMISED 1", 0.45, [0.96, 0.88, 0.66], 0.94, Align::Left);
    let vx0 = x + w - 190.0;
    for k in 0..5 {
        let vx = vx0 + k as f32 * 31.0;
        let col = if k == 2 { ARED } else { A3 };
        c.rrect(vx, qy - 15.0, 22.0, 22.0, 5.0, mulc(col, 0.18), 0.95);
        c.rrect_stroke(vx, qy - 15.0, 22.0, 22.0, 5.0, 0.9, col, 0.68);
        c.dot(vx + 11.0, qy - 4.0, 3.2, col, 0.96);
    }
    let seam_y = y + 532.0;
    c.text(x + 34.0, seam_y, 9.0, &pre.f_mono, "SEAM CONTINUITY / TRANSLATION-INVARIANT SHARDS", 0.45, MUTED, 0.92, Align::Left);
    let seam = 0.72 + 0.16 * (tl * 0.6).sin();
    bar(c, x + 34.0, seam_y + 14.0, w - 68.0, 12.0, seam, accent, None);
    pill(c, pre, x + 34.0, y + 604.0, "SEAM DELTA 0", A3, 0.97, 9.4);
    pill(c, pre, x + 204.0, y + 604.0, "TAMPER + REPLAY REJECTED", ARED, 0.97, 9.4);
    pill(c, pre, x + 34.0, y + 650.0, "LOST-LINK RECONCILE 1", A4, 0.97, 9.4);
    c.rrect(x + 34.0, y + 700.0, w - 68.0, 62.0, 10.0, [0.012, 0.024, 0.042], 0.76);
    c.rrect_stroke(x + 34.0, y + 700.0, w - 68.0, 62.0, 10.0, 0.8, accent, 0.24);
    c.text(x + 50.0, y + 738.0, 12.5, &pre.f_mono, "5 SHARDS / 160 CELLS / SEAM 0 / REWIND 0", 0.45, [0.98, 0.90, 0.70], 0.95, Align::Left);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "3-OF-5 QUORUM / TAMPER + REPLAY REJECTED / RECONCILE 1", 0.4, [0.98, 0.90, 0.70], 0.90, Align::Left);
}

fn draw_passport(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "NUCLEAR MATERIAL PASSPORT", "8 ASSEMBLIES / 5 LIFECYCLE STAGES", accent, tl);
    let cw = 254.0;
    let chh = 124.0;
    let gx = 16.0;
    let gy = 10.0;
    let ox = x + 30.0;
    let oy = y + 112.0;
    let clone_p = ramp(tl, 2.5, 3.3);
    let stages_global = ease_in_out(clamp01((tl - 0.3) / 5.6)) * 5.0;
    for i in 0..8 {
        let col = i % 2;
        let row = i / 2;
        let cx = ox + col as f32 * (cw + gx);
        let cy = oy + row as f32 * (chh + gy);
        let is_clone = i == 3;
        let cp = if is_clone { clone_p } else { 0.0 };
        let is_invalid = i == 5;
        let ip = if is_invalid { ramp(tl, 3.6, 4.4) } else { 0.0 };
        let cc = lerp3(accent, ARED, cp.max(ip));
        c.rrect(cx, cy, cw, chh, 9.0, [0.02, 0.036, 0.060], 0.90);
        c.rrect_stroke(cx, cy, cw, chh, 9.0, 0.8, cc, 0.42 + 0.30 * cp.max(ip));
        c.text(cx + 12.0, cy + 23.0, 9.4, &pre.f_mono, &format!("ASSEMBLY A{}", i), 0.35, WHITE, 0.95, Align::Left);
        for b in 0..10 {
            let bh = 9.0 + (((i * 7 + b * 13) % 17) as f32) * 1.15;
            c.rrect(cx + 14.0 + b as f32 * 10.0, cy + 58.0 - bh * 0.5, 5.6, bh, 2.2, cc, 0.44 + 0.25 * (((i + b) % 3) == 0) as u8 as f32);
        }
        let st = (stages_global + i as f32 * 0.14).min(5.0);
        for d in 0..5 {
            let xx = cx + 14.0 + d as f32 * 20.0;
            let on = ((st - d as f32).clamp(0.0, 1.0)).max(if (d as f32) < st { 0.0 } else { 0.0 });
            c.rrect(xx, cy + 78.0, 15.0, 11.0, 3.0, [0.15, 0.23, 0.31], 0.64);
            c.rrect(xx, cy + 78.0, 15.0 * on, 11.0, 3.0, A3, 0.88 * on + 0.02);
        }
        c.text(cx + 14.0, cy + 110.0, 7.8, &pre.f_mono, "FP / 5 STAGES", 0.35, MUTED, 0.88, Align::Left);
        c.text(cx + cw - 12.0, cy + 23.0, 7.8, &pre.f_mono, "OK", 0.3, A3, 0.90 * (1.0 - cp), Align::Right);
        if cp > 0.01 {
            c.text(cx + cw - 12.0, cy + 23.0, 7.8, &pre.f_mono, "CLONE REJECTED", 0.3, ARED, 0.96 * cp, Align::Right);
            c.line(cx + cw - 36.0, cy + 48.0, cx + cw - 20.0, cy + 64.0, ARED, 0.95 * cp, 2.0);
            c.line(cx + cw - 36.0, cy + 64.0, cx + cw - 20.0, cy + 48.0, ARED, 0.95 * cp, 2.0);
        }
        if ip > 0.01 {
            c.text(cx + cw - 12.0, cy + 23.0, 7.8, &pre.f_mono, "INVALID", 0.3, ARED, 0.94 * ip, Align::Right);
            c.line(cx + cw - 32.0, cy + 56.0, cx + cw - 12.0, cy + 56.0, ARED, 0.95 * ip, 2.0);
        }
    }
    pill(c, pre, x + 30.0, y + 664.0, "CLONE REJECTED 1", ARED, 0.97, 9.0);
    pill(c, pre, x + 194.0, y + 664.0, "INVALID TRANSITION 1", ARED, 0.97, 9.0);
    pill(c, pre, x + 394.0, y + 664.0, "RECONCILE 1", A3, 0.97, 9.0);
    c.rrect(x + 30.0, y + 712.0, w - 60.0, 56.0, 10.0, [0.012, 0.024, 0.042], 0.76);
    c.rrect_stroke(x + 30.0, y + 712.0, w - 60.0, 56.0, 10.0, 0.8, accent, 0.24);
    c.text(x + 46.0, y + 746.0, 11.8, &pre.f_mono, "8 ASSEMBLIES / 5 STAGES / IMMUTABLE FINGERPRINTS", 0.45, [0.70, 0.95, 1.0], 0.95, Align::Left);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "CLONE + INVALID TRANSITION REJECTED / OFFLINE LOST-LINK RECONCILE", 0.4, [0.68, 0.94, 1.0], 0.90, Align::Left);
}

fn draw_act4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A4;
    c.panel(LX, LY, LW, LH, accent);
    c.set_clip(LX + 2.0, LY + 2.0, LW - 4.0, LH - 4.0);
    tag_line(c, pre, LX + 26.0, LY + 44.0, "ACT 04 / DISTRIBUTED MESH + MATERIAL ORIGIN", [0.99, 0.91, 0.72], 0.94);
    legend(c, pre, LX + LW - 26.0, LY + 44.0, accent, "QUORUM", 1.0);
    draw_mesh_pq(c, pre, CARD_X0, CARD_Y, CARD_W, CARD_H, tl, accent);
    draw_passport(c, pre, CARD_X1, CARD_Y, CARD_W, CARD_H, tl, CYAN);
    c.reset_clip();
    c.rrect_stroke(LX, LY, LW, LH, 16.0, 1.0, accent, 0.48);

    let rows = [
        RowSpec { label: "MESH SHARDS", value: "5 x 32 = 160", vcol: [0.98, 0.90, 0.70], vk: 0.96 },
        RowSpec { label: "SEAM MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "QUORUM", value: "3 OF 5", vcol: [0.98, 0.90, 0.70], vk: 0.96 },
        RowSpec { label: "COMPROMISED SHARDS", value: "1 REJECTED", vcol: ARED, vk: 0.98 },
        RowSpec { label: "LOST-LINK RECONCILE", value: "1", vcol: A3, vk: 0.98 },
        RowSpec { label: "PASSPORT ASSEMBLIES", value: "8", vcol: [0.72, 0.94, 1.0], vk: 0.96 },
        RowSpec { label: "LIFECYCLE STAGES", value: "5", vcol: [0.72, 0.94, 1.0], vk: 0.96 },
        RowSpec { label: "CLONE / INVALID", value: "REJECTED 1 / 1", vcol: ARED, vk: 0.98 },
        RowSpec { label: "OFFLINE RECONCILE", value: "1", vcol: A3, vk: 0.98 },
    ];
    let status = "QUORUM HELD / PASSPORT TAMPER REJECTED";
    draw_receipts(c, pre, tl, accent, "MESH + PASSPORT", "BYZANTINE QUORUM / MATERIAL CUSTODY CHAIN", &rows, status, clamp01(tl / 7.2), "MESH 5 x 76,368 GATES / PASSPORT 50,263 GATES / 3-PLANE PARITY", "DISTRIBUTED CUSTODY", "160 CELLS / 8 ASSEMBLIES");
}

// ------------------------------------------------------------ Act 5

fn draw_redteam(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "RED-TEAM DIGITAL TWIN", "34 LANES / 8 ZONES / 32 PATHS", accent, tl);
    let cx = x + 174.0;
    let cy = y + 330.0;
    let radius = 136.0;
    let risks = [0.42f32, 0.54, 0.98, 0.38, 0.46, 0.34, 0.62, 0.40];
    let reduce = ease_in_out(ramp(tl, 3.0, 5.7));
    c.glow(cx, cy, 148.0, mulc(accent, 0.45), 0.18);
    // Rotating radar rings.
    for rr in 0..3 {
        let r = radius * (0.42 + rr as f32 * 0.29);
        c.ring(cx, cy, r, 0.8, accent, 0.12 + 0.04 * (tl * 0.8 + rr as f32).sin());
    }
    for i in 0..8 {
        let a0 = i as f32 / 8.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let a1 = (i + 1) as f32 / 8.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let (x0, y0) = (cx + radius * a0.cos(), cy + radius * a0.sin());
        let (x1, y1) = (cx + radius * a1.cos(), cy + radius * a1.sin());
        c.line(x0, y0, x1, y1, accent, 0.28, 1.0);
        c.line(cx, cy, x0, y0, accent, 0.10, 0.9);
    }
    let sweep = wrap01(tl * 0.15);
    let sa = sweep * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
    for k in 0..7 {
        let a = sa - k as f32 * 0.055;
        c.line(cx, cy, cx + radius * a.cos(), cy + radius * a.sin(), accent, 0.20 * (1.0 - k as f32 / 8.0), 1.6);
    }
    let sx = cx + radius * sa.cos();
    let sy = cy + radius * sa.sin();
    c.glow(sx, sy, 16.0, lerp3(accent, WHITE, 0.4), 0.52);
    c.dot(sx, sy, 3.6, WHITE, 0.92);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let nx = cx + radius * a.cos();
        let ny = cy + radius * a.sin();
        let worst = i == 2;
        let col = if worst { ARED } else { lerp3(A3, A4, risks[i] * 0.62) };
        let pk = 0.70 + 0.30 * pulse(tl + i as f32 * 0.2, 1.1);
        c.glow(nx, ny, if worst { 46.0 + 10.0 * pk } else { 30.0 }, col, if worst { 0.42 } else { 0.28 });
        c.ring(nx, ny, if worst { 20.0 + 4.0 * pk } else { 15.0 }, 1.8, col, 0.84);
        c.dot(nx, ny, 5.4, lerp3(col, WHITE, 0.35), 0.90);
        c.text(nx, ny - 24.0, 8.6, &pre.f_mono, &format!("Z{}", i), 0.25, col, 0.94, Align::Center);
    }
    c.tag(cx - 90.0, y + 474.0, 9.0, &pre.f_mono, "WORST F1 / Z2", ARED, 0.96);

    // 32 fault x zone grid.
    let gx = x + 350.0;
    let gy = y + 136.0;
    c.text(gx, gy, 9.0, &pre.f_mono, "32 FAULT x ZONE PATHS", 0.4, [1.0, 0.86, 0.86], 0.94, Align::Left);
    for f in 0..4 {
        for z in 0..8 {
            let cell = 21.0;
            let px = gx + z as f32 * (cell + 4.0);
            let py = gy + 16.0 + f as f32 * (cell + 4.0);
            let worst = f == 1 && z == 2;
            let sweep_v = wrap01(tl * 0.28 + f as f32 * 0.13 + z as f32 * 0.07);
            let lit = smoothstep(0.5, 1.0, (sweep_v * std::f32::consts::TAU).sin() * 0.5 + 0.5);
            let col = if worst { ARED } else { lerp3([0.28, 0.24, 0.31], accent, lit) };
            c.rrect(px, py, cell, cell, 4.0, col, if worst { 0.90 } else { 0.34 + 0.34 * lit });
            if worst {
                c.glow(px + cell * 0.5, py + cell * 0.5, 30.0, ARED, 0.46);
            }
        }
    }
    // Risk bars and big reduction.
    let bx = gx;
    let by = y + 286.0;
    let cur = 872.0 - (872.0 - 157.0) * reduce;
    c.text(bx, by, 8.6, &pre.f_mono, "WORST RISK", 0.4, MUTED, 0.92, Align::Left);
    c.text(bx + 214.0, by, 11.6, &pre.f_mono, &format!("{:.0} -> 157", cur), 0.4, lerp3(ARED, A3, reduce), 0.98, Align::Right);
    bar(c, bx, by + 14.0, 214.0, 12.0, cur / 900.0, lerp3(ARED, A3, reduce), Some(157.0 / 900.0));
    c.text(bx, by + 56.0, 8.8, &pre.f_mono, "REDUCTION 715", 0.4, if reduce > 0.6 { A3 } else { A4 }, 0.94, Align::Left);
    c.text(bx, by + 78.0, 8.4, &pre.f_mono, "HMAC REPAIR CHAIN", 0.4, MUTED, 0.90, Align::Left);
    c.text(bx, by + 100.0, 8.4, &pre.f_mono, "TAMPER REJECTED", 0.4, MUTED, 0.90, Align::Left);

    pill(c, pre, x + 34.0, y + 604.0, "HMAC VERIFIED", A3, 0.97, 9.4);
    pill(c, pre, x + 194.0, y + 604.0, "REPLAY OK", accent, 0.97, 9.4);
    c.rrect(x + 34.0, y + 670.0, w - 68.0, 74.0, 10.0, [0.012, 0.024, 0.042], 0.78);
    c.rrect_stroke(x + 34.0, y + 670.0, w - 68.0, 74.0, 10.0, 0.8, accent, 0.26);
    c.text(x + 48.0, y + 698.0, 9.0, &pre.f_mono, "SIGNED REPAIR TRANSCRIPT", 0.45, MUTED, 0.92, Align::Left);
    c.text(x + 48.0, y + 728.0, 14.5, &pre.f_mono, "RISK 872 -> 157 / REDUCTION 715", 0.45, [1.0, 0.84, 0.90], 0.97, Align::Left);
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "32 PATHS / 8 ZONES / REDUCTION 715 / HMAC VERIFIED", 0.4, [1.0, 0.84, 0.90], 0.90, Align::Left);
}

fn draw_zk(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, h: f32, tl: f32, accent: Col) {
    subcard(c, pre, x, y, w, h, "ZK LIVE CORE MONITOR", "42 LANES / SCHNORR SECP256K1 + SHA-256", accent, tl);
    let labels = [("LIVE CORE", accent), ("SENSORS", accent), ("SECRET PAD", ARED), ("CHALLENGE", A4), ("RESPONSE", A3)];
    let gx = x + 160.0;
    let gy = y + 118.0;
    for (r, &(lab, col)) in labels.iter().enumerate() {
        let yy = gy + r as f32 * 68.0;
        let secret = r == 2;
        c.rrect(x + 28.0, yy, 520.0, 56.0, 9.0, if secret { [0.060, 0.018, 0.032] } else { [0.016, 0.030, 0.052] }, 0.72);
        c.rrect_stroke(x + 28.0, yy, 520.0, 56.0, 9.0, 0.7, col, if secret { 0.42 } else { 0.24 });
        c.text(x + 42.0, yy + 33.0, 9.8, &pre.f_mono, lab, 0.4, col, 0.94, Align::Left);
        for i in 0..8 {
            let cx = gx + i as f32 * 49.0;
            let phase = tl * 1.3 + r as f32 * 0.7 + i as f32 * 0.4;
            let val = if secret { 0.0 } else { 0.30 + 0.58 * (0.5 + 0.5 * (phase + i as f32).sin()) };
            c.rrect(cx, yy + 8.0, 42.0, 40.0, 6.0, if secret { [0.075, 0.02, 0.035] } else { [0.022, 0.040, 0.064] }, 0.92);
            c.rrect_stroke(cx, yy + 8.0, 42.0, 40.0, 6.0, 0.7, col, if secret { 0.52 } else { 0.32 });
            if secret {
                c.add_rect(cx + 17.0, yy + 17.0, 8.0, 9.0, ARED, 0.74);
                c.add_rect(cx + 15.0, yy + 26.0, 12.0, 2.6, ARED, 0.74);
            } else {
                let bh = 4.0 + val * 25.0;
                c.add_rect(cx + 8.0, yy + 38.0 - bh, 26.0, bh, col, 0.35 + 0.50 * val);
                c.add_rect(cx + 8.0, yy + 38.0 - bh, 26.0, 1.8, lerp3(col, WHITE, 0.45), 0.72);
            }
        }
    }
    // Proof equation strip.
    let ey = y + 480.0;
    c.rrect(x + 30.0, ey, w - 60.0, 86.0, 10.0, [0.012, 0.024, 0.042], 0.80);
    c.rrect_stroke(x + 30.0, ey, w - 60.0, 86.0, 10.0, 0.8, accent, 0.28);
    c.text(x + 46.0, ey + 30.0, 10.5, &pre.f_mono, "R = kG -> c = H(y, R, m) -> s = k + c*x mod n", 0.35, [0.80, 0.96, 1.0], 0.95, Align::Left);
    c.text(x + 46.0, ey + 60.0, 10.2, &pre.f_mono, "VERIFY sG == R + cY / SECP256K1 / 256-BIT ORDER", 0.35, accent, 0.95, Align::Left);
    // Badges.
    pill(c, pre, x + 34.0, y + 600.0, "VALID PROOF 1", A3, 0.97, 9.4);
    pill(c, pre, x + 200.0, y + 600.0, "SECRET ABSENT", A3, 0.97, 9.4);
    pill(c, pre, x + 364.0, y + 600.0, "REPLAY / REJECT OK", A4, 0.97, 9.4);
    c.text(x + 38.0, y + 672.0, 9.0, &pre.f_mono, "REJECTED:", 0.4, ARED, 0.94, Align::Left);
    let rejects = ["WRONG KEY", "WRONG CHALLENGE", "WRONG RESPONSE", "WRONG MESSAGE"];
    for (i, s) in rejects.iter().enumerate() {
        let bx = x + 128.0 + (i % 2) as f32 * 232.0;
        let by = y + 652.0 + (i / 2) as f32 * 34.0;
        c.text(bx, by + 11.0, 9.0, &pre.f_mono, &format!("X  {}", s), 0.35, ARED, 0.94, Align::Left);
    }
    c.text(x + 34.0, y + h - 24.0, 8.9, &pre.f_mono, "16-TICK REWIND 0 / ENERGY DRIFT 0 / SECP256K1 + SHA-256 FS", 0.4, [0.76, 0.96, 0.88], 0.92, Align::Left);
}

fn draw_act5(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = ROSE;
    c.panel(LX, LY, LW, LH, accent);
    c.set_clip(LX + 2.0, LY + 2.0, LW - 4.0, LH - 4.0);
    tag_line(c, pre, LX + 26.0, LY + 44.0, "ACT 05 / ADVERSARIAL TWIN + ZERO-KNOWLEDGE", [1.0, 0.86, 0.92], 0.94);
    legend(c, pre, LX + LW - 26.0, LY + 44.0, accent, "NO SECRET LEAK", 1.0);
    draw_redteam(c, pre, CARD_X0, CARD_Y, CARD_W, CARD_H, tl, accent);
    draw_zk(c, pre, CARD_X1, CARD_Y, CARD_W, CARD_H, tl, [0.38, 0.95, 0.72]);
    c.reset_clip();
    c.rrect_stroke(LX, LY, LW, LH, 16.0, 1.0, accent, 0.48);

    let rows = [
        RowSpec { label: "TWIN FIELDS / ZONES", value: "34 / 8", vcol: [1.0, 0.86, 0.92], vk: 0.96 },
        RowSpec { label: "SCANNED PATHS", value: "32 FAULT x ZONE", vcol: [1.0, 0.86, 0.92], vk: 0.96 },
        RowSpec { label: "WORST RISK", value: "872 -> 157", vcol: A4, vk: 0.98 },
        RowSpec { label: "COUNTERMEASURE", value: "REDUCTION 715", vcol: A3, vk: 0.98 },
        RowSpec { label: "REPAIR ALIBI", value: "HMAC VERIFIED", vcol: A3, vk: 0.98 },
        RowSpec { label: "ZK MONITOR LANES", value: "42 / 16 TICKS", vcol: [0.76, 1.0, 0.90], vk: 0.96 },
        RowSpec { label: "CURVE / CHALLENGE", value: "SECP256K1 / SHA-256", vcol: [0.76, 1.0, 0.90], vk: 0.97 },
        RowSpec { label: "WRONG KEY / CH / RESP", value: "REJECTED", vcol: ARED, vk: 0.98 },
        RowSpec { label: "SECRET IN PUBLIC OUTPUT", value: "ABSENT", vcol: A3, vk: 0.98 },
    ];
    let status = "REPAIR VERIFIED / ZERO-KNOWLEDGE PROOF VALID";
    draw_receipts(c, pre, tl, accent, "RED TEAM + ZK MONITOR", "SIGNED REPAIR / SECP256K1 SCHNORR", &rows, status, clamp01(tl / 7.2), "TWIN 189,247 GATES / ZK 189,759 GATES / 3-PLANE PARITY", "ZERO-KNOWLEDGE PROOF", "SECP256K1 / SECRET ABSENT");
}

// ------------------------------------------------------------ intro / outro

pub fn draw_intro(c: &mut Canvas, pre: &Pre, tl: f32) {
    let p = ease_out_cubic(clamp01((tl - 0.05) / 1.05));
    // The act crossfade handles the outgoing transition; keep the intro at full
    // strength until the blend so there is no brightness dip at the handoff.
    let out = 1.0;
    let cx = 960.0;
    let cy = 512.0;
    // Rotating reactor lattice / orbital rings.
    for k in 0..7 {
        let rho = 0.44 + k as f32 * 0.125;
        let rx = 520.0 * rho;
        let ry = 268.0 * rho;
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=180 {
            let th = s as f32 / 180.0 * std::f32::consts::TAU + tl * 0.20 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let x = cx + rx * th.cos() * (1.0 + 0.12 * (th * 2.0).sin());
            let y = cy + ry * th.sin();
            if let Some((px, py)) = prev {
                let col = lerp3(A1, WARM, (k as f32 / 6.0) * 0.72);
                c.line(px, py, x, y, col, 0.16 * p * out, 1.0 + 0.35 * (k % 2) as f32);
            }
            prev = Some((x, y));
        }
    }
    for i in 0..24 {
        let a = i as f32 / 24.0 * std::f32::consts::TAU + tl * 0.46;
        let rr = 0.86 + 0.08 * (i as f32 * 1.7 + tl).sin();
        let x = cx + 660.0 * a.cos() * rr;
        let y = cy + 346.0 * a.sin() * rr;
        let col = if i % 3 == 0 { WARM } else if i % 3 == 1 { [0.68, 0.94, 1.0] } else { ROSE };
        c.glow(x, y, 12.0, col, 0.34 * p * out);
        c.dot(x, y, 2.8, col, 0.66 * p * out);
    }
    // Central reactor vessel wireframe.
    for k in 0..4 {
        let r = 122.0 + k as f32 * 34.0;
        let ycc = cy - 8.0 + k as f32 * 9.0;
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=96 {
            let a = s as f32 / 96.0 * std::f32::consts::TAU + tl * 0.12;
            let x = cx + r * a.cos();
            let y = ycc + r * 0.42 * a.sin();
            if let Some((px, py)) = prev {
                c.line(px, py, x, y, lerp3(A1, WARM, k as f32 / 4.0), 0.26 * p * out, 1.0);
            }
            prev = Some((x, y));
        }
    }
    c.glow(cx, cy - 8.0, 390.0, [0.92, 0.42, 0.25], 0.11 * p * out);
    c.glow(cx, cy - 8.0, 270.0, A1, 0.11 * p * out);
    let a_tag = smoothstep(0.15, 0.65, tl) * out;
    c.text(cx, 294.0, 12.0, &pre.f_mono, "EXACT-REVERSIBLE REACTOR PROOFS / 2026", 5.4, [1.0, 0.76, 0.46], 0.88 * a_tag, Align::Center);
    let spacing = 22.0 - 9.0 * p;
    c.text_sh(cx, 552.0, 116.0, &pre.f_display, "FISSION-REV", spacing, WHITE, 0.99 * p * out, Align::Center);
    let lw = 1040.0 * ease_out_cubic(clamp01((tl - 0.35) / 0.9));
    if lw > 1.0 {
        c.glow(cx, 590.0, lw * 0.32, WARM, 0.14 * out);
        c.add_rect(cx - lw * 0.5, 588.5, lw, 1.8, WARM, 0.90 * out);
        c.add_rect(cx - lw * 0.5, 588.0, lw, 0.8, [1.0, 0.92, 0.78], 0.46 * out);
    }
    let a_sub = smoothstep(0.55, 1.30, tl) * out;
    c.text(cx, 648.0, 21.0, &pre.f_medium, "TEN FRONTIER MODULES / EXACT-REVERSIBLE PROOFS", 3.0, [0.90, 0.94, 1.0], 0.96 * a_sub, Align::Center);
    let a_small = smoothstep(0.90, 1.65, tl) * out;
    c.text(cx, 694.0, 12.0, &pre.f_mono, "PURE COYOTE-APPLE / RUST / BARE APPLE NEURAL ENGINE", 2.4, MUTED, 0.92 * a_small, Align::Center);
    // Feature chips.
    let bw = 470.0;
    let by0 = 408.0;
    let by1 = 736.0;
    let a_tick = smoothstep(0.25, 0.95, tl) * out;
    for &(bx, by, sx, sy) in &[
        (cx - bw, by0, 1.0f32, 1.0f32),
        (cx + bw, by0, -1.0, 1.0),
        (cx - bw, by1, 1.0, -1.0),
        (cx + bw, by1, -1.0, -1.0),
    ] {
        let xs = if sx > 0.0 { bx } else { bx - 22.0 };
        let ys = if sy > 0.0 { by } else { by - 22.0 };
        c.add_rect(xs, by, 22.0, 1.2, [1.0, 0.72, 0.42], 0.62 * a_tick);
        c.add_rect(bx, ys, 1.2, 22.0, [1.0, 0.72, 0.42], 0.62 * a_tick);
    }
    let chips = [("10 MODULES", A1), ("4K / 60 FPS", A4), ("ANE + VERILOG", A3)];
    let total = 3.0 * 264.0 + 2.0 * 18.0;
    let sx = cx - total * 0.5;
    for (i, &(s, col)) in chips.iter().enumerate() {
        let pp = ease_out_cubic(clamp01((tl - 0.75 - i as f32 * 0.12) / 0.55));
        let x = sx + i as f32 * (264.0 + 18.0);
        let y = 792.0 + (1.0 - pp) * 18.0;
        c.rrect(x, y, 264.0, 46.0, 12.0, mulc(col, 0.12), 0.86 * pp * out);
        c.rrect_stroke(x, y, 264.0, 46.0, 12.0, 0.9, col, 0.44 * pp * out);
        c.text(x + 132.0, y + 29.0, 11.0, &pre.f_mono, s, 1.6, col, 0.96 * pp * out, Align::Center);
    }
}

pub fn draw_outro(c: &mut Canvas, pre: &Pre, tl: f32) {
    let p = ease_out_cubic(clamp01((tl + 0.30) / 1.00));
    let cx = 960.0;
    c.glow(cx, 170.0, 420.0, [1.0, 0.56, 0.34], 0.10 * p);
    c.text(cx, 186.0, 15.0, &pre.f_mono, "PROOF FILM / 48 SECONDS / 4K60", 4.2, [1.0, 0.76, 0.44], 0.86 * smoothstep(0.1, 0.8, tl), Align::Center);
    c.text_sh(cx, 270.0, 54.0, &pre.f_display, "TEN FRONTIER MODULES", 3.0, WHITE, 0.98 * p, Align::Center);
    c.text(cx, 316.0, 13.0, &pre.f_medium, "PROVEN ON BARE METAL / FAIL-CLOSED HARNESSES / THREE-PLANE PARITY", 1.8, MUTED, 0.94 * smoothstep(0.2, 1.0, tl), Align::Center);
    let cards: [(&str, &str, Col); 6] = [
        ("LIFETIME REWIND", "720 TICKS / TICK 437", A1),
        ("NONLINEAR + TRANSPORT", "SUPERPOSITION FAILS 1 / 3-PLANE", WARM),
        ("TREATY + TOMOGRAPHY", "REUSE REJECTED / PIN 2", A2),
        ("AUTOPILOT + ARCHAEOLOGY", "0 UNSAFE / 62 -> 0", A3),
        ("MESH + PASSPORT", "160 CELLS / 5 STAGES", A4),
        ("RED TEAM + ZK MONITOR", "872 -> 157 / SECP256K1", ROSE),
    ];
    let cw = 568.0f32;
    let ch = 142.0f32;
    let gx = 28.0f32;
    let gy = 22.0f32;
    let total_w = cw * 3.0 + gx * 2.0;
    let x0 = (FILM_W - total_w) * 0.5;
    let y0 = 368.0f32;
    for (i, &(label, value, accent)) in cards.iter().enumerate() {
        let col_i = i % 3;
        let row_i = i / 3;
        let rp = ease_out_cubic(clamp01((tl - 0.12 - i as f32 * 0.09) / 0.50));
        if rp <= 0.001 {
            continue;
        }
        let slide = (1.0 - rp) * 22.0;
        let x = x0 + col_i as f32 * (cw + gx);
        let y = y0 + row_i as f32 * (ch + gy) + slide;
        c.rrect(x, y, cw, ch, 14.0, [0.016, 0.030, 0.052], 0.86 * rp);
        c.rrect_topglow(x, y, cw, ch, 14.0, accent, 0.16 * rp);
        c.rrect_stroke(x, y, cw, ch, 14.0, 1.0, accent, 0.52 * rp);
        c.add_rect(x + 24.0, y + 22.0, 4.0, 18.0, accent, 0.96 * rp);
        c.text(x + 40.0, y + 38.0, 11.0, &pre.f_mono, label, 1.2, MUTED, 0.94 * rp, Align::Left);
        c.text(x + 26.0, y + 94.0, 23.0, &pre.f_display, value, 0.6, lerp3(accent, WHITE, 0.28), 0.98 * rp, Align::Left);
    }
    let pa = smoothstep(0.85, 1.55, tl);
    if pa > 0.01 {
        c.glow(cx, 748.0, 300.0, WARM, 0.10 * pa);
        c.text(cx, 758.0, 15.0, &pre.f_mono, "MAX|DELTA| 0.000000 / LANDAUER 0.000E0 J / VERILOG == VM == ANE", 1.0, [0.92, 0.95, 1.0], 0.94 * pa, Align::Center);
        c.text(cx, 800.0, 11.5, &pre.f_mono, "REAL BEAVRS + ENDF/B-VIII.0 DATA / SECP256K1 / TMR + EXHAUSTIVE SEU", 1.2, [0.72, 0.95, 0.86], 0.90 * pa, Align::Center);
        c.text(cx, 834.0, 10.8, &pre.f_mono, "IEEE 603 / IEC 61513 / NQA-1 TECHNICAL EVIDENCE MAP / NO CERTIFICATION CLAIM", 1.0, MUTED, 0.86 * pa, Align::Center);
        c.text(cx, 912.0, 18.0, &pre.f_mono, "github.com/savageAZfck/fission-rev", 1.6, [1.0, 0.78, 0.46], 0.96 * pa, Align::Center);
    }
}

pub fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col, alpha: f32) {
    if alpha <= 0.002 {
        return;
    }
    c.glow(51.0, 43.0, 11.0, accent, 0.60 * alpha);
    c.rrect(44.0, 37.0, 12.0, 12.0, 3.0, accent, 0.96 * alpha);
    c.text(68.0, 52.0, 20.0, &pre.f_display, "FISSION-REV", 1.8, WHITE, 0.98 * alpha, Align::Left);
    let xw = 68.0 + pre.f_display.width(20.0, "FISSION-REV", 1.8) + 20.0;
    c.add_rect(xw, 34.0, 1.2, 22.0, [0.30, 0.42, 0.54], 0.70 * alpha);
    c.text(xw + 20.0, 51.0, 11.2, &pre.f_medium, "TEN FRONTIER MODULES / EXACT-REVERSIBLE REACTOR PROOFS", 1.1, MUTED, 0.92 * alpha, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1876.0, 51.0, 12.0, &pre.f_mono, &tc, 1.0, [0.74, 0.88, 0.98], 0.94 * alpha, Align::Right);
    let tw = pre.f_mono.width(12.0, &tc, 1.0);
    c.text(1876.0 - tw - 24.0, 51.0, 10.2, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.92 * alpha, Align::Right);
    c.add_rect(44.0, 71.0, 1832.0, 0.9, [0.24, 0.36, 0.48], 0.58 * alpha);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_S5), (T_S5, T_OUTRO)];
    let labels = [
        "01  LIFETIME + NONLINEAR",
        "02  TREATY + TOMOGRAPHY",
        "03  AUTOPILOT + ARCHAEOLOGY",
        "04  MESH + PASSPORT",
        "05  RED TEAM + ZERO-KNOWLEDGE",
    ];
    let seg_w = (1832.0 - 4.0 * 12.0) / 5.0;
    let y = 1031.0;
    for i in 0..5 {
        let sx = 44.0 + i as f32 * (seg_w + 12.0);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.5, 1.7, col, (if active { 0.95 } else { 0.55 }) * alpha);
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(4.0);
            c.glow(sx + w, y + 1.7, 16.0, accent, 0.66 * alpha);
            c.rrect(sx, y, w, 3.5, 1.7, accent, alpha);
            c.rrect(sx + w - 2.2, y - 5.0, 4.4, 4.0, 1.2, [1.0, 1.0, 1.0], 0.92 * alpha);
        }
        let lc = if active { accent } else if done { [0.58, 0.70, 0.82] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1058.0, 10.0, &pre.f_medium, labels[i], 1.0, lc, (if active { 0.97 } else { 0.86 }) * alpha, Align::Left);
    }
    c.text(1876.0, 1058.0, 9.8, &pre.f_mono, "PROOF FILM / 48 SEC", 1.0, DIM, 0.88 * alpha, Align::Right);
}

fn seg_accent(seg: usize) -> Col {
    match seg {
        0 => A1,
        1 => A1,
        2 => A2,
        3 => A3,
        4 => A4,
        5 => ROSE,
        _ => WARM,
    }
}

fn draw_scene(c: &mut Canvas, pre: &Pre, seg: usize, t: f32) {
    let accent = seg_accent(seg);
    draw_stars(c, pre, t, accent);
    match seg {
        0 => draw_intro(c, pre, t),
        1 => draw_act1(c, pre, t - T_S1),
        2 => draw_act2(c, pre, t - T_S2),
        3 => draw_act3(c, pre, t - T_S3),
        4 => draw_act4(c, pre, t - T_S4),
        5 => draw_act5(c, pre, t - T_S5),
        _ => draw_outro(c, pre, t - T_OUTRO),
    }
}

pub fn render_frame(c: &mut Canvas, pre: &Pre, t: f32) {
    let boundaries = [T_S1, T_S2, T_S3, T_S4, T_S5, T_OUTRO];
    for (i, &b) in boundaries.iter().enumerate() {
        if t >= b - CROSS && t < b + CROSS {
            let p = smoothstep(b - CROSS, b + CROSS, t);
            let mut a = Canvas::new(&pre.backdrop);
            let mut d = Canvas::new(&pre.backdrop);
            draw_scene(&mut a, pre, i, t);
            draw_scene(&mut d, pre, i + 1, t);
            // Soft diagonal wipe: no double-exposed text, and the motion reads
            // as a clean camera-style scene transition.
            let soft = 420.0f32;
            let slant = H as f32 * 0.16;
            let travel = W as f32 + slant + soft * 2.0;
            let edge = p * travel - soft;
            let inv_soft = 1.0 / soft;
            for y in 0..H {
                let row_off = y as f32 * 0.16;
                for x in 0..W {
                    let mut q = (edge - (x as f32 + row_off)) * inv_soft + 0.5;
                    q = q.max(0.0).min(1.0);
                    let alpha = q * q * (3.0 - 2.0 * q);
                    let o = (y * W + x) * 3;
                    c.px[o] = a.px[o] * (1.0 - alpha) + d.px[o] * alpha;
                    c.px[o + 1] = a.px[o + 1] * (1.0 - alpha) + d.px[o + 1] * alpha;
                    c.px[o + 2] = a.px[o + 2] * (1.0 - alpha) + d.px[o + 2] * alpha;
                }
            }
            // A soft light seam travels with the wipe edge.
            let sweep_a = (p * std::f32::consts::PI).sin();
            if sweep_a > 0.01 {
                let seam_col = lerp3(seg_accent(i), seg_accent(i + 1), p);
                for k in 0..15 {
                    let yl = k as f32 * FILM_H / 14.0;
                    let x_dev = edge - (yl * 2.0) * 0.16;
                    if x_dev > -140.0 && x_dev < W as f32 + 140.0 {
                        c.glow(x_dev * 0.5, yl, 86.0, seam_col, 0.17 * sweep_a);
                    }
                }
            }
            // Chrome fades in from the intro and out to the outro; between acts
            // its accent color blends with the scene crossfade.
            if i == 0 {
                draw_chrome(c, pre, t, A1, p);
            } else if i == 5 {
                draw_chrome(c, pre, t, ROSE, 1.0 - p);
            } else {
                draw_chrome(c, pre, t, lerp3(seg_accent(i), seg_accent(i + 1), p), 1.0);
            }
            return;
        }
    }
    let seg = if t < T_S1 {
        0
    } else if t < T_S2 {
        1
    } else if t < T_S3 {
        2
    } else if t < T_S4 {
        3
    } else if t < T_S5 {
        4
    } else if t < T_OUTRO {
        5
    } else {
        6
    };
    draw_scene(c, pre, seg, t);
    if (1..=5).contains(&seg) {
        draw_chrome(c, pre, t, seg_accent(seg), 1.0);
    }
}
