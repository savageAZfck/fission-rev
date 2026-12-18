// FISSION-REV demo renderer: graphics core (pure Rust, std only).
#![allow(dead_code)]

pub const W: usize = 1920;
pub const H: usize = 1080;
pub const FPS: usize = 30;
pub const SECONDS: usize = 30;
pub const TOTAL: usize = FPS * SECONDS;
pub const SCENES: usize = 4;
pub const SCENE_LEN: f32 = SECONDS as f32 / SCENES as f32;

pub const PX: i32 = 80;
pub const PY: i32 = 185;
pub const PW: i32 = 1040;
pub const PH: i32 = 650;
pub const RX: i32 = 1160;
pub const RW: i32 = 680;

pub type Col = [f32; 3];

pub const A1: Col = [0.30, 0.82, 1.00];
pub const A2: Col = [0.94, 0.50, 0.94];
pub const A3: Col = [0.35, 0.95, 0.62];
pub const A4: Col = [1.00, 0.78, 0.32];

#[inline]
pub fn lerp3(a: Col, b: Col, t: f32) -> Col {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

#[inline]
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b11111],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        ':' => [0b00000, 0b00100, 0b00100, 0b00000, 0b00100, 0b00100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00110],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '>' => [0b10000, 0b01000, 0b00100, 0b00010, 0b00100, 0b01000, 0b10000],
        '<' => [0b00001, 0b00010, 0b00100, 0b01000, 0b00100, 0b00010, 0b00001],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '[' => [0b01110, 0b01000, 0b01000, 0b01000, 0b01000, 0b01000, 0b01110],
        ']' => [0b01110, 0b00010, 0b00010, 0b00010, 0b00010, 0b00010, 0b01110],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
        '|' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        '*' => [0b00000, 0b10101, 0b01110, 0b11111, 0b01110, 0b10101, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '?' => [0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100],
        '#' => [0b01010, 0b11111, 0b01010, 0b01010, 0b11111, 0b01010, 0b00000],
        '~' => [0b00000, 0b00000, 0b01000, 0b10101, 0b00010, 0b00000, 0b00000],
        _ => [0; 7],
    }
}

pub fn text_w(scale: i32, s: &str) -> i32 {
    let mut w = 0;
    for ch in s.chars() {
        w += if ch == ' ' { 4 * scale } else { 6 * scale };
    }
    w - 2 * scale
}

pub struct Canvas {
    pub px: Vec<f32>,
    pub clip: [i32; 4],
}

impl Canvas {
    pub fn new(backdrop: &[f32]) -> Self {
        Canvas {
            px: backdrop.to_vec(),
            clip: [0, 0, W as i32, H as i32],
        }
    }
    pub fn set_clip(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.clip = [x.max(0), y.max(0), (x + w).min(W as i32), (y + h).min(H as i32)];
    }
    pub fn reset_clip(&mut self) {
        self.clip = [0, 0, W as i32, H as i32];
    }
    #[inline]
    pub fn in_clip(&self, x: i32, y: i32) -> bool {
        x >= self.clip[0] && y >= self.clip[1] && x < self.clip[2] && y < self.clip[3]
    }
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, col: Col, k: f32) {
        if !self.in_clip(x, y) {
            return;
        }
        let o = (y as usize * W + x as usize) * 3;
        self.px[o] += col[0] * k;
        self.px[o + 1] += col[1] * k;
        self.px[o + 2] += col[2] * k;
    }
    #[inline]
    pub fn set(&mut self, x: i32, y: i32, col: Col) {
        if !self.in_clip(x, y) {
            return;
        }
        let o = (y as usize * W + x as usize) * 3;
        self.px[o] = col[0];
        self.px[o + 1] = col[1];
        self.px[o + 2] = col[2];
    }
    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, col: Col, k: f32) {
        let x0 = x.max(self.clip[0]);
        let y0 = y.max(self.clip[1]);
        let x1 = (x + w).min(self.clip[2]);
        let y1 = (y + h).min(self.clip[3]);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let (r, g, b) = (col[0] * k, col[1] * k, col[2] * k);
        for yy in y0..y1 {
            let row = yy as usize * W;
            for xx in x0..x1 {
                let o = (row + xx as usize) * 3;
                self.px[o] += r;
                self.px[o + 1] += g;
                self.px[o + 2] += b;
            }
        }
    }
    pub fn text(&mut self, x: i32, y: i32, scale: i32, s: &str, col: Col, k: f32) {
        let mut cx = x;
        for ch in s.chars() {
            if ch == ' ' {
                cx += 4 * scale;
                continue;
            }
            let gl = glyph(ch.to_ascii_uppercase());
            for (ry, bits) in gl.iter().enumerate() {
                for ci in 0..5 {
                    if (bits >> (4 - ci)) & 1 != 0 {
                        self.fill_rect(cx + ci * scale, y + ry as i32 * scale, scale, scale, col, k);
                    }
                }
            }
            cx += 6 * scale;
        }
    }
    pub fn tag(&mut self, x: i32, y: i32, scale: i32, s: &str, col: Col, k: f32) {
        let w = text_w(scale, s);
        let h = 7 * scale;
        let x0 = (x - 10).max(self.clip[0]);
        let y0 = (y - 8).max(self.clip[1]);
        let x1 = (x + w + 10).min(self.clip[2]);
        let y1 = (y + h + 8).min(self.clip[3]);
        for yy in y0..y1 {
            let row = yy as usize * W;
            for xx in x0..x1 {
                let o = (row + xx as usize) * 3;
                self.px[o] *= 0.30;
                self.px[o + 1] *= 0.32;
                self.px[o + 2] *= 0.36;
            }
        }
        self.text(x, y, scale, s, col, k);
    }
    pub fn glow(&mut self, cx: f32, cy: f32, rad: f32, col: Col, k: f32) {
        let x0 = (cx - rad) as i32;
        let x1 = (cx + rad) as i32;
        let y0 = (cy - rad) as i32;
        let y1 = (cy + rad) as i32;
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                let dx = xx as f32 - cx;
                let dy = yy as f32 - cy;
                let d = (dx * dx + dy * dy).sqrt();
                if d < rad {
                    let t = 1.0 - d / rad;
                    self.add(xx, yy, col, k * t * t);
                }
            }
        }
    }
    pub fn dot(&mut self, x: f32, y: f32, rad: f32, col: Col, k: f32) {
        self.glow(x, y, rad * 3.0, col, k * 0.35);
        self.glow(x, y, rad, lerp3(col, [1.0, 1.0, 1.0], 0.45), k);
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: Col, k: f32, width: f32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.01 {
            return;
        }
        let steps = (len * 1.3) as i32 + 1;
        let nx = -dy / len;
        let ny = dx / len;
        let nw = width.max(1.0) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let px = x0 + dx * t;
            let py = y0 + dy * t;
            for w in 0..nw {
                let q = w as f32 - (nw as f32 - 1.0) * 0.5;
                self.add((px + nx * q) as i32, (py + ny * q) as i32, col, k);
            }
        }
    }
    pub fn ring_aa(
        &mut self,
        cx: f32,
        cy: f32,
        rad: f32,
        width: f32,
        wob: f32,
        wf: f32,
        ph0: f32,
        col: Col,
        k: f32,
    ) {
        if rad < 6.0 {
            return;
        }
        let steps = (rad * 2.2) as usize + 64;
        let half = width * 0.5;
        let nrad = (width * 1.4).ceil() as i32 + 3;
        let gain = 3.0 / nrad as f32;
        for i in 0..steps {
            let th = i as f32 / steps as f32 * std::f32::consts::TAU;
            let rr = rad + wob * (th * wf + ph0).sin();
            let ct = th.cos();
            let st = th.sin();
            for j in 0..nrad {
                let q = (j as f32 / (nrad - 1) as f32) * 2.0 - 1.0;
                let r2 = rr + q * half;
                let fall = 1.0 - q * q;
                self.add((cx + r2 * ct) as i32, (cy + r2 * st) as i32, col, k * fall * gain);
            }
        }
    }
    pub fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, accent: Col) {
        for yy in (y + 1).max(0)..(y + h - 1).min(H as i32) {
            let row = yy as usize * W;
            for xx in (x + 1).max(0)..(x + w - 1).min(W as i32) {
                let o = (row + xx as usize) * 3;
                self.px[o] = self.px[o] * 0.22 + accent[0] * 0.012;
                self.px[o + 1] = self.px[o + 1] * 0.24 + accent[1] * 0.016;
                self.px[o + 2] = self.px[o + 2] * 0.28 + accent[2] * 0.022;
            }
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, accent: Col, k: f32) {
        self.fill_rect(x, y, w, 1, accent, 0.30 * k);
        self.fill_rect(x, y + h - 1, w, 1, accent, 0.30 * k);
        self.fill_rect(x, y, 1, h, accent, 0.30 * k);
        self.fill_rect(x + w - 1, y, 1, h, accent, 0.30 * k);
        let l = 30;
        for &(cx, cy, sx, sy) in
            &[(x, y, 1, 1), (x + w - 1, y, -1, 1), (x, y + h - 1, 1, -1), (x + w - 1, y + h - 1, -1, -1)]
        {
            for t in 0..2 {
                let yrow = cy + sy * t;
                let xstart = if sx > 0 { cx } else { cx - l + 1 };
                self.fill_rect(xstart, yrow, l, 1, accent, 0.9 * k);
                let xcol = cx + sx * t;
                let ystart = if sy > 0 { cy } else { cy - l + 1 };
                self.fill_rect(xcol, ystart, 1, l, accent, 0.9 * k);
            }
        }
    }
    pub fn receipt(
        &mut self,
        x: i32,
        y: i32,
        right: i32,
        label: &str,
        value: &str,
        accent: Col,
        valcol: Col,
        valk: f32,
    ) {
        self.fill_rect(x, y + 6, 8, 8, accent, 0.85);
        self.text(x + 24, y, 3, label, [0.58, 0.74, 0.86], 0.92);
        if !value.is_empty() {
            let wv = text_w(3, value);
            self.text(right - wv, y, 3, value, valcol, valk);
        }
    }
}


// ------------------------------------------------------------ demo backdrop

pub struct Pre {
    pub backdrop: Vec<f32>,
}

impl Pre {
    pub fn build() -> Self {
        Pre { backdrop: build_backdrop() }
    }
}

pub fn build_backdrop() -> Vec<f32> {
    let mut b = vec![0.0f32; W * H * 3];
    let mut seed: u32 = 0x9E37_79B9;
    for y in 0..H {
        let fy = y as f32 / (H - 1) as f32;
        for x in 0..W {
            let fx = x as f32 / (W - 1) as f32;
            let dx = fx - 0.5;
            let dy = fy - 0.46;
            let rr = (dx * dx + dy * dy).sqrt();
            let glow = (1.0 - (rr / 0.80).min(1.0)).powi(2);
            let vig = 1.0 - 0.62 * smoothstep(0.34, 0.95, rr);
            let mut r = 0.008 + 0.014 * fy + 0.008 * glow;
            let mut g = 0.012 + 0.022 * fy + 0.012 * glow;
            let mut bl = 0.030 + 0.058 * fy + 0.030 * glow;
            if x % 96 == 0 || y % 96 == 0 {
                g += 0.004;
                bl += 0.007;
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let s = (seed & 0xFFFFFF) as f32 / 0xFFFFFF as f32;
            if s > 0.9984 {
                let k = (s - 0.9984) * 400.0;
                r += 0.30 * k;
                g += 0.36 * k;
                bl += 0.50 * k;
            }
            let o = (y * W + x) * 3;
            b[o] = r * vig;
            b[o + 1] = g * vig;
            b[o + 2] = bl * vig;
        }
    }
    b
}
