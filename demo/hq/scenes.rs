// FISSION-REV HQ demo: cinematic scene drawing (pure Rust, std only).
use crate::gfx::*;

fn panel_header(c: &mut Canvas, pre: &Pre, x: f32, y: f32, w: f32, title: &str, sub: &str, accent: Col) {
    c.add_rect(x + 30.0, y + 32.0, 4.0, 30.0, accent, 1.0);
    c.text(x + 48.0, y + 50.0, 26.0, &pre.f_display, title, 0.9, WHITE, 0.98, Align::Left);
    c.text(x + 48.0, y + 78.0, 10.5, &pre.f_medium, sub, 1.2, MUTED, 0.92, Align::Left);
    c.add_rect(x + 30.0, y + 98.0, w - 60.0, 0.8, accent, 0.30);
}

struct RowSpec<'a> {
    label: &'a str,
    value: &'a str,
    vcol: Col,
    vk: f32,
}

fn receipt_row(
    c: &mut Canvas,
    pre: &Pre,
    x: f32,
    right: f32,
    y: f32,
    tl: f32,
    reveal: f32,
    row: &RowSpec,
    accent: Col,
) {
    let p = ease_out_cubic(((tl - reveal) / 0.40).max(0.0));
    if p <= 0.001 {
        return;
    }
    let alpha = p.min(1.0);
    let slide = (1.0 - p) * -12.0;
    c.rrect(x + slide, y + 11.0, 7.0, 7.0, 2.0, accent, 0.95 * alpha);
    c.text(x + 24.0 + slide, y + 20.0, 11.5, &pre.f_medium, row.label, 1.1, [0.62, 0.74, 0.87], 0.95 * alpha, Align::Left);
    c.text(right + slide, y + 20.5, 15.0, &pre.f_mono, row.value, 0.6, row.vcol, row.vk * alpha, Align::Right);
    c.add_rect(x, y + 42.0, right - x, 0.7, accent, 0.14 * alpha);
}

fn bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, accent: Col, marker: Option<f32>) {
    c.rrect(x, y, w, h, h * 0.5, [0.07, 0.11, 0.16], 0.92);
    c.rrect_stroke(x, y, w, h, h * 0.5, 0.8, [0.35, 0.48, 0.60], 0.30);
    let fw = (w * clamp01(frac)).max(0.0);
    if fw > 0.5 {
        c.rrect(x, y, fw.max(h), h, h * 0.5, accent, 0.82);
        c.rrect(x, y, fw.max(h), h * 0.45, h * 0.25, lerp3(accent, [1.0, 1.0, 1.0], 0.35), 0.35);
    }
    if let Some(t) = marker {
        let mx = x + w * clamp01(t);
        c.add_rect(mx - 1.0, y - 4.0, 2.0, h + 8.0, [1.0, 1.0, 1.0], 0.85);
    }
}

fn draw_stars(c: &mut Canvas, pre: &Pre, t: f32) {
    for s in &pre.stars {
        let tw = 0.62 + 0.38 * (t * s.speed + s.phase).sin();
        let col = match s.tint {
            0 => [0.72, 0.86, 1.0],
            1 => [1.0, 0.90, 0.78],
            _ => [0.86, 0.80, 1.0],
        };
        c.glow(s.x, s.y, s.rad * 3.8, col, s.bright * tw * 0.55);
    }
}

fn legend(c: &mut Canvas, pre: &Pre, x: f32, y: f32, col: Col, label: &str, alpha: f32) {
    let w = pre.f_mono.width(9.5, label, 0.8);
    c.text(x - w, y, 9.5, &pre.f_mono, label, 0.8, MUTED, 0.85 * alpha, Align::Left);
    c.glow(x - w - 14.0, y - 4.0, 7.0, col, 0.55 * alpha);
    c.rrect(x - w - 17.0, y - 7.0, 5.0, 5.0, 1.2, col, 0.95 * alpha);
}

fn tag_line(c: &mut Canvas, pre: &Pre, x: f32, y: f32, s: &str, col: Col, alpha: f32) {
    c.tag(x, y, 10.0, &pre.f_mono, s, col, alpha);
}

fn plot_curve<F: Fn(f32) -> f32>(
    c: &mut Canvas,
    x0: f32,
    y0: f32,
    w: f32,
    h: f32,
    u0: f32,
    u1: f32,
    col: Col,
    alpha: f32,
    width: f32,
    samples: usize,
    f: F,
) {
    if u1 <= u0 {
        return;
    }
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=samples {
        let k = i as f32 / samples as f32;
        let u = u0 + (u1 - u0) * k;
        let x = x0 + w * u;
        let y = y0 + h * 0.5 - f(u) * h * 0.46;
        if let Some((px, py)) = prev {
            c.line(px, py, x, y, col, alpha, width);
        }
        prev = Some((x, y));
    }
}

// Small isometric projection shared by the core, mesh and treaty diagrams.
fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    (cx + xr * s, cy + yr * s * 0.42 - z * s * 0.88, yr * 0.55 + z * 0.65)
}

// ------------------------------------------------------------ scene 1: 3D core kinetics

pub fn draw_scene1(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A1;
    let warm = [1.0, 0.56, 0.30];
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    let cx = PX + 348.0;
    let cy = PY + 405.0;
    let rot = 0.35 + tl * 0.085;
    c.glow(cx, cy - 70.0, 400.0, [0.08, 0.24, 0.40], 0.18);
    c.glow(cx, cy - 60.0, 210.0, warm, 0.10 + 0.03 * pulse(tl, 0.8));

    // Containment rings in perspective around the lattice.
    for (r, k) in [(270.0f32, 0.38f32), (215.0, 0.24), (160.0, 0.16)] {
        c.ring(cx, cy - 48.0, r, 1.2, accent, k);
    }
    c.ring(cx, cy - 48.0, 236.0, 0.8, [0.24, 0.46, 0.62], 0.22);

    // Base grid plate.
    for ix in -2..=2 {
        let a = iso(ix as f32 * 0.72, -1.65, 0.0, cx, cy, 108.0, rot);
        let b = iso(ix as f32 * 0.72, 1.65, 0.0, cx, cy, 108.0, rot);
        c.line(a.0, a.1, b.0, b.1, [0.22, 0.42, 0.56], 0.25, 0.8);
    }
    for iy in -2..=2 {
        let a = iso(-1.65, iy as f32 * 0.72, 0.0, cx, cy, 108.0, rot);
        let b = iso(1.65, iy as f32 * 0.72, 0.0, cx, cy, 108.0, rot);
        c.line(a.0, a.1, b.0, b.1, [0.22, 0.42, 0.56], 0.25, 0.8);
    }

    // 27 fuel assembly cells in 3x3x3, painter-sorted back-to-front.
    let mut cells: Vec<(f32, f32, f32, f32, f32, f32)> = Vec::new();
    for ix in -1..=1 {
        for iy in -1..=1 {
            for iz in 0..3 {
                let (sx, sy, depth) = iso(ix as f32 * 0.95, iy as f32 * 0.95, iz as f32, cx, cy, 108.0, rot);
                let pulse_k = 0.5 + 0.5 * (tl * 2.4 + (ix + iy + iz * 2) as f32 * 0.55).sin();
                cells.push((sx, sy, depth, iz as f32, pulse_k, (ix - iy) as f32 * 0.07 + 0.42));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for &(sx, sy, _d, iz, pk, heat) in &cells {
        let hot = lerp3(accent, warm, (iz / 2.0 * 0.55 + heat * 0.30).clamp(0.0, 1.0));
        c.glow(sx, sy - 12.0, 44.0 + 10.0 * pk, hot, 0.28 + 0.16 * pk);
        // Assembly sleeve.
        c.rrect(sx - 15.0, sy - 28.0, 30.0, 38.0, 5.0, [0.05, 0.10, 0.15], 0.92);
        c.rrect_stroke(sx - 15.0, sy - 28.0, 30.0, 38.0, 5.0, 1.0, hot, 0.65);
        // Fuel pin glow.
        c.glow(sx, sy - 10.0, 20.0, lerp3(hot, WHITE, 0.25), 0.42 * pk);
        c.rrect(sx - 7.0, sy - 23.0, 14.0, 27.0, 4.0, lerp3(hot, WHITE, 0.28), 0.80);
        c.add_rect(sx - 1.2, sy - 34.0, 2.4, 12.0, hot, 0.72);
        c.dot(sx, sy - 10.0, 2.5, lerp3(hot, WHITE, 0.55), 0.72 + 0.28 * pk);
    }
    // Guide rails around the core.
    let pr = 0.72 + 0.28 * pulse(tl, 0.9);
    c.brackets(cx, cy - 82.0, 168.0, accent, 0.52 * pr, 18.0, 1.2);
    c.tag(cx - 124.0, cy + 122.0, 9.5, &pre.f_mono, "3D LATTICE / 3x3x3 = 27 ASSEMBLIES", [0.74, 0.90, 1.0], 0.90);

    // 6-group flux bars beside the core.
    let gx = PX + 626.0;
    let gy = PY + 132.0;
    c.text(gx, gy, 10.0, &pre.f_mono, "6-GROUP FLUX / DELAYED PRECURSORS", 0.7, [0.76, 0.92, 1.0], 0.92, Align::Left);
    for g in 0..6 {
        let frac = 0.36 + 0.46 * (0.5 + 0.5 * (tl * 1.5 + g as f32 * 0.63).sin());
        let yy = gy + 38.0 + g as f32 * 57.0;
        let col = lerp3(accent, warm, g as f32 / 5.0 * 0.50);
        c.text(gx, yy, 9.0, &pre.f_mono, &format!("GROUP {}", g + 1), 0.8, [0.66, 0.82, 0.94], 0.88, Align::Left);
        bar(c, gx, yy + 12.0, 360.0, 9.0, frac, col, None);
        c.text(gx + 372.0, yy + 20.0, 11.0, &pre.f_mono, &format!("{:.2}", frac), 0.5, col, 0.95, Align::Left);
    }
    c.text(gx, gy + 398.0, 9.0, &pre.f_mono, "DOPPLER FUEL TEMPERATURE FEEDBACK = 1", 0.7, [0.62, 0.86, 0.98], 0.86, Align::Left);
    tag_line(c, pre, PX + 26.0, PY + 34.0, "3D CORE LATTICE / 3x3x3 FUEL ASSEMBLIES", [0.74, 0.92, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "6-GROUP FLUX", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, warm, "FISSION ENERGY", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "3D CORE KINETICS", "SYMPLECTIC STRANG SPLIT / 32 FIELDS / ZERO DRIFT", accent);
    let rows = [
        RowSpec { label: "FIELDS", value: "32 / 3D x 6 GROUPS", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "ENERGY STEP DELTA", value: "0", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "ENERGY DRIFT", value: "0", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "DELAYED PRECURSORS", value: "6", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "DOPPLER FEEDBACK", value: "1", vcol: [0.76, 0.95, 1.0], vk: 0.95 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "REVCHECK MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
        RowSpec { label: "STATE RECOVERED", value: "1", vcol: A3, vk: 0.97 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    let step = 120 + (tl * 260.0) as i32;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "SYMPLECTIC STEP", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 18.0, &pre.f_mono, &format!("{:06}", step), 0.8, [0.82, 0.96, 1.0], 0.95, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, clamp01(0.55 + 0.06 * (tl * 1.2).sin()), accent, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "ENERGY STEP DELTA 0 / ENERGY DRIFT 0 / REVCHECK 0", 0.5, [0.60, 0.82, 0.94], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "GATES 85,658 / ANE 6-GROUP TICK 43.8 US / ZERO GARBAGE", 0.5, [0.80, 0.93, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "CORE 32: ENERGY DELTA 0 / ENERGY DRIFT 0 / REVCHECK MAX DELTA 0 / RECOVERED 1", 0.6, [0.58, 0.80, 0.92], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "EXACT INTEGER SYMPLECTIC SPLIT / ZERO EXTERNAL SCIENTIFIC LIBRARIES", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 2: blind treaty screening

fn cask(c: &mut Canvas, pre: &Pre, cx: f32, cy: f32, accent: Col, scan: f32, tl: f32) {
    c.glow(cx, cy, 250.0, [0.22, 0.10, 0.34], 0.16);
    // Outer cask shell.
    c.rrect(cx - 124.0, cy - 152.0, 248.0, 304.0, 26.0, [0.055, 0.080, 0.135], 0.95);
    c.rrect_topglow(cx - 124.0, cy - 152.0, 248.0, 304.0, 26.0, accent, 0.24);
    c.rrect_stroke(cx - 124.0, cy - 152.0, 248.0, 304.0, 26.0, 1.4, accent, 0.72);
    // Top and bottom shielding caps.
    c.rrect(cx - 142.0, cy - 174.0, 284.0, 28.0, 10.0, [0.075, 0.105, 0.170], 0.95);
    c.rrect(cx - 142.0, cy + 146.0, 284.0, 28.0, 10.0, [0.075, 0.105, 0.170], 0.95);
    c.rrect_stroke(cx - 142.0, cy - 174.0, 284.0, 28.0, 10.0, 1.0, accent, 0.45);
    c.rrect_stroke(cx - 142.0, cy + 146.0, 284.0, 28.0, 10.0, 1.0, accent, 0.45);
    // Shielding bands.
    for i in 0..5 {
        let yy = cy - 118.0 + i as f32 * 58.0;
        c.rrect(cx - 104.0, yy, 208.0, 13.0, 5.0, [0.30, 0.35, 0.50], 0.55);
    }
    // Five fuel channels.
    for i in 0..5 {
        let yy = cy - 118.0 + i as f32 * 58.0;
        let pulse_k = 0.70 + 0.30 * pulse(tl + i as f32 * 0.2, 0.9);
        c.rrect(cx - 76.0, yy - 9.0, 152.0, 24.0, 7.0, [0.10, 0.16, 0.23], 0.92);
        c.rrect_stroke(cx - 76.0, yy - 9.0, 152.0, 24.0, 7.0, 0.8, A4, 0.38);
        c.glow(cx, yy, 48.0, A4, 0.16 * pulse_k);
        c.add_rect(cx - 58.0, yy + 1.0, 116.0, 4.0, lerp3(A4, WHITE, 0.25), 0.80 * pulse_k);
        c.dot(cx, yy + 3.0, 2.2, [1.0, 0.86, 0.58], 0.92);
    }
    // Mid seam.
    c.add_rect(cx, cy - 152.0, 1.4, 304.0, [0.82, 0.62, 1.0], 0.32);
    // Moving gamma scan line.
    let sx = cx + scan * 124.0;
    c.glow(sx, cy, 38.0, A4, 0.42);
    c.add_rect(sx - 1.0, cy - 160.0, 2.0, 320.0, [1.0, 0.86, 0.52], 0.86);
    c.brackets(sx, cy, 42.0, A4, 0.75 + 0.20 * pulse(tl, 2.0), 13.0, 1.4);
    c.tag(cx - 96.0, cy + 196.0, 9.5, &pre.f_mono, "IAEA CASK 17 / BLIND SCAN", A1, 0.90);
}

fn spectrum<F: Fn(f32) -> f32>(
    c: &mut Canvas,
    x0: f32,
    y0: f32,
    w: f32,
    h: f32,
    col: Col,
    tl: f32,
    base: F,
    phase: f32,
) where
    F: Fn(f32) -> f32,
{
    c.rrect(x0 - 14.0, y0 - 26.0, w + 28.0, h + 52.0, 12.0, [0.012, 0.022, 0.040], 0.56);
    c.rrect_stroke(x0 - 14.0, y0 - 26.0, w + 28.0, h + 52.0, 12.0, 0.8, col, 0.25);
    // Graticule.
    for i in 0..=4 {
        let yy = y0 + h * i as f32 / 4.0;
        c.add_rect(x0, yy, w, 0.6, [0.24, 0.36, 0.48], 0.16);
    }
    // Reference template (dimmer, fixed).
    let mut prev_ref: Option<(f32, f32)> = None;
    for i in 0..=120 {
        let u = i as f32 / 120.0;
        let y = y0 + h * 0.5 - (base(u) * 0.86 + 0.07 * (u * 38.0).sin()) * h * 0.43;
        let x = x0 + w * u;
        if let Some((px, py)) = prev_ref {
            c.line(px, py, x, y, [0.40, 0.46, 0.58], 0.35, 0.8);
        }
        prev_ref = Some((x, y));
    }
    // Live garbled spectrum.
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let u = i as f32 / 180.0;
        let live = base(u) + 0.055 * (u * 43.0 + tl * 3.1 + phase).sin() + 0.030 * (u * 97.0 - tl * 2.3).sin();
        let y = y0 + h * 0.5 - live * h * 0.43;
        let x = x0 + w * u;
        if let Some((px, py)) = prev {
            c.line(px, py, x, y, col, 0.80, 1.35);
        }
        prev = Some((x, y));
    }
}

pub fn draw_scene2(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A2;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);

    // Cask and scanning chamber.
    let scan = (tl * 0.24).sin() * 0.92;
    cask(c, pre, PX + 300.0, PY + 330.0, accent, scan, tl);

    // Transmission spectra on the right of the viewport.
    let sx = PX + 650.0;
    c.text(sx, PY + 104.0, 10.0, &pre.f_mono, "NEUTRON + GAMMA TRANSMISSION", 0.7, [0.90, 0.80, 0.98], 0.92, Align::Left);
    let nbase = |u: f32| -> f32 { 0.28 + 0.50 * (-((u - 0.52) * 4.2).powi(2)).exp() + 0.18 * (u * 9.0 + 0.4).sin() };
    let gbase = |u: f32| -> f32 { 0.18 + 0.34 * (-((u - 0.38) * 5.0).powi(2)).exp() + 0.20 * (u * 11.0 - 0.7).sin() + 0.12 * (u * 5.0).sin() };
    c.text(sx, PY + 138.0, 9.0, &pre.f_mono, "NEUTRON / GARBLED LABELS", 0.7, A1, 0.88, Align::Left);
    spectrum(c, sx, PY + 174.0, 372.0, 124.0, A1, tl, nbase, 0.3);
    c.text(sx, PY + 350.0, 9.0, &pre.f_mono, "GAMMA / GARBLED LABELS", 0.7, A4, 0.88, Align::Left);
    spectrum(c, sx, PY + 386.0, 372.0, 124.0, A4, tl, gbase, 1.9);
    // Template match badge.
    let match_a = 0.72 + 0.28 * pulse(tl, 1.1);
    c.rrect(sx, PY + 544.0, 372.0, 42.0, 10.0, mulc(A3, 0.12), 0.86);
    c.rrect_stroke(sx, PY + 544.0, 372.0, 42.0, 10.0, 0.9, A3, 0.42);
    c.dot(sx + 22.0, PY + 565.0, 4.0, A3, 0.95 * match_a);
    c.text(sx + 40.0, PY + 570.0, 10.0, &pre.f_mono, "SEALED TEMPLATE MATCH = 1", 0.7, A3, 0.94, Align::Left);
    c.text(PX + 28.0, PY + PH - 62.0, 9.5, &pre.f_mono, "BLIND OPERATOR 1 / YAO GARBLED CIRCUIT", 0.7, [0.88, 0.80, 1.0], 0.88, Align::Left);
    bar(c, PX + 28.0, PY + PH - 48.0, 420.0, 8.0, 0.50 + 0.42 * (0.5 + 0.5 * (tl * 1.4).sin()), accent, None);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "IAEA FUEL CASK / YAO GARBLED TRANSMISSION SPECTRA", [0.92, 0.82, 1.0], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, A1, "NEUTRON", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, A4, "GAMMA", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BLIND TREATY", "32 FIELDS / GARBLED CIRCUIT / FAIL-CLOSED DP BUDGET", accent);
    let rows = [
        RowSpec { label: "ENC_REV MODE", value: "YAO GARBLED", vcol: [0.96, 0.84, 1.0], vk: 0.95 },
        RowSpec { label: "WRONG-KEY COLLISIONS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "SEALED TEMPLATE MATCH", value: "1", vcol: A3, vk: 0.97 },
        RowSpec { label: "WARHEAD / CASK", value: "CLASS 4 / CASK 17", vcol: [0.96, 0.84, 1.0], vk: 0.95 },
        RowSpec { label: "BLIND OPERATOR", value: "1", vcol: [0.96, 0.84, 1.0], vk: 0.95 },
        RowSpec { label: "DP RELEASES", value: "3 x EPS 0.5", vcol: [0.96, 0.84, 1.0], vk: 0.95 },
        RowSpec { label: "DP BUDGET", value: "EPS 2.0 / 1E-9", vcol: A3, vk: 0.97 },
        RowSpec { label: "OVER-BUDGET EPS 1", value: "FAIL-CLOSED", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, accent);
    }
    let yy = PY + 552.0;
    c.text(x, yy + 16.0, 10.5, &pre.f_medium, "PRIVACY SPEND", 1.2, MUTED, 0.9, Align::Left);
    c.text(right, yy + 18.0, 15.0, &pre.f_mono, "EPS 1.5 <= 2.0", 0.6, A3, 0.96, Align::Right);
    bar(c, x, yy + 30.0, right - x, 10.0, 0.75, A3, None);
    c.text(x, yy + 62.0, 10.0, &pre.f_mono, "COMPOSED EPS 1.5 / BUDGET EPS 2.0 / FAIL-CLOSED GATE", 0.5, [0.86, 0.97, 0.82], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(accent, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, accent, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "GATES 44,246 / WRONG-KEY 0 / SEALED MATCH 1", 0.5, [1.0, 0.92, 1.0], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "TREATY 32: WRONG-KEY COLLISIONS 0 / SEALED MATCH 1 / DP EPS 1.5 <= 2.0 / FAIL-CLOSED", 0.6, [0.90, 0.74, 0.96], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "BLIND WARHEAD SCREENING / GARBLED OUTPUTS / ZERO-KNOWLEDGE BUDGET", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 3: Xenon transient + autonomous scram

fn xenon_curve(u: f32) -> f32 {
    // Iodine builds, xenon burns then rebounds before scram damping.
    let i = 0.22 + 0.62 * (1.0 - (-u * 2.2).exp());
    i
}
fn xenon_poison(u: f32) -> f32 {
    let i = 0.22 + 0.62 * (1.0 - (-u * 2.2).exp());
    let p = 0.14 + 0.72 * smoothstep(0.02, 0.78, u) * (-(u - 0.78).max(0.0) * 2.8).exp() + 0.10 * (u * 18.0).sin() * (1.0 - u).max(0.0);
    (i * 0.48 + p * 0.62).clamp(0.0, 1.0)
}

pub fn draw_scene3(c: &mut Canvas, pre: &Pre, tl: f32) {
    let accent = A3;
    let red = [1.0, 0.36, 0.30];
    let hot = [1.0, 0.72, 0.30];
    let drop = smoothstep(2.85, 4.35, tl);
    let fired = tl >= 3.23;
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    if fired && tl < 4.4 {
        let flash = (1.0 - smoothstep(3.23, 4.4, tl)) * (0.75 + 0.25 * pulse(tl, 5.0));
        c.glow(PX + 760.0, PY + 150.0, 330.0, red, 0.31 * flash);
    }

    // 2x2x2 spatial cell lattice.
    let cx = PX + 292.0;
    let cy = PY + 350.0;
    let rot = 0.42 + tl * 0.11;
    c.glow(cx, cy - 46.0, 300.0, [0.06, 0.28, 0.18], 0.17);
    let mut cells: Vec<(f32, f32, f32, usize)> = Vec::new();
    for ix in 0..2 {
        for iy in 0..2 {
            for iz in 0..2 {
                let (sx, sy, d) = iso(
                    (ix as f32 - 0.5) * 1.12,
                    (iy as f32 - 0.5) * 1.12,
                    iz as f32 * 1.12,
                    cx,
                    cy,
                    126.0,
                    rot,
                );
                cells.push((sx, sy, d, ix + iy * 2 + iz * 4));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for &(sx, sy, _d, idx) in &cells {
        let poison = xenon_poison((0.35 + idx as f32 * 0.09 + tl * 0.035).min(1.0));
        let col = lerp3(accent, hot, poison);
        let pk = 0.55 + 0.45 * pulse(tl + idx as f32 * 0.17, 0.9);
        c.glow(sx, sy - 6.0, 58.0, col, 0.20 + 0.18 * poison);
        c.rrect(sx - 36.0, sy - 42.0, 72.0, 78.0, 10.0, [0.035, 0.075, 0.090], 0.88);
        c.rrect_topglow(sx - 36.0, sy - 42.0, 72.0, 78.0, 10.0, col, 0.20);
        c.rrect_stroke(sx - 36.0, sy - 42.0, 72.0, 78.0, 10.0, 1.0, col, 0.64);
        // Cell x-ray signature: I-135 (violet) and Xe-135 (amber/green).
        c.rrect(sx - 22.0, sy - 24.0, 18.0, 38.0, 4.0, lerp3([0.72, 0.52, 1.0], col, 0.25), 0.66 * pk);
        c.rrect(sx + 4.0, sy - 20.0, 18.0, 34.0, 4.0, lerp3(hot, col, 0.45), 0.82 * pk);
        c.text(sx - 19.0, sy + 29.0, 8.0, &pre.f_mono, "I", 0.0, [0.86, 0.78, 1.0], 0.84, Align::Left);
        c.text(sx + 7.0, sy + 29.0, 8.0, &pre.f_mono, "XE", 0.0, hot, 0.90, Align::Left);
        // Control rod enters the cell after scram.
        if drop > 0.02 {
            let rr = (drop * (0.60 + 0.04 * idx as f32)).clamp(0.0, 1.0);
            c.add_rect(sx - 2.2, sy - 66.0, 4.4, 92.0, [0.80, 0.94, 0.90], 0.28 + 0.60 * rr);
            c.rrect(sx - 7.0, sy - 68.0 + rr * 46.0, 14.0, 22.0, 4.0, [0.74, 0.90, 0.86], 0.84);
        }
    }
    if fired {
        let a = smoothstep(3.23, 3.55, tl);
        let fl = 0.70 + 0.30 * pulse(tl, 2.4);
        c.brackets(cx, cy - 44.0, 208.0, red, 0.68 * a * fl, 18.0, 1.5);
        c.tag(cx - 146.0, cy + 156.0, 9.5, &pre.f_mono, "SCRAM TRIGGER / ASSEMBLY (1,0,0)", [1.0, 0.66, 0.58], 0.92 * a);
    } else {
        c.tag(cx - 118.0, cy + 156.0, 9.5, &pre.f_mono, "XENON-135 TRANSIENT / 8 CELLS", [0.96, 0.84, 0.60], 0.90);
    }

    // Transient plot at bottom of viewport.
    let tx = PX + 36.0;
    let ty = PY + PH - 116.0;
    let tw = 512.0;
    let th = 72.0;
    c.text(tx, ty - 10.0, 9.0, &pre.f_mono, "I-135 / XE-135 TRANSIENT / 32 TICKS", 0.6, [0.78, 0.94, 0.86], 0.86, Align::Left);
    c.add_rect(tx, ty + th * 0.65, tw, 0.6, [0.24, 0.40, 0.36], 0.25);
    let trig_x = tx + tw * (13.0 / 32.0);
    c.add_rect(trig_x, ty - 4.0, 1.2, th + 10.0, red, 0.62);
    c.tag(trig_x - 36.0, ty - 34.0, 8.5, &pre.f_mono, "TRIGGER 13", [1.0, 0.66, 0.58], 0.90);
    plot_curve(c, tx, ty, tw, th, 0.0, 1.0, [0.76, 0.56, 1.0], 0.68, 1.15, 120, |u| xenon_curve(u) * 0.86);
    plot_curve(c, tx, ty, tw, th, 0.0, 1.0, hot, 0.86, 1.35, 140, xenon_poison);

    // Rod bank bars on the right of the viewport.
    let gx = PX + 640.0;
    let gy = PY + 116.0;
    let bank_col = if fired { lerp3(accent, hot, 0.45) } else { accent };
    c.text(gx, gy, 10.0, &pre.f_mono, "CONTROL ROD BANK / AUTONOMOUS SCRAM", 0.6, [0.82, 1.0, 0.88], 0.92, Align::Left);
    for r in 0..8 {
        let frac = (drop * (0.60 + 0.045 * r as f32)).clamp(0.0, 1.0);
        let yy = gy + 38.0 + r as f32 * 44.0;
        let col = if fired { lerp3(A3, hot, 0.25 * (r as f32 / 7.0)) } else { A3 };
        c.text(gx, yy, 9.0, &pre.f_mono, &format!("ROD {}", r + 1), 0.8, [0.68, 0.88, 0.80], 0.88, Align::Left);
        bar(c, gx, yy + 12.0, 326.0, 9.0, frac, col, Some(1.0 - frac));
        c.text(gx + 338.0, yy + 20.0, 10.0, &pre.f_mono, &format!("{:.2}", frac), 0.5, col, 0.92, Align::Left);
    }
    c.text(gx, gy + 420.0, 9.0, &pre.f_mono, "SCRAM DAMPING 1 / REWIND TRIGGER MATCH 1", 0.6, [0.74, 0.98, 0.80], 0.88, Align::Left);

    tag_line(c, pre, PX + 26.0, PY + 34.0, "IODINE-135 / XENON-135 SPATIAL POISONING / 8 CELLS", [0.84, 1.0, 0.90], 0.92);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, [0.76, 0.56, 1.0], "I-135", 1.0);
    legend(c, pre, PX + PW - 26.0, PY + 54.0, hot, "XE-135", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, bank_col, 0.45);

    c.panel(RX, PY, RW, PH, bank_col);
    panel_header(c, pre, RX, PY, RW, "XENON + SCRAM", "I-135 / XE-135 COUPLED / AUTONOMOUS ROD SCRAM / ZERO CHECKPOINT", bank_col);
    let rows = [
        RowSpec { label: "SPATIAL CELLS", value: "8 / 3D 2x2x2", vcol: [0.86, 1.0, 0.92], vk: 0.95 },
        RowSpec { label: "I-135 / XE-135", value: "COUPLED", vcol: [0.86, 1.0, 0.92], vk: 0.95 },
        RowSpec { label: "SCRAM DAMPING", value: "1", vcol: A3, vk: 0.97 },
        RowSpec { label: "TRIGGER TICK", value: "13", vcol: A4, vk: 0.98 },
        RowSpec { label: "TRIGGER ASSEMBLY", value: "(1, 0, 0)", vcol: [0.86, 1.0, 0.92], vk: 0.95 },
        RowSpec { label: "REWIND TRIGGER MATCH", value: "1", vcol: A3, vk: 0.97 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "LANDAUER FLOOR", value: "0.000E0 J", vcol: A3, vk: 0.97 },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.40 + i as f32 * 0.26, row, bank_col);
    }
    let yy = PY + 552.0;
    let (st, stc) = if tl < 2.85 {
        ("POISONING / SCRAM ARMED", [0.82, 0.94, 0.88])
    } else if tl < 4.5 {
        ("SCRAM FIRED / DAMPING", hot)
    } else {
        ("TRIGGER MATCH / REWIND READY", A3)
    };
    c.text(x, yy + 22.0, 18.0, &pre.f_display, st, 1.0, stc, 0.95, Align::Left);
    c.text(right, yy + 20.0, 12.0, &pre.f_mono, &format!("ROD {:03}%", (drop * 100.0).round() as i32), 0.6, stc, 0.95, Align::Right);
    bar(c, x, yy + 32.0, right - x, 10.0, drop, stc, None);
    c.text(x, yy + 64.0, 9.5, &pre.f_mono, "SCRAM DAMPING 1 / STORED SNAPSHOTS 0 / REWIND MAX DELTA 0", 0.5, [0.74, 0.98, 0.80], 0.90, Align::Left);
    let chip_y = yy + 78.0;
    c.rrect(x, chip_y, right - x, 26.0, 7.0, mulc(bank_col, 0.10), 0.85);
    c.rrect_stroke(x, chip_y, right - x, 26.0, 7.0, 0.8, bank_col, 0.35);
    c.text(x + 12.0, chip_y + 17.5, 10.0, &pre.f_mono, "GATES 150,816 / TRIGGER (1,0,0) / REWIND MATCH 1", 0.5, [0.86, 0.98, 0.90], 0.92, Align::Left);

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "XENON 8: SCRAM DAMPING 1 / TRIGGER TICK 13 / TRIGGER (1,0,0) / STORED SNAPSHOTS 0", 0.6, [0.72, 0.98, 0.80], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "SPATIAL POISONING / AUTONOMOUS SCRAM / ZERO-CHECKPOINT LIFO REWIND", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ scene 4: exact rewind

fn rewind_signal(tick: f32) -> f32 {
    0.60 - 0.33 * (-tick * 0.085).exp() + 0.12 * (tick * 0.62).sin() * (-tick * 0.055).exp() + 0.16 * (-((tick - 13.0) * 0.34).powi(2)).exp()
}

pub fn draw_scene4(c: &mut Canvas, pre: &Pre, tl: f32) {
    let going_back = tl >= 3.6 && tl < 7.2;
    let recovered = tl >= 7.2;
    let accent = if recovered {
        A3
    } else if going_back {
        A2
    } else {
        A4
    };
    let tick = if tl < 3.6 {
        (tl / 3.6 * 32.0).clamp(0.0, 32.0)
    } else if tl < 7.2 {
        32.0 - (tl - 3.6) / 3.6 * 19.0
    } else {
        13.0
    };
    c.panel(PX, PY, PW, PH, accent);
    c.set_clip(PX + 2.0, PY + 2.0, PW - 4.0, PH - 4.0);
    c.glow(PX + PW * 0.5, PY + 420.0, 500.0, [0.14, 0.10, 0.28], 0.13);

    // Four-stage reversible pipeline.
    let stages = [
        ("CORE 3D", "KINETICS"),
        ("XENON", "SCRAM"),
        ("REVTRAIN", "4 MiB STATE"),
        ("REACTOR MESH", "512 CELLS"),
    ];
    let sx0 = PX + 66.0;
    let sw = 232.0;
    let sy = PY + 74.0;
    for i in 0..4 {
        let x = sx0 + i as f32 * (sw + 20.0);
        let active = recovered || (tick as usize / 8) == i;
        let col = if active { accent } else { [0.34, 0.46, 0.58] };
        c.rrect(x, sy, sw, 70.0, 12.0, [0.02, 0.035, 0.06], 0.80);
        c.rrect_topglow(x, sy, sw, 70.0, 12.0, col, 0.16);
        c.rrect_stroke(x, sy, sw, 70.0, 12.0, 1.0, col, 0.55);
        c.text(x + 17.0, sy + 31.0, 13.0, &pre.f_display, stages[i].0, 0.7, lerp3(col, WHITE, 0.45), 0.96, Align::Left);
        c.text(x + 17.0, sy + 55.0, 9.0, &pre.f_mono, stages[i].1, 0.9, MUTED, 0.9, Align::Left);
        if i < 3 {
            let ax = x + sw + 2.0;
            c.add_rect(ax, sy + 34.0, 16.0, 1.2, accent, 0.7);
            c.line(ax + 12.0, sy + 30.0, ax + 16.0, sy + 34.5, accent, 0.7, 1.2);
            c.line(ax + 12.0, sy + 39.0, ax + 16.0, sy + 34.5, accent, 0.7, 1.2);
        }
    }

    // Rewind graph.
    let gx0 = PX + 74.0;
    let gx1 = PX + PW - 74.0;
    let gy0 = PY + 194.0;
    let gy1 = PY + PH - 112.0;
    let gw = gx1 - gx0;
    let gh = gy1 - gy0;
    for i in 0..=5 {
        let yy = gy0 + gh * i as f32 / 5.0;
        c.add_rect(gx0, yy, gw, 0.7, [0.28, 0.40, 0.52], 0.18);
    }
    for i in 0..=32 {
        let xx = gx0 + gw * i as f32 / 32.0;
        c.add_rect(xx, gy0, 0.7, gh, [0.28, 0.40, 0.52], 0.11);
    }
    let val = |t: f32| -> f32 { rewind_signal(t) };
    // Full curve.
    let mut prev_full: Option<(f32, f32)> = None;
    for i in 0..=280 {
        let t = i as f32 / 280.0 * 32.0;
        let x = gx0 + gw * t / 32.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_full {
            c.line(px, py, x, y, accent, 0.15, 0.9);
        }
        prev_full = Some((x, y));
    }
    // Trigger tick marker at 13.
    let tx13 = gx0 + gw * 13.0 / 32.0;
    c.add_rect(tx13, gy0, 1.2, gh, [0.80, 0.62, 1.0], 0.48);
    let ty13 = gy1 - (val(13.0) / 1.05) * gh * 0.82 - gh * 0.08;
    c.tag(tx13 - 74.0, (gy0 + 24.0).max(ty13 - 42.0), 9.0, &pre.f_mono, "TRIGGER TICK 13", [0.88, 0.76, 1.0], 0.92);
    // Traveled trail.
    let lo = (tick - 3.4).max(0.0);
    let hi = tick;
    let mut prev_t: Option<(f32, f32)> = None;
    for i in 0..=180 {
        let t = lo + (hi - lo) * i as f32 / 180.0;
        let x = gx0 + gw * t / 32.0;
        let y = gy1 - (val(t) / 1.05) * gh * 0.82 - gh * 0.08;
        if let Some((px, py)) = prev_t {
            c.line(px, py, x, y, accent, 0.80, 2.0);
        }
        prev_t = Some((x, y));
    }
    let mx = gx0 + gw * tick / 32.0;
    let my = gy1 - (val(tick) / 1.05) * gh * 0.82 - gh * 0.08;
    c.ring(mx, my, 18.0, 2.0, accent, 0.86);
    c.glow(mx, my, 48.0, accent, 0.32);
    c.dot(mx, my, 4.2, lerp3(accent, WHITE, 0.45), 1.0);
    // Origin marker.
    let oy = gy1 - (val(0.0) / 1.05) * gh * 0.82 - gh * 0.08;
    let pr = 0.72 + 0.28 * pulse(tl, 0.9);
    c.ring(gx0, oy, 20.0 + if recovered { 4.0 * pr } else { 0.0 }, 1.8, if recovered { A3 } else { [0.72, 0.82, 0.94] }, 0.65 * pr);
    c.tag(gx0 + 28.0, (gy0 + 24.0).max(oy - 40.0), 9.0, &pre.f_mono, "ORIGIN TICK 0", [0.76, 0.86, 0.98], 0.88);
    c.text(gx0, gy0 - 12.0, 9.5, &pre.f_mono, "REVERSIBLE STATE TRACE / 32-TICK HORIZON", 0.65, MUTED, 0.88, Align::Left);
    c.text(gx1, gy0 - 12.0, 9.5, &pre.f_mono, &format!("TICK {:02} / 32", tick.round() as i32), 0.65, [0.80, 0.88, 1.0], 0.90, Align::Right);

    let bottom_tag = if tl < 3.6 {
        ("FORWARD TRACE / 32 TICKS / ZERO STORED SNAPSHOTS", [0.94, 0.90, 0.78])
    } else if going_back {
        ("LIFO UNCALL REWIND / TRIGGER TICK 13 / NO CHECKPOINTS", [1.0, 0.72, 0.96])
    } else {
        ("TRIGGER ASSEMBLY MATCH / STATE RECOVERED / MAX DELTA 0", [0.72, 0.98, 0.78])
    };
    tag_line(c, pre, PX + 26.0, PY + PH - 28.0, bottom_tag.0, bottom_tag.1, 0.92);
    tag_line(c, pre, PX + 26.0, PY + 34.0, "ZERO-CHECKPOINT FISSION REWIND / LIFO UNCALL", [0.96, 0.90, 0.78], 0.90);
    legend(c, pre, PX + PW - 26.0, PY + 34.0, accent, "BIT-EXACT STATE", 1.0);
    c.reset_clip();
    c.rrect_stroke(PX, PY, PW, PH, 16.0, 1.0, accent, 0.45);

    c.panel(RX, PY, RW, PH, accent);
    panel_header(c, pre, RX, PY, RW, "BIT-EXACT REWIND", "REVTRAIN 4 MiB CONSTANT STATE / 24-TICK CHAIN / UNCALL", accent);
    let rows = [
        RowSpec { label: "REVTRAIN STATE", value: "4 MiB / UNLEARN 0", vcol: [0.94, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "CHAIN / TAPE / CTX", value: "24 / 0 / 0", vcol: [0.94, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "STORED SNAPSHOTS", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "TRIGGER TICK / ASSEMBLY", value: "13 / (1,0,0)", vcol: [0.94, 0.92, 1.0], vk: 0.95 },
        RowSpec { label: "UNCALL REVERSAL", value: "BIT-EXACT", vcol: A3, vk: 0.97 },
        RowSpec { label: "REWIND MAX DELTA", value: "0", vcol: A4, vk: 0.98 },
        RowSpec { label: "REWIND TRIGGER MATCH", value: "1", vcol: if recovered { A3 } else { [0.48, 0.60, 0.70] }, vk: if recovered { 1.0 } else { 0.7 } },
    ];
    let x = RX + 36.0;
    let right = RX + RW - 36.0;
    for (i, row) in rows.iter().enumerate() {
        receipt_row(c, pre, x, right, PY + 110.0 + i as f32 * 47.0, tl, 0.30 + i as f32 * 0.22, row, accent);
    }
    c.text(RX + RW * 0.5, PY + 462.0, 23.0, &pre.f_mono, "MAX|DELTA| = 0.000000", 0.9, [1.0, 0.86, 0.50], 0.97, Align::Center);
    c.add_rect(x, PY + 478.0, right - x, 0.8, accent, 0.22);
    let (st, stc) = if recovered {
        ("STATE RECOVERED", A3)
    } else if going_back {
        ("<<< UNCALL REWIND", A2)
    } else {
        ("FORWARD >>>", A4)
    };
    c.text(x, PY + 528.0, 23.0, &pre.f_display, st, 1.2, stc, 0.97, Align::Left);
    c.text(right, PY + 528.0, 15.0, &pre.f_mono, &format!("TICK {:02} / 32", tick.round() as i32), 0.6, [0.74, 0.84, 0.96], 0.92, Align::Right);
    bar(c, x, PY + 548.0, right - x, 10.0, tick / 32.0, stc, None);
    if recovered {
        let a = 0.75 + 0.25 * pulse(tl, 1.6);
        c.text(x, PY + 596.0, 9.5, &pre.f_mono, "ZERO STORED SNAPSHOTS / TRIGGER ASSEMBLY (1,0,0) / LIFO UNCALL", 0.65, A3, a, Align::Left);
    } else {
        c.text(x, PY + 596.0, 9.5, &pre.f_mono, "REVCHECK MAX DELTA 0 / LANDAUER 0.000E0 J / NO STATE LOSS", 0.65, [0.60, 0.72, 0.86], 0.88, Align::Left);
    }

    c.text(64.0, 900.0, 11.0, &pre.f_mono, "VERILOG == COYOTE VM == HWX ANE / GARBAGE 0 / LANDAUER 0.000E0 J / MAX DELTA 0.000000", 0.6, [0.90, 0.82, 0.66], 0.88, Align::Left);
    c.text(64.0, 926.0, 10.0, &pre.f_medium, "ZERO-CHECKPOINT REWIND / 4 MiB CONSTANT STATE / THREE-PLANE PARITY", 1.4, DIM, 0.9, Align::Left);
}

// ------------------------------------------------------------ intro / outro

pub fn draw_intro(c: &mut Canvas, pre: &Pre, tl: f32) {
    let p = ease_out_cubic(((tl - 0.15) / 1.0).max(0.0));
    let out = 1.0 - smoothstep(2.35, 2.95, tl);
    let cx = 960.0;
    let cy = 540.0;
    // Fission chain-reaction orbits behind the title.
    for k in 0..5 {
        let rho = 0.55 + k as f32 * 0.16;
        let rx = 420.0 * rho;
        let ry = 220.0 * rho;
        let mut prev: Option<(f32, f32)> = None;
        for s in 0..=140 {
            let th = s as f32 / 140.0 * std::f32::consts::TAU + tl * 0.18 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let x = cx + rx * th.cos() * (1.0 + 0.16 * (th * 2.0).sin());
            let y = cy - 6.0 + ry * th.sin();
            if let Some((px, py)) = prev {
                let col = lerp3(A1, [1.0, 0.56, 0.30], (k as f32 / 4.0) * 0.62);
                c.line(px, py, x, y, col, 0.15 * p * out, 1.0);
            }
            prev = Some((x, y));
        }
    }
    // Eight energetic particles along the rings.
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + tl * 0.55;
        let x = cx + 540.0 * a.cos() * (0.90 + 0.08 * (i as f32).sin());
        let y = cy + 280.0 * a.sin() + 18.0 * (i as f32 * 1.7 + tl).sin();
        c.dot(x, y, 2.2, if i % 2 == 0 { [0.66, 0.92, 1.0] } else { [1.0, 0.72, 0.42] }, 0.52 * p * out);
    }
    c.glow(cx, cy - 10.0, 510.0, [0.95, 0.42, 0.24], 0.10 * p * out);
    c.glow(cx, cy - 10.0, 420.0, A1, 0.10 * p * out);
    let spacing = 22.0 - 12.0 * p;
    c.text_sh(cx, 548.0, 94.0, &pre.f_display, "FISSION-REV", spacing, WHITE, p * out, Align::Center);
    let lw = 700.0 * ease_out_cubic(((tl - 0.45) / 0.9).max(0.0));
    if lw > 1.0 {
        c.glow(cx, 586.0, lw * 0.35, [1.0, 0.56, 0.30], 0.12 * out);
        c.add_rect(cx - lw * 0.5, 584.5, lw, 1.6, [1.0, 0.56, 0.30], 0.85 * out);
        c.add_rect(cx - lw * 0.5, 584.0, lw, 0.7, [1.0, 0.90, 0.72], 0.40 * out);
    }
    let a_sub = smoothstep(0.75, 1.45, tl) * out;
    c.text(cx, 636.0, 18.0, &pre.f_medium, "EXACT-REVERSIBLE 3D FISSION KINETICS + BLIND TREATY VERIFICATION", 3.0, [0.86, 0.92, 1.0], 0.92 * a_sub, Align::Center);
    let a_small = smoothstep(1.15, 1.85, tl) * out;
    c.text(cx, 676.0, 11.0, &pre.f_mono, "PURE COYOTE-APPLE / RUST / BARE APPLE NEURAL ENGINE", 2.0, MUTED, 0.88 * a_small, Align::Center);
    c.text(cx, 424.0, 10.5, &pre.f_mono, "PROOF FILM", 5.0, [1.0, 0.72, 0.42], 0.80 * p * out, Align::Center);
    let bw = 560.0;
    let by0 = 470.0;
    let by1 = 704.0;
    let a_tick = smoothstep(0.4, 1.0, tl) * out;
    for &(bx, by, sx, sy) in &[
        (cx - bw, by0, 1.0f32, 1.0f32),
        (cx + bw, by0, -1.0, 1.0),
        (cx - bw, by1, 1.0, -1.0),
        (cx + bw, by1, -1.0, -1.0),
    ] {
        let xs = if sx > 0.0 { bx } else { bx - 18.0 };
        let ys = if sy > 0.0 { by } else { by - 18.0 };
        c.add_rect(xs, by, 18.0, 1.0, [1.0, 0.72, 0.42], 0.55 * a_tick);
        c.add_rect(bx, ys, 1.0, 18.0, [1.0, 0.72, 0.42], 0.55 * a_tick);
    }
}

pub fn draw_outro(c: &mut Canvas, pre: &Pre, tl: f32) {
    let p = ease_out_cubic((tl / 0.85).max(0.0));
    let cx = 960.0;
    c.glow(cx, 300.0, 460.0, [1.0, 0.56, 0.30], 0.09 * p);
    c.text(cx, 312.0, 42.0, &pre.f_display, "PROVEN ON BARE METAL", 3.0, WHITE, 0.97 * p, Align::Center);
    c.text(cx, 350.0, 11.5, &pre.f_medium, "FISSION-REV / EXACT-REVERSIBLE 3D FISSION KINETICS + BLIND TREATY VERIFICATION", 1.8, MUTED, 0.90 * smoothstep(0.2, 0.9, tl), Align::Center);
    let cards: [(&str, &str, Col); 6] = [
        ("MAX|DELTA|", "0.000000", A4),
        ("LANDAUER COST", "0.000E0 J", A3),
        ("CORE KERNEL", "32 FIELDS / 6 GROUPS", A1),
        ("REACTOR MESH", "512 CELLS / 2 SHARDS", A1),
        ("ANE 10K p99", "127.8 US", A3),
        ("VERILOG == VM == ANE", "BIT-EXACT", A2),
    ];
    let cw = 566.0f32;
    let ch = 126.0f32;
    let gx = 28.0f32;
    let gy = 24.0f32;
    let total_w = cw * 2.0 + gx;
    let x0 = (LW - total_w) * 0.5;
    let y0 = 404.0f32;
    for (i, &(label, value, accent)) in cards.iter().enumerate() {
        let col_i = i % 2;
        let row_i = i / 2;
        let rp = ease_out_cubic(((tl - 0.15 - i as f32 * 0.11) / 0.45).max(0.0));
        if rp <= 0.001 {
            continue;
        }
        let slide = (1.0 - rp) * 16.0;
        let x = x0 + col_i as f32 * (cw + gx);
        let y = y0 + row_i as f32 * (ch + gy) + slide;
        c.rrect(x, y, cw, ch, 14.0, [0.016, 0.030, 0.052], 0.78 * rp);
        c.rrect_topglow(x, y, cw, ch, 14.0, accent, 0.14 * rp);
        c.rrect_stroke(x, y, cw, ch, 14.0, 1.0, accent, 0.50 * rp);
        c.add_rect(x + 26.0, y + 26.0, 3.0, 16.0, accent, 0.95 * rp);
        c.text(x + 40.0, y + 39.0, 10.5, &pre.f_mono, label, 1.6, MUTED, 0.92 * rp, Align::Left);
        c.text(x + 28.0, y + 98.0, 30.0, &pre.f_display, value, 0.8, lerp3(accent, WHITE, 0.25), 0.97 * rp, Align::Left);
    }
    let pa = smoothstep(1.1, 1.7, tl);
    if pa > 0.01 {
        c.glow(cx, 878.0, 300.0, [1.0, 0.72, 0.42], 0.10 * pa);
        c.text(cx, 882.0, 14.0, &pre.f_mono, "github.com/savageAZfck/fission-rev", 1.2, [1.0, 0.78, 0.46], 0.94 * pa, Align::Center);
    }
}

// ------------------------------------------------------------ chrome

pub fn draw_chrome(c: &mut Canvas, pre: &Pre, t: f32, accent: Col) {
    c.glow(70.0, 40.0, 12.0, accent, 0.55);
    c.rrect(64.0, 34.0, 10.0, 10.0, 2.5, accent, 0.95);
    c.text(86.0, 47.0, 17.0, &pre.f_display, "FISSION-REV", 1.6, WHITE, 0.95, Align::Left);
    let xw = 86.0 + pre.f_display.width(17.0, "FISSION-REV", 1.6) + 18.0;
    c.add_rect(xw, 31.0, 1.0, 18.0, [0.30, 0.42, 0.54], 0.65);
    c.text(xw + 18.0, 46.0, 10.5, &pre.f_medium, "EXACT-REVERSIBLE 3D FISSION KINETICS / BLIND TREATY VERIFICATION", 1.2, MUTED, 0.90, Align::Left);
    let secs = t.max(0.0) as u32;
    let cs = ((t.max(0.0) - secs as f32) * 100.0) as u32;
    let tc = format!("00:{:02}.{:02}", secs, cs.min(99));
    c.text(1856.0, 46.0, 11.0, &pre.f_mono, &tc, 1.0, [0.72, 0.86, 0.96], 0.90, Align::Right);
    let tw = pre.f_mono.width(11.0, &tc, 1.0);
    c.text(1856.0 - tw - 22.0, 46.0, 10.0, &pre.f_mono, "4K / 60 FPS", 1.0, DIM, 0.9, Align::Right);
    c.add_rect(64.0, 66.0, 1792.0, 0.8, [0.24, 0.36, 0.48], 0.55);

    let bounds = [(T_S1, T_S2), (T_S2, T_S3), (T_S3, T_S4), (T_S4, T_OUTRO)];
    let labels = [
        "01  CORE KINETICS",
        "02  BLIND TREATY",
        "03  XENON SCRAM",
        "04  EXACT REWIND",
    ];
    let seg_w = 436.0f32;
    let gap = 16.0f32;
    let y = 1024.0f32;
    for i in 0..4 {
        let sx = 64.0 + i as f32 * (seg_w + gap);
        let (t0, t1) = bounds[i];
        let active = t >= t0 && t < t1;
        let done = t >= t1;
        let col = if active { accent } else if done { lerp3(accent, MUTED, 0.55) } else { [0.20, 0.30, 0.40] };
        c.rrect(sx, y, seg_w, 3.0, 1.5, col, if active { 0.95 } else { 0.55 });
        if active {
            let f = clamp01((t - t0) / (t1 - t0));
            let w = (seg_w * f).max(3.0);
            c.glow(sx + w, y + 1.5, 14.0, accent, 0.65);
            c.rrect(sx, y, w, 3.0, 1.5, accent, 1.0);
            c.rrect(sx + w - 2.0, y - 4.5, 4.0, 3.0, 1.0, [1.0, 1.0, 1.0], 0.90);
        }
        let lc = if active { accent } else if done { [0.56, 0.68, 0.80] } else { [0.34, 0.44, 0.55] };
        c.text(sx + 1.0, 1052.0, 9.5, &pre.f_medium, labels[i], 1.4, lc, if active { 0.96 } else { 0.85 }, Align::Left);
    }
    c.text(1856.0, 1052.0, 9.0, &pre.f_mono, "PROOF FILM / 40 SEC", 1.2, DIM, 0.85, Align::Right);
}

// ------------------------------------------------------------ frame dispatch

pub fn render_frame(c: &mut Canvas, pre: &Pre, t: f32) {
    draw_stars(c, pre, t);
    if t < T_S1 {
        draw_intro(c, pre, t);
        return;
    }
    if t < T_OUTRO {
        let (scene, tl) = if t < T_S2 {
            (1usize, t - T_S1)
        } else if t < T_S3 {
            (2usize, t - T_S2)
        } else if t < T_S4 {
            (3usize, t - T_S3)
        } else {
            (4usize, t - T_S4)
        };
        let accent = match scene {
            1 => A1,
            2 => A2,
            3 => if tl >= 2.85 { lerp3(A3, A4, 0.45) } else { A3 },
            _ => {
                if tl >= 7.2 {
                    A3
                } else if tl >= 3.6 {
                    A2
                } else {
                    A4
                }
            }
        };
        match scene {
            1 => draw_scene1(c, pre, tl),
            2 => draw_scene2(c, pre, tl),
            3 => draw_scene3(c, pre, tl),
            _ => draw_scene4(c, pre, tl),
        }
        draw_chrome(c, pre, t, accent);
    } else {
        draw_outro(c, pre, t - T_OUTRO);
    }
}
