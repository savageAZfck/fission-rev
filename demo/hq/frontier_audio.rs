// FISSION-REV frontier film: original procedural 48 kHz stereo soundtrack (pure Rust, std only).
// Five paired acts at 120 BPM: Dm9 / Bbmaj7 / Fmaj9 / Cadd9, pads, sub bass,
// arpeggio with ping-pong delay, pulse, glass bells, shard pings, risers/impacts,
// rewind shimmer and a resolved outro.
use std::f32::consts::TAU;
use std::fs::File;
use std::io::Write;

const SR: usize = 48000;
pub const DUR: f32 = 48.0;

const T_S1: f32 = 3.0;
const T_S2: f32 = 11.0;
const T_S3: f32 = 19.0;
const T_S4: f32 = 27.0;
const T_S5: f32 = 35.0;
const T_OUTRO: f32 = 43.0;

fn midi(m: f32) -> f32 {
    440.0 * 2.0f32.powf((m - 69.0) / 12.0)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

struct Buf {
    l: Vec<f32>,
    r: Vec<f32>,
    seed: u32,
}

impl Buf {
    fn new() -> Buf {
        Buf {
            l: vec![0.0; (SR as f32 * DUR) as usize],
            r: vec![0.0; (SR as f32 * DUR) as usize],
            seed: 0x9E37_79B9,
        }
    }
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        ((self.seed & 0xFFFFFF) as f32 / 0xFFFFFF as f32) * 2.0 - 1.0
    }
    #[inline]
    fn pan(&mut self, i: usize, v: f32, pan: f32) {
        if i >= self.l.len() {
            return;
        }
        let p = pan.max(-1.0).min(1.0);
        let gl = (0.5 - 0.5 * p).sqrt() * 1.14;
        let gr = (0.5 + 0.5 * p).sqrt() * 1.14;
        self.l[i] += v * gl;
        self.r[i] += v * gr;
    }
}

fn env_at(t: f32, t0: f32, dur: f32, atk: f32, rel: f32) -> f32 {
    if t < t0 || t > t0 + dur {
        return 0.0;
    }
    smoothstep(t0, t0 + atk, t) * (1.0 - smoothstep(t0 + dur - rel, t0 + dur, t))
}

fn section_amp(t: f32) -> f32 {
    if t < T_S1 {
        0.72
    } else if t < T_S2 {
        0.90
    } else if t < T_S3 {
        0.96
    } else if t < T_S4 {
        1.00
    } else if t < T_S5 {
        1.02
    } else if t < T_OUTRO {
        1.06
    } else {
        1.02
    }
}

fn add_pad(buf: &mut Buf, notes: &[f32], t0: f32, dur: f32, amp: f32) {
    let i0 = ((t0.max(0.0)) * SR as f32) as usize;
    let i1 = (((t0 + dur).min(DUR)) * SR as f32) as usize;
    for (ni, &m) in notes.iter().enumerate() {
        let f = midi(m);
        let pan = if ni % 2 == 0 { -0.52 } else { 0.52 };
        for det in 0..3 {
            let df = 1.0 + match det {
                0 => -0.0021,
                1 => 0.0,
                _ => 0.0021,
            };
            let pn = match det {
                0 => pan,
                1 => -pan * 0.65,
                _ => pan * 0.30,
            };
            for i in i0..i1 {
                let t = i as f32 / SR as f32;
                let e = env_at(t, t0, dur, 1.15, 1.85) * amp;
                if e <= 0.0 {
                    continue;
                }
                let vibr = 1.0 + 0.0028 * (t * 0.19 + ni as f32 * 0.8).sin();
                let ph = TAU * f * df * vibr * t;
                let v = (ph.sin() + 0.32 * (2.0 * ph).sin() + 0.10 * (3.0 * ph).sin()) * e;
                buf.pan(i, v, pn);
            }
        }
    }
}

fn add_shimmer_pad(buf: &mut Buf, notes: &[f32], t0: f32, dur: f32, amp: f32) {
    let i0 = ((t0.max(0.0)) * SR as f32) as usize;
    let i1 = (((t0 + dur).min(DUR)) * SR as f32) as usize;
    for (ni, &m) in notes.iter().enumerate() {
        let f = midi(m);
        let pan = if ni % 2 == 0 { 0.60 } else { -0.60 };
        for i in i0..i1 {
            let t = i as f32 / SR as f32;
            let e = env_at(t, t0, dur, 1.8, 2.2) * amp;
            if e <= 0.0 {
                continue;
            }
            let trem = 0.72 + 0.28 * (TAU * 0.21 * t + ni as f32).sin();
            let ph = TAU * f * t;
            let v = (ph.sin() + 0.20 * (3.0 * ph).sin()) * e * trem;
            buf.pan(i, v, pan);
        }
    }
}

fn add_sub(buf: &mut Buf, m: f32, t0: f32, dur: f32, amp: f32) {
    let f = midi(m);
    let i0 = (t0.max(0.0) * SR as f32) as usize;
    let i1 = ((t0 + dur).min(DUR) * SR as f32) as usize;
    for i in i0..i1 {
        let t = i as f32 / SR as f32;
        let e = env_at(t, t0, dur, 0.12, 0.34) * amp;
        let ph = TAU * f * t;
        let v = (ph.sin() + 0.20 * (2.0 * ph).sin() + 0.06 * (3.0 * ph).sin()) * e;
        buf.l[i] += v * 0.72;
        buf.r[i] += v * 0.72;
    }
}

fn add_pluck(buf: &mut Buf, m: f32, t0: f32, amp: f32, pan: f32, decay: f32) {
    let f = midi(m);
    let i0 = (t0 * SR as f32) as usize;
    if i0 >= buf.l.len() {
        return;
    }
    let dur = 1.0f32;
    let i1 = (((t0 + dur) * SR as f32) as usize).min(buf.l.len());
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let e = (-dt / decay).exp() * smoothstep(0.0, 0.005, dt);
        let ph = TAU * f * (dt - 0.0005 * dt * dt * 8.0);
        let v = (ph.sin() + 0.30 * (2.0 * ph).sin() + 0.11 * (3.0 * ph).sin()) * e * amp;
        buf.pan(i, v, pan);
    }
}

fn add_bell(buf: &mut Buf, m: f32, t0: f32, amp: f32, pan: f32) {
    let f = midi(m);
    let i0 = (t0 * SR as f32) as usize;
    let i1 = (((t0 + 3.0) * SR as f32) as usize).min(buf.l.len());
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let e = (-dt / 0.83).exp() * smoothstep(0.0, 0.004, dt) * amp;
        let ph = TAU * f * dt;
        let ph2 = TAU * f * 2.756 * dt;
        let ph3 = TAU * f * 5.404 * dt;
        let ph4 = TAU * f * 8.933 * dt;
        let v = (ph.sin()
            + 0.42 * (ph2).sin() * (-dt / 0.24).exp()
            + 0.17 * (ph3).sin() * (-dt / 0.10).exp()
            + 0.06 * (ph4).sin() * (-dt / 0.045).exp())
            * e;
        buf.pan(i, v, pan);
    }
}

fn add_glass(buf: &mut Buf, m: f32, t0: f32, amp: f32, pan: f32) {
    let f = midi(m);
    let i0 = (t0 * SR as f32) as usize;
    if i0 >= buf.l.len() {
        return;
    }
    let i1 = (((t0 + 1.4) * SR as f32) as usize).min(buf.l.len());
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let e = (-dt / 0.34).exp() * smoothstep(0.0, 0.003, dt) * amp;
        let ph = TAU * f * dt;
        let v = (ph.sin() + 0.30 * (TAU * f * 2.0 * dt).sin() + 0.12 * (TAU * f * 4.01 * dt).sin()) * e;
        buf.pan(i, v, pan);
    }
}

fn add_pulse(buf: &mut Buf, t0: f32, amp: f32) {
    let i0 = (t0 * SR as f32) as usize;
    let i1 = (((t0 + 0.46) * SR as f32) as usize).min(buf.l.len());
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let f = 40.0 + 28.0 * (-dt / 0.042).exp();
        let e = (-dt / 0.14).exp() * smoothstep(0.0, 0.004, dt) * amp;
        let ph = TAU * f * dt;
        let v = (ph.sin() + 0.14 * (2.0 * ph).sin()) * e;
        buf.l[i] += v * 0.76;
        buf.r[i] += v * 0.76;
    }
}

fn add_tick(buf: &mut Buf, t0: f32, freq: f32, amp: f32, pan: f32) {
    let i0 = (t0 * SR as f32) as usize;
    if i0 >= buf.l.len() {
        return;
    }
    let i1 = (((t0 + 0.10) * SR as f32) as usize).min(buf.l.len());
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let e = (-dt / 0.015).exp() * smoothstep(0.0, 0.0015, dt) * amp;
        let v = (TAU * freq * dt).sin() * e;
        buf.pan(i, v, pan);
    }
}

fn add_riser(buf: &mut Buf, tb: f32) {
    let dur = 1.0f32;
    let i0 = (((tb - dur).max(0.0)) * SR as f32) as usize;
    let i1 = ((tb * SR as f32) as usize).min(buf.l.len());
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in i0..i1 {
        let t = i as f32 / SR as f32;
        let u = ((t - (tb - dur)) / dur).max(0.0).min(1.0);
        let e = u * u * 0.048;
        let n1 = buf.noise();
        let n2 = buf.noise();
        lp += (0.035 + 0.24 * u) * (n1 - lp);
        lp2 += (0.035 + 0.24 * u) * (n2 - lp2);
        let sw = (TAU * (180.0 + 1700.0 * u * u) * t).sin() * 0.18;
        buf.pan(i, (lp + sw) * e, -0.48);
        buf.pan(i, (lp2 + sw) * e, 0.48);
    }
}

fn add_sweep(buf: &mut Buf, t0: f32, dur: f32, amp: f32) {
    let i0 = (t0.max(0.0) * SR as f32) as usize;
    let i1 = (((t0 + dur).min(DUR)) * SR as f32) as usize;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in i0..i1 {
        let t = i as f32 / SR as f32;
        let u = ((t - t0) / dur).max(0.0).min(1.0);
        let e = (u * u * (1.0 - smoothstep(0.90, 1.0, u))) * amp;
        let n1 = buf.noise();
        let n2 = buf.noise();
        lp += (0.02 + 0.18 * u) * (n1 - lp);
        lp2 += (0.02 + 0.18 * u) * (n2 - lp2);
        let sw = (TAU * (240.0 + 1200.0 * u) * (t - t0)).sin() * 0.20;
        buf.pan(i, (lp + sw) * e, -0.55);
        buf.pan(i, (lp2 + sw) * e, 0.55);
    }
}

fn add_impact(buf: &mut Buf, tb: f32, amp: f32) {
    let i0 = (tb.max(0.0) * SR as f32) as usize;
    let i1 = (((tb + 1.5).min(DUR)) * SR as f32) as usize;
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - tb;
        let f = 42.0 + 64.0 * (-dt / 0.085).exp();
        let e = (-dt / 0.40).exp() * smoothstep(0.0, 0.005, dt) * amp;
        let v = (TAU * f * dt).sin() * e;
        let n1 = buf.noise();
        let n2 = buf.noise();
        lp += 0.045 * (n1 - lp);
        lp2 += 0.045 * (n2 - lp2);
        let ne = (-dt / 0.11).exp() * amp * 0.26;
        buf.pan(i, v * 0.70 + lp * ne, -0.36);
        buf.pan(i, v * 0.70 + lp2 * ne, 0.36);
    }
}

fn add_rewind_sweep(buf: &mut Buf, t0: f32, t1: f32, amp: f32) {
    let i0 = (t0 * SR as f32) as usize;
    let i1 = (t1 * SR as f32) as usize;
    if i0 >= buf.l.len() {
        return;
    }
    let i1 = i1.min(buf.l.len());
    let mut lp = 0.0f32;
    let mut lp2 = 0.0f32;
    for i in i0..i1 {
        let t = i as f32 / SR as f32;
        let u = ((t - t0) / (t1 - t0)).max(0.0).min(1.0);
        let e = smoothstep(0.0, 0.18, u) * (1.0 - smoothstep(0.88, 1.0, u)) * amp;
        let m = 86.0 - 24.0 * u;
        let f = midi(m);
        let trem = 0.68 + 0.32 * (TAU * 11.0 * (t - t0)).sin();
        let v = (TAU * f * (t - t0)).sin() * e * trem;
        let n1 = buf.noise();
        let n2 = buf.noise();
        lp += (0.04 + 0.12 * (1.0 - u)) * (n1 - lp);
        lp2 += (0.04 + 0.12 * (1.0 - u)) * (n2 - lp2);
        buf.pan(i, v * 0.55 + lp * e * 0.30, -0.58);
        buf.pan(i, v * 0.55 + lp2 * e * 0.30, 0.58);
    }
}

fn add_stamp(buf: &mut Buf, t0: f32, amp: f32) {
    let i0 = (t0 * SR as f32) as usize;
    if i0 >= buf.l.len() {
        return;
    }
    let i1 = (((t0 + 0.16) * SR as f32) as usize).min(buf.l.len());
    let mut lp = 0.0f32;
    for i in i0..i1 {
        let dt = i as f32 / SR as f32 - t0;
        let e = (-dt / 0.042).exp() * smoothstep(0.0, 0.002, dt) * amp;
        let n = buf.noise();
        lp += 0.35 * (n - lp);
        let v = (TAU * 160.0 * dt).sin() * e * 0.7 + lp * e * 0.7;
        buf.pan(i, v, 0.0);
    }
}

pub fn write_wav(path: &str) {
    let mut buf = Buf::new();
    // 24 bars of 2 s at 120 BPM: Dm9 -> Bbmaj7 -> Fmaj9 -> Cadd9.
    let chords: [&[f32]; 4] = [
        &[50.0, 57.0, 60.0, 64.0, 65.0],
        &[46.0, 53.0, 57.0, 62.0, 65.0],
        &[41.0, 48.0, 53.0, 57.0, 60.0, 64.0],
        &[36.0, 43.0, 48.0, 52.0, 55.0, 62.0],
    ];
    let bass: [f32; 4] = [38.0, 34.0, 41.0, 36.0];
    let bar = 2.0f32;

    // Warm pad bed with overlapping bars and bright upper shimmer.
    for b in 0..24 {
        let t0 = b as f32 * bar;
        let ci = b % 4;
        let a = 0.031 * section_amp(t0 + 0.2);
        add_pad(&mut buf, chords[ci], t0 - 0.18, 2.55, a);
        if b % 2 == 1 || b == 0 {
            let high: Vec<f32> = chords[ci].iter().map(|m| m + 12.0).collect();
            add_shimmer_pad(&mut buf, &high[..3.min(high.len())], t0 - 0.1, 2.4, 0.0125 * section_amp(t0));
        }
        // Sub bass enters softly in the intro and anchors the rest of the film.
        let sub_gain = if b < 2 { 0.050 } else { 0.095 };
        add_sub(&mut buf, bass[ci], t0, 1.92, sub_gain);
    }

    // Arpeggio from the first act through the outro start.
    let arp_pattern = [0usize, 2, 1, 3, 2, 0, 3, 1, 4, 2, 1, 3, 2, 4, 0, 3];
    let step = 0.25f32;
    let arp_start = T_S1;
    let arp_end = T_OUTRO - 0.15;
    let mut arp_l = vec![0.0f32; buf.l.len()];
    let mut arp_r = vec![0.0f32; buf.l.len()];
    let mut n_step = 0usize;
    let mut t = arp_start;
    while t < arp_end {
        let b = (t / bar) as usize;
        let ci = b % 4;
        let notes = chords[ci];
        let idx = arp_pattern[n_step % arp_pattern.len()];
        let mut m = notes[idx % notes.len()] + 24.0;
        if n_step % 8 == 7 {
            m += 12.0;
        }
        if t >= T_S5 && t < T_OUTRO && n_step % 4 == 2 {
            m += 12.0;
        }
        let fade = if t > arp_end - 1.4 {
            ((arp_end - t) / 1.4).max(0.0)
        } else {
            1.0
        };
        let accent = if n_step % 4 == 0 { 1.0 } else { 0.70 };
        let amp = 0.047 * accent * fade * section_amp(t);
        let pan: f32 = if n_step % 2 == 0 { -0.44 } else { 0.44 };
        let f = midi(m);
        let i0 = (t * SR as f32) as usize;
        let i1 = (((t + 0.95) * SR as f32) as usize).min(buf.l.len());
        for i in i0..i1 {
            let dt = i as f32 / SR as f32 - t;
            let e = (-dt / 0.17).exp() * smoothstep(0.0, 0.004, dt);
            let ph = TAU * f * dt;
            let v = (ph.sin() + 0.24 * (2.0 * ph).sin() + 0.08 * (3.0 * ph).sin()) * e * amp;
            let gl = (0.5 - 0.5 * pan).sqrt() * 1.14;
            let gr = (0.5 + 0.5 * pan).sqrt() * 1.14;
            arp_l[i] += v * gl;
            arp_r[i] += v * gr;
        }
        n_step += 1;
        t += step;
    }
    // Stereo ping-pong delay gives the arp width and depth.
    let d = (0.4375 * SR as f32) as usize;
    let n = buf.l.len();
    for i in 0..n {
        let mut l = arp_l[i];
        let mut r = arp_r[i];
        if i >= d {
            l += 0.36 * arp_r[i - d];
            r += 0.36 * arp_l[i - d];
        }
        if i >= 2 * d {
            l += 0.15 * arp_l[i - 2 * d];
            r += 0.15 * arp_r[i - 2 * d];
        }
        if i >= 3 * d {
            l += 0.06 * arp_r[i - 3 * d];
            r += 0.06 * arp_l[i - 3 * d];
        }
        buf.l[i] += l;
        buf.r[i] += r;
    }

    // Heartbeat pulse on the 120 BPM grid.
    let beat = 0.5f32;
    let mut bt = T_S1;
    let mut bi = 0usize;
    while bt < T_OUTRO - 0.2 {
        let fade = if bt < 5.0 {
            (bt - T_S1) / 2.0
        } else if bt > T_OUTRO - 1.6 {
            ((T_OUTRO - 0.2 - bt) / 1.4).max(0.0)
        } else {
            1.0
        };
        let amp = if bi % 4 == 0 { 0.100 } else { 0.066 } * fade * section_amp(bt);
        add_pulse(&mut buf, bt, amp);
        bt += beat;
        bi += 1;
    }

    // Act transitions and midpoints: risers, impacts, modal bells.
    let act_starts = [T_S1, T_S2, T_S3, T_S4, T_S5, T_OUTRO];
    for &tb in &act_starts {
        add_riser(&mut buf, tb);
        add_impact(&mut buf, tb, 0.15);
    }
    // Opening and act-boundary bell motifs.
    let motifs: [&[f32]; 6] = [
        &[74.0, 81.0, 86.0],
        &[77.0, 81.0, 88.0],
        &[74.0, 79.0, 86.0],
        &[76.0, 83.0, 88.0],
        &[79.0, 86.0, 91.0],
        &[74.0, 81.0, 86.0, 93.0],
    ];
    for (k, &t0) in act_starts.iter().enumerate() {
        for (j, &m) in motifs[k].iter().enumerate() {
            add_bell(&mut buf, m, t0 + 0.04 + j as f32 * 0.055, 0.034, -0.56 + j as f32 * 0.52);
        }
    }
    // Midpoint sweeps and soft marks.
    for &tb in &[7.0f32, 15.0, 23.0, 31.0, 39.0] {
        add_sweep(&mut buf, tb - 0.65, 0.72, 0.036);
        add_impact(&mut buf, tb, 0.07);
        for (j, &m) in [86.0f32, 88.0, 93.0].iter().enumerate() {
            add_glass(&mut buf, m, tb + j as f32 * 0.045, 0.030, -0.4 + j as f32 * 0.4);
        }
    }

    // Act 1: clock ticks, rewind sweep, recovery bell at tick 437.
    let mut ct = T_S1 + 0.25;
    while ct < T_S2 - 0.2 {
        add_tick(&mut buf, ct, 2100.0, 0.012, if ((ct * 4.0) as i32) % 2 == 0 { -0.35 } else { 0.35 });
        ct += 0.25;
    }
    add_rewind_sweep(&mut buf, 7.65, 9.35, 0.085);
    add_bell(&mut buf, 86.0, 9.38, 0.052, -0.25);
    add_bell(&mut buf, 93.0, 9.43, 0.042, 0.25);
    add_glass(&mut buf, 81.0, 9.62, 0.04, 0.0);

    // Act 2: glass cryptography pulses and tomography ping.
    let mut gt = T_S2 + 0.5;
    let mut gi = 0usize;
    while gt < T_S3 - 0.4 {
        let notes = [86.0f32, 90.0, 93.0, 98.0, 93.0, 90.0, 88.0, 93.0];
        add_glass(&mut buf, notes[gi % notes.len()], gt, 0.034, if gi % 2 == 0 { -0.50 } else { 0.50 });
        gi += 1;
        gt += 0.5;
    }
    add_sweep(&mut buf, 14.25, 0.85, 0.028);
    add_bell(&mut buf, 88.0, 15.02, 0.048, 0.30);
    add_bell(&mut buf, 95.0, 15.10, 0.036, -0.30);
    add_glass(&mut buf, 93.0, 15.35, 0.038, 0.0);

    // Act 3: heavier pulse, fault ticks and protected-envelope chord.
    let mut ft = T_S3 + 0.25;
    let mut fi = 0usize;
    while ft < T_S4 - 0.3 {
        if fi % 2 == 0 {
            add_tick(&mut buf, ft, 1500.0, 0.014, if fi % 4 == 0 { -0.42 } else { 0.42 });
        }
        ft += 0.25;
        fi += 1;
    }
    for (k, &m) in [62.0f32, 69.0, 74.0, 77.0].iter().enumerate() {
        add_bell(&mut buf, m, 22.65 + k as f32 * 0.055, 0.038, -0.5 + k as f32 * 0.34);
    }

    // Act 4: alternating shard pings, passport stamps and reconcile chime.
    for k in 0..12 {
        let tt = T_S4 + 0.4 + k as f32 * 0.5;
        add_glass(&mut buf, if k % 2 == 0 { 88.0 } else { 93.0 }, tt, 0.030, if k % 2 == 0 { -0.62 } else { 0.62 });
    }
    for k in 0..5 {
        add_stamp(&mut buf, T_S4 + 1.3 + k as f32 * 1.15, 0.040);
    }
    add_bell(&mut buf, 91.0, 32.85, 0.044, 0.22);
    add_bell(&mut buf, 86.0, 32.95, 0.040, -0.22);
    add_glass(&mut buf, 98.0, 33.35, 0.036, 0.0);

    // Act 5: tense high glass motif and ZK digital chirps.
    let zk_notes = [98.0f32, 93.0, 100.0, 95.0, 102.0, 95.0, 100.0, 93.0];
    let mut zt = T_S5 + 0.35;
    let mut zi = 0usize;
    while zt < T_OUTRO - 0.4 {
        add_glass(&mut buf, zk_notes[zi % zk_notes.len()], zt, 0.030, if zi % 2 == 0 { -0.48 } else { 0.48 });
        zi += 1;
        zt += 0.375;
    }
    for (k, &m) in [74.0f32, 81.0, 86.0].iter().enumerate() {
        add_bell(&mut buf, m, 39.15 + k as f32 * 0.06, 0.042, -0.45 + k as f32 * 0.45);
    }
    add_sweep(&mut buf, 38.65, 0.9, 0.034);

    // Outro resolution: long soft chord + cascade bells.
    for (k, &m) in [62.0f32, 69.0, 74.0, 81.0].iter().enumerate() {
        add_bell(&mut buf, m, T_OUTRO + 0.10 + k as f32 * 0.09, 0.040, -0.48 + k as f32 * 0.32);
    }
    for (k, &m) in [86.0f32, 93.0, 98.0, 100.0].iter().enumerate() {
        add_glass(&mut buf, m, T_OUTRO + 0.85 + k as f32 * 0.11, 0.026, -0.4 + k as f32 * 0.26);
    }
    add_sweep(&mut buf, T_OUTRO + 1.0, 1.4, 0.020);

    // Lush multi-tap stereo room.
    let n = buf.l.len();
    let dry_l = buf.l.clone();
    let dry_r = buf.r.clone();
    for &(dl, dr, gl, gr) in &[
        (0.0297f32, 0.0371f32, 0.17f32, 0.17f32),
        (0.0611f32, 0.0719f32, 0.11f32, 0.11f32),
        (0.1130f32, 0.1270f32, 0.075f32, 0.075f32),
        (0.1810f32, 0.1970f32, 0.048f32, 0.048f32),
    ] {
        let dl_i = (dl * SR as f32) as usize;
        let dr_i = (dr * SR as f32) as usize;
        for i in 0..n {
            if i >= dl_i {
                buf.r[i] += dry_l[i - dl_i] * gl;
            }
            if i >= dr_i {
                buf.l[i] += dry_r[i - dr_i] * gr;
            }
        }
    }

    // Master: gentle saturation, fade, normalize, 16-bit stereo WAV.
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    for i in 0..n {
        let t = i as f32 / SR as f32;
        let fade = smoothstep(0.0, 0.6, t) * (1.0 - smoothstep(DUR - 1.8, DUR, t));
        let l = (buf.l[i] * 1.12).tanh() * fade;
        let r = (buf.r[i] * 1.12).tanh() * fade;
        buf.l[i] = l;
        buf.r[i] = r;
        peak = peak.max(l.abs()).max(r.abs());
        sum_sq += (l as f64) * (l as f64) + (r as f64) * (r as f64);
    }
    let gain = if peak > 0.0 { 0.88 / peak } else { 1.0 };
    let rms = (sum_sq / (2.0 * n as f64)).sqrt();
    let data_bytes = n * 4;
    let mut f = File::create(path).expect("create wav");
    let mut hdr = Vec::with_capacity(44);
    hdr.extend_from_slice(b"RIFF");
    hdr.extend_from_slice(&((36 + data_bytes) as u32).to_le_bytes());
    hdr.extend_from_slice(b"WAVEfmt ");
    hdr.extend_from_slice(&16u32.to_le_bytes());
    hdr.extend_from_slice(&1u16.to_le_bytes());
    hdr.extend_from_slice(&2u16.to_le_bytes());
    hdr.extend_from_slice(&(SR as u32).to_le_bytes());
    hdr.extend_from_slice(&((SR * 4) as u32).to_le_bytes());
    hdr.extend_from_slice(&4u16.to_le_bytes());
    hdr.extend_from_slice(&16u16.to_le_bytes());
    hdr.extend_from_slice(b"data");
    hdr.extend_from_slice(&(data_bytes as u32).to_le_bytes());
    f.write_all(&hdr).expect("write header");
    let mut pcm = vec![0u8; data_bytes];
    for i in 0..n {
        let l = ((buf.l[i] * gain).max(-1.0).min(1.0) * 32767.0) as i16;
        let r = ((buf.r[i] * gain).max(-1.0).min(1.0) * 32767.0) as i16;
        let o = i * 4;
        pcm[o] = l as u8;
        pcm[o + 1] = (l >> 8) as u8;
        pcm[o + 2] = r as u8;
        pcm[o + 3] = (r >> 8) as u8;
    }
    f.write_all(&pcm).expect("write pcm");
    println!(
        "wrote {} ({} Hz stereo 16-bit, {:.1} s, peak {:.3}, rms {:.4})",
        path, SR, DUR, 0.88, rms * gain as f64
    );
}
