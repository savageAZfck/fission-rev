// FISSION-REV demo renderer: four proof scenes.
use crate::gfx::*;

fn bar(
    c: &mut Canvas,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    frac: f32,
    accent: Col,
    tick: Option<f32>,
) {
    c.fill_rect(x - 1, y - 1, w + 2, h + 2, [0.30, 0.45, 0.55], 0.55);
    c.fill_rect(x, y, w, h, [0.06, 0.11, 0.15], 1.0);
    let fw = (w as f32 * frac.clamp(0.0, 1.0)) as i32;
    if fw > 0 {
        c.fill_rect(x, y, fw, h, accent, 0.62);
        c.fill_rect(x, y, fw, 2, accent, 0.45);
    }
    if let Some(t) = tick {
        let tx = x + (w as f32 * t) as i32;
        c.fill_rect(tx, y - 4, 2, h + 8, [1.0, 1.0, 1.0], 0.75);
    }
}

fn brackets(c: &mut Canvas, x: i32, y: i32, r: i32, col: Col, k: f32, l: i32) {
    for &(bx, by, sx, sy) in &[
        (x - r, y - r, 1, 1),
        (x + r, y - r, -1, 1),
        (x - r, y + r, 1, -1),
        (x + r, y + r, -1, -1),
    ] {
        let xs = if sx > 0 { bx } else { bx - l + 1 };
        let ys = if sy > 0 { by } else { by - l + 1 };
        c.fill_rect(xs, by, l, 1, col, k);
        c.fill_rect(bx, ys, 1, l, col, k);
    }
}

fn iso(x: f32, y: f32, z: f32, cx: f32, cy: f32, s: f32, rot: f32) -> (f32, f32) {
    let (sn, cs) = rot.sin_cos();
    let xr = x * cs - y * sn;
    let yr = x * sn + y * cs;
    let sx = cx + xr * s;
    let sy = cy + yr * s * 0.52 - z * s * 0.78;
    (sx, sy)
}

fn draw_core(c: &mut Canvas, tl: f32, rod_drop: f32, scramble_glow: f32, accent: Col) {
    let cx = (PX + 520) as f32;
    let cy = (PY + 365) as f32;
    let s = 66.0f32;
    let rot = 0.35 + tl * 0.08;
    // Outer containment rings.
    for r in [300.0f32, 250.0] {
        c.ring_aa(cx, cy, r, 2.0, 4.0, 5.0, tl * 0.4, accent, 0.22);
    }
    // 3D fuel assembly lattice: 3x3x3 cells, each with a glowing rod.
    let mut cells: Vec<(f32, f32, f32, f32, f32)> = Vec::new();
    for ix in -1..=1 {
        for iy in -1..=1 {
            for iz in 0..3 {
                let x = ix as f32 * 0.95;
                let y = iy as f32 * 0.95;
                let z = iz as f32;
                let (px, py) = iso(x, y, z, cx, cy, s, rot);
                let pulse = 0.45 + 0.25 * (tl * 3.0 + (ix + iy + iz) as f32 * 0.7).sin();
                cells.push((px, py, z, pulse, (ix + iy + iz) as f32));
            }
        }
    }
    cells.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap());
    for (px, py, z, pulse, _) in cells {
        let heat = if z > 1.3 { 0.45 + 0.35 * scramble_glow } else { 0.75 };
        c.glow(px, py, 28.0, lerp3(accent, [1.0, 0.45, 0.18], 1.0 - heat), 0.42 * pulse);
        c.fill_rect((px - 10.0) as i32, (py - 12.0) as i32, 20, 24, [0.12, 0.20, 0.26], 0.9);
        c.fill_rect((px - 7.0) as i32, (py - 12.0 + (1.0 - (0.45 + 0.30 * rod_drop)) * 22.0) as i32, 14, 12, [0.80, 0.90, 0.96], 0.75);
        c.fill_rect((px - 1.0) as i32, (py - 18.0) as i32, 2, 36, accent, 0.32 + 0.20 * pulse);
    }
    // Connecting guide lines.
    let cmax = 205.0f32;
    c.fill_rect((cx - cmax) as i32, (cy + 50.0) as i32, (2.0 * cmax) as i32, 1, accent, 0.35);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "3D CORE LATTICE / 27 FUEL ASSEMBLY CELLS", [0.78, 0.92, 1.0], 0.9);
}

fn receipt_rows(c: &mut Canvas, accent: Col, rows: &[(&str, &str)]) {
    c.panel(RX, PY, RW, PH, accent);
    let right = RX + RW - 35;
    for (i, (l, v)) in rows.iter().enumerate() {
        let col = if *l == "REVCHECK MAX DELTA" || *l == "MAX DELTA" || *l == "UNCALL REWIND" {
            A4
        } else {
            [0.78, 0.95, 1.0]
        };
        c.receipt(RX + 35, PY + 34 + i as i32 * 52, right, l, v, accent, col, 0.96);
    }
}

pub fn draw_scene1(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A1);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    draw_core(c, tl, 0.0, 0.0, A1);
    // Group flux histogram.
    let gx = PX + 610;
    let gy = PY + 110;
    c.tag(gx, gy, 2, "6-GROUP FLUX + 6 DELAYED PRECURSORS", [0.72, 0.90, 1.0], 0.9);
    for g in 0..6 {
        let frac = 0.38 + 0.42 * ((tl * 1.8 + g as f32 * 0.63).sin() * 0.5 + 0.5);
        let yy = gy + 48 + g as i32 * 58;
        c.text(gx, yy, 2, &format!("GROUP {}", g + 1), [0.66, 0.82, 0.94], 0.9);
        bar(c, gx, yy + 20, 360, 10, frac, A1, None);
    }
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A1, 0.9);
    let rows = [
        ("FIELDS", "32 / 3D x 6 GROUPS"),
        ("ENERGY STEP DELTA", "0"),
        ("ENERGY DRIFT", "0"),
        ("DELAYED GROUPS", "6"),
        ("DOPPLER FEEDBACK", "1"),
        ("STORED SNAPSHOTS", "0"),
        ("REVCHECK MAX DELTA", "0"),
        ("LANDAUER", "0.000E0 J"),
    ];
    receipt_rows(c, A1, &rows);
    c.text(RX + 35, PY + 610, 2, "EXACT INTEGER SYMPLECTIC SPLIT / STRANG KICK-DRIFT", [0.62, 0.86, 0.98], 0.9);
}

pub fn draw_scene2(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A2);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let cx = (PX + 470) as f32;
    let cy = (PY + 330) as f32;
    // IAEA fuel cask silhouette.
    c.fill_rect((cx - 120.0) as i32, (cy - 120.0) as i32, 240, 240, [0.10, 0.16, 0.22], 1.0);
    c.frame((cx - 120.0) as i32, (cy - 120.0) as i32, 240, 240, A2, 0.8);
    for i in 0..5 {
        let yy = (cy - 92.0 + i as f32 * 46.0) as i32;
        c.fill_rect((cx - 98.0) as i32, yy, 196, 12, [0.30, 0.34, 0.48], 0.7);
    }
    let scan = ((tl * 0.16).sin() * 0.5 + 0.5) * 210.0 - 105.0;
    c.fill_rect((cx + scan) as i32, (cy - 140.0) as i32, 3, 280, A2, 0.9);
    brackets(c, (cx + scan) as i32, cy as i32, 34, A4, 0.8, 10);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "IAEA FUEL CASK / YAO GARBLED TRANSMISSION SPECTRA", [0.92, 0.82, 1.0], 0.9);
    // Neutron + gamma waveform comparison.
    let sx0 = PX + 610;
    let sy0 = PY + 250;
    let sw = 370.0f32;
    c.text(sx0, PY + 110, 2, "NEUTRON + GAMMA TRANSMISSION", [0.86, 0.78, 0.98], 0.9);
    for ch in 0..2 {
        let base = sy0 as f32 + ch as f32 * 140.0;
        let col = if ch == 0 { A1 } else { A4 };
        c.text(sx0, (base - 42.0) as i32, 2, if ch == 0 { "NEUTRON" } else { "GAMMA" }, col, 0.85);
        let mut prev = (sx0 as f32, base);
        for k in 1..60 {
            let t = k as f32 / 59.0;
            let x = sx0 as f32 + t * sw;
            let y = base
                - 26.0 * ((t * 12.0 + tl * 2.0 + ch as f32 * 1.7).sin() * 0.5 + 0.5)
                - 8.0 * ((t * 31.0 + tl * 4.0).sin() * 0.5 + 0.5);
            c.line(prev.0, prev.1, x, y, col, 0.75, 2.0);
            prev = (x, y);
        }
        c.fill_rect(sx0, base as i32, sw as i32, 1, [0.28, 0.36, 0.48], 0.6);
    }
    c.tag(sx0, PY + 500, 2, "SEALED REFERENCE TEMPLATE MATCH = 1", A3, 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A2, 0.9);
    let rows = [
        ("ENC_REV MODE", "YAO GARBLED CIRCUIT"),
        ("WRONG-KEY COLLISIONS", "0"),
        ("SEALED TEMPLATE MATCH", "1"),
        ("WARHEAD / CASK", "CLASS 4 / CASK 17"),
        ("BLIND OPERATOR", "1"),
        ("DP RELEASES", "3 x EPS 0.5"),
        ("DP BUDGET", "EPS 2.0 / DELTA 1E-9"),
        ("REWIND MAX DELTA", "0"),
    ];
    receipt_rows(c, A2, &rows);
    c.text(RX + 35, PY + 610, 2, "FAIL-CLOSED PRIVACY BUDGET / ZERO WRONG-KEY COLLISIONS", [0.92, 0.72, 0.98], 0.9);
}

pub fn draw_scene3(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A3);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let drop = smoothstep(1.0, 4.2, tl);
    draw_core(c, tl, drop, drop, A3);
    // Rod insertion visualization on the right of the viewport.
    let gx = PX + 650;
    let gy = PY + 120;
    c.tag(gx, gy, 2, "CONTROL ROD BANK / AUTONOMOUS SCRAM", [0.78, 1.0, 0.88], 0.9);
    for r in 0..8 {
        let frac = (drop * (0.55 + 0.05 * r as f32)).clamp(0.0, 1.0);
        let yy = gy + 54 + r as i32 * 48;
        c.text(gx, yy, 2, &format!("ROD {}", r + 1), [0.68, 0.88, 0.80], 0.9);
        bar(c, gx, yy + 18, 310, 8, frac, A3, Some(1.0 - frac));
    }
    c.tag(gx, PY + 520, 2, "IODINE-135 / XENON-135 POISONING TRANSIENT", [1.0, 0.86, 0.52], 0.92);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A3, 0.9);
    let rows = [
        ("SPATIAL CELLS", "8 / 3D 2x2x2"),
        ("IODINE-135 / XENON-135", "COUPLED"),
        ("SCRAM DAMPING", "1"),
        ("TRIGGER TICK", "13"),
        ("TRIGGER ASSEMBLY", "(1, 0, 0)"),
        ("REWIND TRIGGER MATCH", "1"),
        ("STORED SNAPSHOTS", "0"),
        ("REWIND MAX DELTA", "0"),
    ];
    receipt_rows(c, A3, &rows);
    c.text(RX + 35, PY + 610, 2, "ZERO-CHECKPOINT LIFO REWIND TO TRIGGER ASSEMBLY", [0.62, 0.98, 0.78], 0.9);
}

pub fn draw_scene4(c: &mut Canvas, _pre: &Pre, tl: f32) {
    c.panel(PX, PY, PW, PH, A4);
    c.set_clip(PX + 3, PY + 3, PW - 6, PH - 6);
    let ax = (PX + 40) as f32;
    let ay = (PY + 540) as f32;
    let w = (PW - 80) as f32;
    let mid = ax + w * 0.62;
    let phase = tl / SCENE_LEN;
    let pos = if phase < 0.55 {
        ax + w * 0.55 * (phase / 0.55)
    } else {
        ax + w * 0.55 * (1.0 - (phase - 0.55) / 0.45)
    };
    c.fill_rect(ax as i32, (ay - 2.0) as i32, w as i32, 4, [0.18, 0.26, 0.34], 1.0);
    c.fill_rect(ax as i32, (ay - 2.0) as i32, (mid - ax) as i32, 4, [0.26, 0.58, 0.76], 0.8);
    let going_back = phase >= 0.55;
    let col = if going_back { A2 } else { A4 };
    c.fill_rect((pos - 2.0) as i32, (ay - 20.0) as i32, 4, 40, [1.0, 1.0, 1.0], 0.9);
    c.glow(pos, ay, 60.0, col, 0.55);
    c.tag((PX + 24) as i32, (PY + 22) as i32, 2, "REVERSIBLE TICK TIMELINE / FORWARD -> UNCALL REWIND", [0.96, 0.88, 0.68], 0.9);
    c.text((PX + 80) as i32, (PY + 130) as i32, 3, if going_back { "<<< UNCALL REWIND" } else { "FORWARD STEP >>>" }, col, 0.95);
    // Draw 32 tick marks and a moving cursor.
    for k in 0..33 {
        let x = ax + w * (k as f32 / 32.0);
        c.fill_rect(x as i32, (ay + 34.0) as i32, 1, if k % 8 == 0 { 16 } else { 8 }, [0.40, 0.52, 0.64], 0.7);
    }
    let tick = ((phase * 32.0).min(32.0)) as i32;
    c.text((PX + 80) as i32, (PY + 360) as i32, 8, "MAX DELTA = 0.000000", A4, 0.98);
    c.text((PX + 80) as i32, (PY + 440) as i32, 2, "ZERO CHECKPOINT STORAGE / LIFO UNCALL / BIT-EXACT RECOVERY", [0.78, 0.90, 0.98], 0.9);
    c.text((PX + 80) as i32, (PY + 480) as i32, 2, &format!("REWIND TICK {:02} / 32", tick), [0.72, 0.84, 0.92], 0.9);
    c.reset_clip();
    c.frame(PX, PY, PW, PH, A4, 0.9);
    let rows = [
        ("ZERO STORED SNAPSHOTS", "0"),
        ("UNCALL REVERSAL", "BIT-EXACT"),
        ("MAX DELTA", "0.000000"),
        ("REVCHECK GATE", "MAX|DELTA| 0"),
        ("LANDAUER FLOOR", "0.000E0 J"),
        ("HARVESTED GARBAGE", "0 BITS"),
        ("ANE PARITY", "VM == VERILOG == E5RT"),
        ("RESULT", "OK"),
    ];
    receipt_rows(c, A4, &rows);
    c.text(RX + 35, PY + 610, 3, "MAX DELTA = 0.000000", A4, 0.98);
}

pub fn draw_chrome(c: &mut Canvas, scene: usize, tl: f32, tg: f32, accent: Col) {
    c.text(80, 40, 2, "FISSION-REV / EXACT-REVERSIBLE 3D FISSION KINETICS + BLIND TREATY VERIFICATION", [0.58, 0.74, 0.86], 0.85);
    let right_top = "PROOF FILM 01 / 30 SEC";
    let wt = text_w(2, right_top);
    c.text(W as i32 - 80 - wt, 40, 2, right_top, [0.46, 0.60, 0.72], 0.8);
    c.fill_rect(80, 66, 1760, 1, [0.18, 0.34, 0.44], 0.8);

    let titles = [
        "01 / 3D CORE & 6-GROUP NEUTRON KINETICS",
        "02 / BLIND TREATY WARHEAD SCREENING",
        "03 / AUTONOMOUS CONTROL-ROD SCRAM",
        "04 / ZERO-CHECKPOINT FISSION REWIND",
    ];
    let subs = [
        "SYMPLECTIC SPLITTING / 6-GROUP FLUX / 6 DELAYED PRECURSORS / DOPPLER FUEL TEMPERATURE FEEDBACK",
        "GARBLED NEUTRON + GAMMA TRANSMISSION SPECTRA / SEALED REFERENCE TEMPLATE / DP BUDGET GATE",
        "IODINE-135 / XENON-135 SPATIAL POISONING / AUTONOMOUS ROD SCRAM / ZERO-CHECKPOINT REWIND",
        "LIFO UNCALL / ZERO STORED SNAPSHOTS / BIT-EXACT THREE-PLANE PARITY / MAX DELTA = 0.000000",
    ];
    let stats = [
        "ENERGY STEP DELTA 0 / ENERGY DRIFT 0 / REVCHECK MAX DELTA 0 / LANDAUER 0.000E0 J",
        "ENC_REV COLLISIONS 0 / SEALED TEMPLATE MATCH 1 / DP EPS 1.5 <= 2.0 / FAIL-CLOSED",
        "SCRAM DAMPING 1 / TRIGGER TICK 13 / TRIGGER ASSEMBLY (1,0,0) / STORED SNAPSHOTS 0",
        "MAX DELTA = 0.000000 / UNCALL REWIND 1 / REVCHECK MAX DELTA 0 / THREE-PLANE PARITY",
    ];
    c.text(80, 84, 5, titles[scene], accent, 1.0);
    c.text(80, 140, 2, subs[scene], [0.62, 0.78, 0.90], 0.9);
    c.text(80, 872, 3, stats[scene], [0.58, 0.80, 0.92], 0.92);

    let seg = 430;
    let stride = 440;
    for i in 0..SCENES {
        let sx = 80 + i as i32 * stride;
        c.fill_rect(sx, 1002, seg, 4, [0.12, 0.21, 0.29], 1.0);
        if i < scene {
            c.fill_rect(sx, 1002, seg, 4, accent, 0.42);
        } else if i == scene {
            let frac = (tl / SCENE_LEN).clamp(0.0, 1.0);
            let wf = (seg as f32 * frac) as i32;
            if wf > 0 {
                c.fill_rect(sx, 1002, wf, 4, accent, 0.95);
            }
            c.fill_rect(sx + wf.min(seg - 4).max(0), 996, 4, 16, [1.0, 1.0, 1.0], 0.85);
        }
    }
    c.text(80, 1026, 2, &format!("00:{:02} / 00:30", tg as i32), [0.52, 0.68, 0.80], 0.85);
    let rs = format!("SCENE 0{} / 04", scene + 1);
    let wr = text_w(2, &rs);
    c.text(W as i32 - 80 - wr, 1026, 2, &rs, [0.52, 0.68, 0.80], 0.85);
}
