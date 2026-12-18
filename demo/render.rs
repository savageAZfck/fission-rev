// FISSION-REV demo renderer (pure Rust, std only).
// Writes raw 1920x1080 RGB frames to ffmpeg stdin and produces a 30 s 1080p
// proof film: 3D core and 6-group neutron kinetics, blind treaty warhead
// screening, autonomous control-rod scram, and zero-checkpoint fission rewind.
mod gfx;
mod scenes;

use gfx::*;
use std::io::Write;
use std::process::{Command, Stdio};

fn find_ffmpeg() -> String {
    if let Ok(p) = std::env::var("FFMPEG") {
        if !p.is_empty() {
            return p;
        }
    }
    for p in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
        if std::path::Path::new(p).exists() {
            return p.to_string();
        }
    }
    "ffmpeg".to_string()
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "demo/fission_rev_showcase.mp4".to_string());
    let ffmpeg = find_ffmpeg();
    let pre = Pre::build();
    let mut child = Command::new(&ffmpeg)
        .args([
            "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s",
            "1920x1080", "-r", "30", "-i", "-", "-c:v", "libx264", "-preset", "slow",
            "-crf", "10", "-tune", "animation", "-profile:v", "high", "-level", "4.2",
            "-pix_fmt", "yuv420p", "-movflags", "+faststart", &out,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn ffmpeg ({}): {}", ffmpeg, e));
    let mut stdin = child.stdin.take().unwrap();
    let mut outbuf = vec![0u8; W * H * 3];
    for f in 0..TOTAL {
        let tg = f as f32 / FPS as f32;
        let scene = ((tg / SCENE_LEN) as usize).min(SCENES - 1);
        let tl = tg - scene as f32 * SCENE_LEN;
        let accent = match scene {
            0 => A1,
            1 => A2,
            2 => A3,
            _ => A4,
        };
        let mut c = Canvas::new(&pre.backdrop);
        match scene {
            0 => scenes::draw_scene1(&mut c, &pre, tl),
            1 => scenes::draw_scene2(&mut c, &pre, tl),
            2 => scenes::draw_scene3(&mut c, &pre, tl),
            _ => scenes::draw_scene4(&mut c, &pre, tl),
        }
        scenes::draw_chrome(&mut c, scene, tl, tg, accent);
        let fade = smoothstep(0.0, 0.30, tl) * smoothstep(0.0, 0.30, SCENE_LEN - tl);
        for i in 0..W * H * 3 {
            let v = (c.px[i] * fade).clamp(0.0, 1.0);
            outbuf[i] = (v * 255.0 + 0.5) as u8;
        }
        stdin.write_all(&outbuf).expect("write frame");
    }
    drop(stdin);
    let status = child.wait().expect("wait ffmpeg");
    if !status.success() {
        eprintln!("ffmpeg failed: {status}");
        std::process::exit(1);
    }
    println!("wrote {} ({} frames, {} fps, 1920x1080)", out, TOTAL, FPS);
}
