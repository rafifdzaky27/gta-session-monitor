//! Olah `launcher.log` Vodka. Satu berkas bisa berisi beberapa sesi.

use crate::{dasar::*, log_pengvin::susun, model::*};
use serde_json::{Map, Value};
use std::collections::HashMap;

/// Di bawah ini yang digambar cuma menu atau layar loading.
const DRAW_GAMEPLAY: f64 = 1000.0;

fn antara<'a>(l: &'a str, a: &str, b: &str) -> Option<&'a str> {
    let s = l.split_once(a)?.1;
    Some(s.split_once(b)?.0)
}

pub fn olah(teks: &str) -> Vec<Sesi> {
    let mut mulai: Vec<usize> = teks.match_indices("[launcher] GPU:").map(|x| x.0).collect();
    mulai.insert(0, 0);
    mulai.push(teks.len());
    mulai.windows(2).filter_map(|w| satu(&teks[w[0]..w[1]])).collect()
}

fn satu(bagian: &str) -> Option<Sesi> {
    let (mut potongan, mut kini, mut st, mut versi, mut render): (Vec<Potong>, bool, HashMap<&str, &str>, _, _) = (vec![], false, HashMap::new(), None, None);
    for l in bagian.lines() {
        if let Some((_, s)) = l.split_once("settings.ini: ").filter(|x| x.1.contains(" options set: ")) {
            let s = s.split_once(" options set: ").map_or("", |x| x.1);
            st = s.split(';').next().unwrap_or_default().split(", ").filter_map(|x| x.split_once('=')).collect();
        }
        versi = antara(l, "vodka build version=\"", "\"").or(versi);
        if let Some(r) = medan(l, "max_render") {
            render = r.split(|c: char| !(c.is_ascii_digit() || c == 'x')).next().or(render);
        }
        let isi = l.split_once("] ").map_or(l, |x| x.1);
        if let Some((fps, sisa)) = l.split_once("larp_gpu::host: ").and_then(|x| x.1.split_once(" fps, ")) {
            let draw = sisa.split_once(" draws/frame").and_then(|x| x.0.rsplit(", ").next()?.parse::<f64>().ok());
            if let (Ok(fps), Some(draw)) = (fps.parse(), draw) {
                kini = false;
                if let Some(t) = waktu_log(isi).filter(|_| draw >= DRAW_GAMEPLAY) {
                    potongan.push(Potong { t, fps, jeda: None, layar: None });
                    kini = true;
                }
                continue;
            }
        }
        if !kini {
            continue;
        }
        let Some(s) = l.split_once("XeSS frame generation: ").map(|x| x.1) else { continue };
        let layar = antara(s, " presents a second, ", " pictures shown").and_then(|x| x.parse().ok());
        let jeda = antara(s, "between presents longest ", " ms").and_then(|x| x.parse::<f64>().ok());
        let tanpa = s.split_once(" without inputs").and_then(|x| x.0.rsplit("; ").next()?.parse::<f64>().ok());
        if let (Some(layar), Some(jeda), Some(tanpa), Some(p)) = (layar, jeda, tanpa, potongan.last_mut())
            && tanpa <= 3.0 && jeda < JEDA_TIDUR
        {
            (p.jeda, p.layar) = (Some(jeda), Some(layar));
        }
    }
    if potongan.len() < 60 {
        return None;
    }
    let ambil = |k: &str| st.get(k).map_or(Value::Null, |x| Value::from(*x));
    let mut setting = Map::new();
    let mut isi = |k: &str, v: Value| { setting.insert(k.into(), v); };
    isi("Preset", "series_x".into());
    isi("Upscaler", ambil("upscaler"));
    isi("Kualitas FSR", ambil("upscaler_mode"));
    isi("Resolusi render", render.map_or(Value::Null, Value::from));
    isi("Output", "2560x1440".into());
    isi("Batas fps", ambil("frame_rate"));
    isi("Frame gen", format!("{} {}", st.get("frame_generator").unwrap_or(&"None"), st.get("frame_generation").unwrap_or(&"None")).into());
    isi("Ray tracing", "on".into());
    isi("Refleksi", ambil("reflection_quality"));
    isi("Bayangan matahari", ambil("directional_shadow_quality"));
    isi("Bayangan lampu", ambil("local_shadow_quality"));
    isi("Tekstur", st.get("texture_detail").copied().unwrap_or("high").into()); // bawaan Vodka, tidak ditulis di log
    isi("Jarak detail", ambil("draw_scale"));
    isi("Sharpening", ambil("upscaler_sharpening"));
    isi("Motion blur", ambil("motion_blur"));
    let (a, b) = (potongan[0].t, potongan[potongan.len() - 1].t);
    Some(susun(format!("vodka-{}", a.strftime("%Y%m%d-%H%M")), "Vodka", versi.map(Into::into), (a, b), Some("Main".into()), setting, vec![], potongan, vec![], &[], vec![]))
}
