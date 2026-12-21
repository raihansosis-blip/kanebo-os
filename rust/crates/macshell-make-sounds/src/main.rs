use std::env;
use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use rustfft::num_complex::Complex64;
use rustfft::FftPlanner;

const SR: f64 = 48000.0;

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }

    fn standard_normal(&mut self, n: usize) -> Vec<f64> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let u1 = self.next_f64().max(1e-300);
            let u2 = self.next_f64();
            let r = (-2.0 * u1.ln()).sqrt();
            let theta = 2.0 * PI * u2;
            out.push(r * theta.cos());
            if out.len() < n {
                out.push(r * theta.sin());
            }
        }
        out.truncate(n);
        out
    }
}

fn rfft(x: &[f64], n: usize) -> Vec<Complex64> {
    let mut buf = vec![Complex64::new(0.0, 0.0); n];
    for (i, &v) in x.iter().take(n).enumerate() {
        buf[i] = Complex64::new(v, 0.0);
    }
    let mut planner = FftPlanner::<f64>::new();
    let fft = planner.plan_fft_forward(n);
    fft.process(&mut buf);
    buf.truncate(n / 2 + 1);
    buf
}

fn irfft(freqs: &[Complex64], n: usize) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    let mut buf = vec![Complex64::new(0.0, 0.0); n];
    if !freqs.is_empty() {
        buf[0] = Complex64::new(freqs[0].re, 0.0);
    }
    for k in 1..freqs.len() {
        if k >= n {
            break;
        }
        if k == n - k {
            buf[k] = Complex64::new(freqs[k].re, 0.0);
        } else {
            buf[k] = freqs[k];
            buf[n - k] = freqs[k].conj();
        }
    }
    let mut planner = FftPlanner::<f64>::new();
    let fft = planner.plan_fft_inverse(n);
    fft.process(&mut buf);
    let scale = 1.0 / n as f64;
    buf.into_iter().map(|c| c.re * scale).collect()
}

fn t_axis(sec: f64) -> Vec<f64> {
    let n = (SR * sec) as usize;
    (0..n).map(|i| i as f64 / SR).collect()
}

fn env(t: &[f64], attack: f64, decay: f64, curve: f64) -> Vec<f64> {
    let a_den = attack.max(1e-5);
    t.iter()
        .map(|&ti| {
            let a = (ti / a_den).clamp(0.0, 1.0);
            let a = 0.5 - 0.5 * (PI * a).cos();
            a * (-(ti / decay).powf(curve)).exp()
        })
        .collect()
}

fn lowpass(x: &[f64], cutoff: f64, slope: f64) -> Vec<f64> {
    let n = x.len();
    if n == 0 {
        return Vec::new();
    }
    let f = rfft(x, n);
    let c = cutoff.max(1.0);
    let mut out = Vec::with_capacity(f.len());
    for (k, val) in f.iter().enumerate() {
        let freq = k as f64 * SR / n as f64;
        let g = 1.0 / (1.0 + (freq / c).powf(2.0 * slope));
        out.push(Complex64::new(val.re * g, val.im * g));
    }
    irfft(&out, n)
}

fn bandpass_noise(n: usize, lo: f64, hi: f64, rng: &mut Rng) -> Vec<f64> {
    let x = rng.standard_normal(n);
    let mut f = rfft(&x, n);
    for (k, val) in f.iter_mut().enumerate() {
        let freq = k as f64 * SR / n as f64;
        if freq < lo || freq > hi {
            *val = Complex64::new(0.0, 0.0);
        }
    }
    irfft(&f, n)
}

fn glide(f0: f64, f1: f64, t: &[f64], k: f64) -> Vec<f64> {
    let mut acc = 0.0;
    t.iter()
        .map(|&ti| {
            let f = f1 + (f0 - f1) * (-ti * k).exp();
            acc += f;
            (2.0 * PI * acc / SR).sin()
        })
        .collect()
}

fn bell(
    t: &[f64],
    f0: f64,
    ratios: &[f64],
    amps: &[f64],
    decays: &[f64],
    attack: f64,
) -> Vec<f64> {
    let mut s = vec![0.0; t.len()];
    for i in 0..ratios.len() {
        let e = env(t, attack, decays[i], 1.6);
        let w = 2.0 * PI * f0 * ratios[i];
        for j in 0..t.len() {
            s[j] += amps[i] * (w * t[j]).sin() * e[j];
        }
    }
    s
}

fn verb(x: &[f64], sec: f64, mix: f64, cutoff: f64, rng: &mut Rng) -> Vec<f64> {
    let n = (SR * sec) as usize;
    let noise = rng.standard_normal(n);
    let mut ir = vec![0.0; n];
    for i in 0..n {
        let frac = if n > 1 {
            i as f64 / (n - 1) as f64
        } else {
            0.0
        };
        let lin = frac * 6.0;
        ir[i] = noise[i] * (-lin).exp();
    }
    ir = lowpass(&ir, cutoff, 1.0);
    let maxabs = ir.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    let denom = if maxabs == 0.0 { 1.0 } else { maxabs };
    for v in ir.iter_mut() {
        *v /= denom;
    }
    let m = x.len() + n;
    let fx = rfft(x, m);
    let fir = rfft(&ir, m);
    let prod: Vec<Complex64> = fx
        .iter()
        .zip(fir.iter())
        .map(|(a, b)| {
            Complex64::new(
                a.re * b.re - a.im * b.im,
                a.re * b.im + a.im * b.re,
            )
        })
        .collect();
    let mut wet = irfft(&prod, m);
    let wmax = wet.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    let wden = if wmax == 0.0 { 1.0 } else { wmax };
    for v in wet.iter_mut() {
        *v /= wden;
    }
    let mut out = vec![0.0; m];
    for i in 0..x.len() {
        out[i] = (1.0 - mix) * x[i];
    }
    for i in 0..m {
        out[i] += mix * wet[i];
    }
    out
}

fn linspace(a: f64, b: f64, n: usize) -> Vec<f64> {
    if n == 0 {
        return Vec::new();
    }
    if n == 1 {
        return vec![a];
    }
    (0..n)
        .map(|i| a + (b - a) * (i as f64) / ((n - 1) as f64))
        .collect()
}

fn finish(mut x: Vec<f64>, peak_db: f64, tail: f64) -> Vec<f64> {
    let n = (SR * tail) as usize;
    if n > 0 && x.len() > n {
        let len = x.len();
        let ramp = linspace(1.0, 0.0, n);
        for i in 0..n {
            let w = ramp[i];
            x[len - n + i] *= w * w;
        }
    }
    let mean = if x.is_empty() {
        0.0
    } else {
        x.iter().sum::<f64>() / x.len() as f64
    };
    for v in x.iter_mut() {
        *v -= mean;
    }
    let peak = x.iter().fold(0.0f64, |m, &v| m.max(v.abs()));
    let peak = if peak == 0.0 { 1.0 } else { peak };
    let gain = 10f64.powf(peak_db / 20.0);
    x.into_iter().map(|v| v / peak * gain).collect()
}

fn hanning(m: usize) -> Vec<f64> {
    if m == 0 {
        return Vec::new();
    }
    if m == 1 {
        return vec![1.0];
    }
    (0..m)
        .map(|n| 0.5 - 0.5 * (2.0 * PI * n as f64 / (m - 1) as f64).cos())
        .collect()
}

fn write_wav(out_dir: &str, name: &str, x: &[f64]) {
    let _ = fs::create_dir_all(out_dir);
    let mut data = Vec::with_capacity(x.len() * 2);
    for &v in x {
        let s = (v.clamp(-1.0, 1.0) * 32767.0) as i16;
        data.extend_from_slice(&s.to_le_bytes());
    }
    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&((36 + data.len()) as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&(SR as u32).to_le_bytes());
    wav.extend_from_slice(&((SR as u32) * 1 * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);
    let path = Path::new(out_dir).join(format!("{}.wav", name));
    let _ = fs::write(path, wav);
}

fn add_into(dst: &mut [f64], offset: usize, src: &[f64], gain: f64) {
    if offset >= dst.len() {
        return;
    }
    let take = src.len().min(dst.len() - offset);
    for i in 0..take {
        dst[offset + i] += gain * src[i];
    }
}

fn shutter_click(sec: f64, lo: f64, hi: f64, body: f64, rng: &mut Rng) -> Vec<f64> {
    let t = t_axis(sec);
    let noise = bandpass_noise(t.len(), lo, hi, rng);
    let x = lowpass(&noise, 1800.0, 1.0);
    let e = env(&t, 0.002, 0.03, 1.6);
    let mut out: Vec<f64> = (0..t.len()).map(|i| x[i] * e[i]).collect();
    let e2 = env(&t, 0.004, 0.045, 1.6);
    for i in 0..t.len() {
        out[i] += 0.7 * (2.0 * PI * body * t[i]).sin() * e2[i];
    }
    out
}

fn marimba(f: f64, sec: f64) -> Vec<f64> {
    let t = t_axis(sec);
    let x = bell(
        &t,
        f,
        &[1.0, 3.94, 9.2],
        &[1.0, 0.18, 0.03],
        &[0.34, 0.09, 0.03],
        0.006,
    );
    lowpass(&x, 2600.0, 1.2)
}

fn expand_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = env::var("HOME") {
            return format!("{}/{}", home.trim_end_matches('/'), rest);
        }
    } else if path == "~" {
        if let Ok(home) = env::var("HOME") {
            return home;
        }
    }
    path.to_string()
}

fn main() {
    let out_dir = env::args()
        .nth(1)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| expand_home("~/.local/share/sounds/macshell"));
    let out = out_dir.as_str();
    let mut rng = Rng::new(7);

    // pop
    let t = t_axis(0.26);
    let g1 = glide(520.0, 165.0, &t, 26.0);
    let e1 = env(&t, 0.007, 0.062, 1.3);
    let g2 = glide(260.0, 110.0, &t, 18.0);
    let e2 = env(&t, 0.010, 0.11, 1.2);
    let noise = bandpass_noise(t.len(), 300.0, 1600.0, &mut rng);
    let nlp = lowpass(&noise, 1100.0, 1.0);
    let e3 = env(&t, 0.004, 0.02, 1.6);
    let mut pop: Vec<f64> = (0..t.len())
        .map(|i| g1[i] * e1[i] + 0.45 * g2[i] * e2[i] + 0.05 * nlp[i] * e3[i])
        .collect();
    pop = lowpass(&pop, 1500.0, 1.2);
    let pop = verb(&pop, 0.14, 0.16, 2600.0, &mut rng);
    write_wav(out, "pop", &finish(pop, -9.0, 0.05));

    // tink
    let t = t_axis(0.28);
    let mut tink = bell(
        &t,
        620.0,
        &[1.0, 2.04, 3.1],
        &[1.0, 0.30, 0.10],
        &[0.055, 0.03, 0.018],
        0.004,
    );
    let gl = glide(760.0, 560.0, &t, 40.0);
    let e = env(&t, 0.004, 0.04, 1.6);
    for i in 0..t.len() {
        tink[i] += 0.3 * gl[i] * e[i];
    }
    let tink = lowpass(&tink, 2200.0, 1.3);
    let tink = verb(&tink, 0.16, 0.2, 2600.0, &mut rng);
    write_wav(out, "tink", &finish(tink, -13.0, 0.05));

    // glass
    let t = t_axis(2.0);
    let mut glass = bell(
        &t,
        784.0,
        &[1.0, 2.01, 3.01, 4.21],
        &[1.0, 0.34, 0.14, 0.05],
        &[0.75, 0.42, 0.22, 0.12],
        0.016,
    );
    let fifth = bell(
        &t,
        784.0 * 1.5,
        &[1.0, 2.0],
        &[0.5, 0.14],
        &[0.5, 0.22],
        0.022,
    );
    let octave = bell(&t, 392.0, &[1.0, 2.0], &[1.0, 0.2], &[0.9, 0.4], 0.03);
    for i in 0..t.len() {
        glass[i] += 0.42 * fifth[i] + 0.22 * octave[i];
    }
    let glass = lowpass(&glass, 3400.0, 1.1);
    let glass = verb(&glass, 0.35, 0.28, 2600.0, &mut rng);
    write_wav(out, "glass", &finish(glass, -10.0, 0.05));

    // lock
    let t = t_axis(0.5);
    let g = glide(190.0, 72.0, &t, 30.0);
    let e = env(&t, 0.006, 0.13, 1.2);
    let e2 = env(&t, 0.01, 0.2, 1.1);
    let noise = bandpass_noise(t.len(), 200.0, 1400.0, &mut rng);
    let nl = lowpass(&noise, 900.0, 1.0);
    let e3 = env(&t, 0.003, 0.025, 1.6);
    let mut lock: Vec<f64> = (0..t.len())
        .map(|i| {
            g[i] * e[i]
                + 0.5 * (2.0 * PI * 96.0 * t[i]).sin() * e2[i]
                + 0.08 * nl[i] * e3[i]
        })
        .collect();
    lock = lowpass(&lock, 900.0, 1.4);
    let lock = verb(&lock, 0.22, 0.2, 1400.0, &mut rng);
    write_wav(out, "lock", &finish(lock, -10.0, 0.05));

    // unlock
    let t = t_axis(1.1);
    let n1 = bell(
        &t,
        440.0,
        &[1.0, 2.0, 3.0],
        &[1.0, 0.22, 0.06],
        &[0.34, 0.18, 0.1],
        0.012,
    );
    let n2 = bell(
        &t,
        659.3,
        &[1.0, 2.0, 3.0],
        &[0.9, 0.2, 0.05],
        &[0.46, 0.22, 0.1],
        0.014,
    );
    let off = (SR * 0.11) as usize;
    let mut unlock = vec![0.0; n1.len()];
    for i in 0..n1.len() {
        let second = if i >= off && i - off < n2.len() {
            n2[i - off]
        } else {
            0.0
        };
        unlock[i] = n1[i] + second;
    }
    let unlock = lowpass(&unlock, 2800.0, 1.2);
    let unlock = verb(&unlock, 0.3, 0.26, 2600.0, &mut rng);
    write_wav(out, "unlock", &finish(unlock, -12.0, 0.05));

    // shutter
    let a = shutter_click(0.2, 200.0, 2200.0, 190.0, &mut rng);
    let b = shutter_click(0.26, 150.0, 1800.0, 140.0, &mut rng);
    let mut shut = vec![0.0; (SR * 0.5) as usize];
    add_into(&mut shut, 0, &a, 1.0);
    let o = (SR * 0.12) as usize;
    add_into(&mut shut, o, &b, 0.85);
    let shut = lowpass(&shut, 1600.0, 1.3);
    let shut = verb(&shut, 0.2, 0.2, 1600.0, &mut rng);
    write_wav(out, "shutter", &finish(shut, -10.0, 0.05));

    // charge
    let t = t_axis(1.8);
    let mut charge = bell(
        &t,
        261.6,
        &[1.0, 2.0, 3.01, 4.0],
        &[1.0, 0.45, 0.14, 0.05],
        &[0.8, 0.5, 0.25, 0.12],
        0.02,
    );
    let hi = bell(&t, 523.3, &[1.0, 2.0], &[0.6, 0.12], &[0.45, 0.2], 0.03);
    for i in 0..t.len() {
        charge[i] += 0.3 * hi[i];
    }
    let charge = lowpass(&charge, 2600.0, 1.2);
    let charge = verb(&charge, 0.32, 0.26, 2600.0, &mut rng);
    write_wav(out, "charge", &finish(charge, -11.0, 0.05));

    // trash
    let n = (SR * 0.9) as usize;
    let mut trash = vec![0.0; n];
    for _ in 0..55 {
        let pos = (rng.uniform(0.0, 0.6) * SR) as usize;
        let ln = (rng.uniform(0.01, 0.045) * SR) as usize;
        let mut seg = bandpass_noise(ln, 120.0, 1200.0, &mut rng);
        seg = lowpass(&seg, 800.0, 1.0);
        let win = hanning(ln);
        let scale = rng.uniform(0.3, 1.0);
        for i in 0..ln {
            seg[i] = seg[i] * win[i] * scale;
        }
        if pos < n {
            let take = ln.min(n - pos);
            for i in 0..take {
                trash[pos + i] += seg[i];
            }
        }
    }
    let third = n / 3;
    let mut ramp = linspace(0.5, 1.0, third);
    ramp.extend(linspace(1.0, 0.1, n - third));
    for i in 0..n {
        trash[i] *= ramp[i];
    }
    let trash = lowpass(&trash, 1000.0, 1.3);
    let trash = verb(&trash, 0.25, 0.22, 1200.0, &mut rng);
    write_wav(out, "trash", &finish(trash, -13.0, 0.05));

    // alarm
    let phrase = [
        (0.00, 659.3),
        (0.12, 784.0),
        (0.24, 987.8),
        (0.36, 784.0),
        (0.72, 659.3),
        (0.84, 784.0),
        (0.96, 987.8),
        (1.08, 1318.5),
    ];
    let mut alarm = vec![0.0; (SR * 2.0) as usize];
    for (at, f) in phrase {
        let m = marimba(f, 0.9);
        let o = (at * SR) as usize;
        add_into(&mut alarm, o, &m, 1.0);
    }
    let alarm = verb(&alarm, 0.3, 0.24, 2600.0, &mut rng);
    write_wav(out, "alarm", &finish(alarm, -9.0, 0.05));

    // timer
    let mut tdone = vec![0.0; (SR * 1.6) as usize];
    for (at, f) in [(0.0, 784.0), (0.16, 987.8), (0.32, 1174.7)] {
        let m = marimba(f, 1.1);
        let o = (at * SR) as usize;
        add_into(&mut tdone, o, &m, 1.0);
    }
    let tdone = verb(&tdone, 0.3, 0.24, 2600.0, &mut rng);
    write_wav(out, "timer", &finish(tdone, -9.0, 0.05));

    let mut names: Vec<String> = fs::read_dir(out)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    println!("wrote {} to {}", names.join(", "), out);
}
