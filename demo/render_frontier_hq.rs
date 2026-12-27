// FISSION-REV frontier HQ demo renderer (pure Rust, std only).
// Renders a 48 s 3840x2160 60 fps proof film straight to H.264 + AAC:
// ten frontier modules in five paired acts, real fonts, antialiased primitives
// and an original procedural 48 kHz stereo soundtrack.
//
// Usage:
//   render_frontier_hq [out.mp4]        render the full film
//   render_frontier_hq stills <dir>     write PPM stills at key times
#[path = "hq/gfx.rs"]
mod gfx;
#[path = "hq/frontier_scenes.rs"]
mod scenes;
#[path = "hq/frontier_audio.rs"]
mod audio;

use gfx::*;
use std::collections::BTreeMap;
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Instant;

const FILM_SECONDS: f32 = 48.0;
const FILM_TOTAL: usize = 2880;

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

fn envelope(t: f32) -> f32 {
    // Acts crossfade inside scenes::render_frame; only the film head and tail
    // fade to and from black here.
    smoothstep(0.0, 0.70, t) * smoothstep(0.0, 1.10, FILM_SECONDS - t)
}

fn build_dither() -> Vec<f32> {
    let mut d = vec![0.0f32; 64 * 64];
    let mut seed: u32 = 0xC0FF_EE11;
    for v in d.iter_mut() {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let r = (seed & 0xFFFF) as f32 / 65535.0;
        *v = (r - 0.5) / 255.0;
    }
    d
}

fn frame_to_rgb(c: &Canvas, fade: f32, dither: &[f32], out: &mut [u8]) {
    let n = W * H;
    for i in 0..n {
        let x = i % W;
        let y = i / W;
        let dv = dither[(y & 63) * 64 + (x & 63)];
        let o = i * 3;
        for ch in 0..3 {
            let v = (c.px[o + ch] * fade + dv).max(0.0).min(1.0);
            out[o + ch] = (v * 255.0 + 0.5) as u8;
        }
    }
}

fn render_rgb(pre: &Pre, t: f32, fade: f32, dither: &[f32], out: &mut [u8]) {
    let mut c = Canvas::new(&pre.backdrop);
    scenes::render_frame(&mut c, pre, t);
    frame_to_rgb(&c, fade, dither, out);
}

fn stills(pre: &Pre, dir: &str) {
    std::fs::create_dir_all(dir).expect("create stills dir");
    let times = [
        1.5f32, 2.95, 3.15, 5.2, 7.0, 10.8, 11.2, 13.4, 15.8, 17.8, 19.0, 21.5, 24.0, 26.2,
        27.0, 29.4, 32.6, 34.0, 35.0, 37.5, 39.4, 42.2, 43.0, 45.0, 47.0,
    ];
    let dither = build_dither();
    let mut buf = vec![0u8; W * H * 3];
    for &t in &times {
        let t0 = Instant::now();
        render_rgb(pre, t, envelope(t), &dither, &mut buf);
        let path = format!("{}/still_{:05.1}.ppm", dir, t);
        let mut f = std::fs::File::create(&path).expect("create ppm");
        let hdr = format!("P6\n{} {}\n255\n", W, H);
        f.write_all(hdr.as_bytes()).expect("ppm header");
        f.write_all(&buf).expect("ppm body");
        eprintln!("still t={:.1}s -> {} ({:.2}s)", t, path, t0.elapsed().as_secs_f32());
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let t_start = Instant::now();
    let pre = Pre::build();
    eprintln!(
        "precompute done in {:.2}s ({} objects, {} stars)",
        t_start.elapsed().as_secs_f32(),
        pre.objects.len(),
        pre.stars.len()
    );

    if args.len() >= 2 && args[1] == "stills" {
        let dir = if args.len() >= 3 { args[2].clone() } else { "build/frontier_hq_stills".to_string() };
        stills(&pre, &dir);
        return;
    }

    let out = if args.len() >= 2 {
        args[1].clone()
    } else {
        "demo/fission_rev_frontier_4k60.mp4".to_string()
    };
    std::fs::create_dir_all("build").expect("build dir");
    let wav_path = "build/frontier_hq_audio.wav";
    audio::write_wav(wav_path);
    if let Ok(dst) = std::env::var("FRONTIER_WAV_OUT") {
        if !dst.is_empty() {
            std::fs::copy(wav_path, &dst).expect("copy wav");
        }
    }
    let ffmpeg = find_ffmpeg();
    let mut child = Command::new(&ffmpeg)
        .args([
            "-y", "-loglevel", "error",
            "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "3840x2160", "-r", "60", "-i", "-",
            "-i", wav_path,
            "-vf", "scale=out_color_matrix=bt709:out_range=tv",
            "-c:v", "libx264", "-preset", "slow", "-crf", "14", "-tune", "film", "-profile:v", "high", "-level", "5.2",
            "-x264-params", "keyint=120:min-keyint=60:ref=4:bframes=3:aq-mode=3:deblock=-1,-1",
            "-pix_fmt", "yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
            "-c:a", "aac", "-b:a", "320k", "-ar", "48000", "-ac", "2",
            "-shortest", "-movflags", "+faststart", &out,
        ])
        .stdin(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn ffmpeg ({}): {}", ffmpeg, e));
    let mut stdin = child.stdin.take().unwrap();

    let pre_arc = Arc::new(pre);
    let dither_arc = Arc::new(build_dither());
    let next = Arc::new(AtomicUsize::new(0));
    let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let workers = cpus.saturating_sub(1).max(1).min(9);
    let (tx, rx) = mpsc::sync_channel::<(usize, Vec<u8>)>(workers * 2);
    let t_render = Instant::now();
    let mut handles = Vec::new();
    for _ in 0..workers {
        let pre = pre_arc.clone();
        let dither = dither_arc.clone();
        let next = next.clone();
        let tx = tx.clone();
        handles.push(std::thread::spawn(move || {
            let mut buf = vec![0u8; W * H * 3];
            loop {
                let f = next.fetch_add(1, Ordering::Relaxed);
                if f >= FILM_TOTAL {
                    break;
                }
                let t = f as f32 / FPS as f32;
                let fade = envelope(t);
                render_rgb(&pre, t, fade, &dither, &mut buf);
                if tx.send((f, buf.clone())).is_err() {
                    break;
                }
            }
        }));
    }
    drop(tx);

    let mut pending: BTreeMap<usize, Vec<u8>> = BTreeMap::new();
    let mut next_write = 0usize;
    for (f, data) in rx {
        pending.insert(f, data);
        while let Some(frame) = pending.remove(&next_write) {
            stdin.write_all(&frame).expect("write frame to ffmpeg");
            next_write += 1;
            if next_write % 120 == 0 || next_write == FILM_TOTAL {
                let el = t_render.elapsed().as_secs_f32();
                let fps = next_write as f32 / el.max(0.001);
                eprintln!(
                    "frame {}/{} ({:.1}%)  {:.1} fps  eta {:.0}s",
                    next_write,
                    FILM_TOTAL,
                    100.0 * next_write as f32 / FILM_TOTAL as f32,
                    fps,
                    (FILM_TOTAL - next_write) as f32 / fps.max(0.01)
                );
            }
        }
    }
    for h in handles {
        let _ = h.join();
    }
    drop(stdin);
    let status = child.wait().expect("wait ffmpeg");
    if !status.success() {
        eprintln!("ffmpeg failed: {}", status);
        std::process::exit(1);
    }
    println!(
        "wrote {} ({} frames, {} fps, 3840x2160, {}) in {:.1}s",
        out,
        FILM_TOTAL,
        FPS,
        if cpus > 1 { format!("{} worker threads", workers) } else { "single thread".to_string() },
        t_start.elapsed().as_secs_f32()
    );
}
