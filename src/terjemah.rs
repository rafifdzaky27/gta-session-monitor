//! Teks tampilan untuk nilai yang tersimpan dalam bahasa Indonesia.
//!
//! Kunci setting dan rasa main di berkas tidak diganti, supaya sesi lama dan baru tetap bisa
//! dibandingkan. Kejadian di sesi lama diterjemahkan saat dimuat.

use crate::model::{Kejadian, Sesi};
use regex_lite::{Captures, Regex};
use std::sync::LazyLock;

pub fn setting(kunci: &str) -> &str {
    match kunci {
        "Kualitas FSR" => "FSR quality",
        "Resolusi render" => "Render resolution",
        "Batas fps" => "Fps limit",
        "Frame gen" => "Frame generation",
        "RT bayangan matahari" => "RT sun shadows",
        "RT bayangan lampu" => "RT light shadows",
        "Refleksi" => "Reflections",
        "Bayangan matahari" => "Sun shadows",
        "Bayangan lampu" => "Light shadows",
        "Tekstur" => "Textures",
        "Jarak detail" => "Detail distance",
        lain => lain,
    }
}

/// Rasa main: yang tersimpan, dan yang ditampilkan.
pub const RASA: [(&str, &str); 5] = [("Mulus", "Smooth"), ("Patah-patah", "Choppy"), ("Blur", "Blurry"), ("Ghosting", "Ghosting"), ("Input telat", "Late input")];

pub fn rasa(simpan: &str) -> &str {
    RASA.iter().find(|r| r.0 == simpan).map_or(simpan, |r| r.1)
}

/// "" untuk sekali, " 54 times" untuk lebih.
pub fn kali(n: usize) -> String {
    if n > 1 { format!(" {n} times") } else { String::new() }
}

fn pesan(lama: &str) -> String {
    match lama {
        "LAN hang" => "LAN hung",
        "Driver GPU reset" => "GPU driver reset",
        "Error hardware (MCE)" => "Hardware error (MCE)",
        "RAM habis, sistem mematikan proses" => "Out of memory, a process was closed",
        "Perangkat USB putus" => "USB device disconnected",
        "disk sibuk" => "disk busy",
        "swap terpakai" => "swap in use",
        "clock CPU turun karena panas" => "CPU clock drop from heat",
        "adegan berat, GPU penuh" => "heavy scene, GPU full",
        lain => return lain.strip_suffix(" putus lalu tersambung lagi").map_or_else(|| lain.into(), |n| format!("{n} dropped, reconnected")),
    }.into()
}

type Pola = (Regex, fn(&Captures) -> (String, String));
static LAMA: LazyLock<Vec<Pola>> = LazyLock::new(|| {
    let p = |s: &str| Regex::new(s).expect("pola terjemah");
    vec![
        (p(r"^(.+) (\d+) kali, (\d\d:\d\d)(?:–(\d\d:\d\d))?$"), |c| {
            let kapan = c.get(4).map_or(c[3].to_string(), |b| format!("{} to {}", &c[3], b.as_str()));
            (pesan(&c[1]) + &kali(c[2].parse().unwrap_or(1)), kapan)
        }),
        (p(r"^CPU sampai (\d+) °C, (\d+)% waktu di (\d+) °C ke atas, clock (.+)$"), |c| {
            (format!("CPU reached {} °C, clock {}", &c[1], if &c[4] == "tetap normal" { "normal" } else { "dropped" }), format!("{}% of play over {} °C", &c[2], &c[3]))
        }),
        (p(r"^RAM game naik (\d+),(\d) GB dalam (\d+) menit"), |c| (format!("Game RAM grew {}.{} GB in {} minutes", &c[1], &c[2], &c[3]), "May be a leak".into())),
        (p(r"^Sistem sempat memakai swap"), |_| ("The system kept using swap".into(), String::new())),
        (p(r"^VRAM sampai (\d+),(\d) GB"), |c| (format!("VRAM reached {}.{} GB, almost full", &c[1], &c[2]), String::new())),
        (p(r"^GPU hotspot sampai (\d+) °C"), |c| (format!("GPU hotspot reached {} °C", &c[1]), String::new())),
        (p(r"^Game keluar tidak normal: (.+) \(kode (-?\d+)\)$"), |c| ("The game closed abnormally".into(), format!("{}, code {}", c[1].replace("tidak diketahui", "unknown reason"), &c[2]))),
    ]
});

fn kejadian(k: &mut Kejadian) {
    if let Some((teks, rinci)) = LAMA.iter().find_map(|(p, f)| p.captures(&k.teks).map(|c| f(&c))) {
        (k.teks, k.rinci) = (teks, rinci);
    }
}

/// Terjemahkan kejadian dari sesi yang diolah sebelum tampilannya berbahasa Inggris.
pub fn sesi(s: &mut Sesi) {
    s.kejadian.iter_mut().for_each(kejadian);
    for t in s.momen.iter_mut().flat_map(|m| m.tanda.iter_mut()) {
        let tanpa_jumlah = t.strip_suffix(" kali").and_then(|x| x.rsplit_once(' ')).filter(|x| x.1.parse::<u32>().is_ok()).map_or(t.as_str(), |x| x.0);
        *t = pesan(tanpa_jumlah);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::model::Tingkat;

    #[test]
    fn kejadian_lama_diterjemahkan() {
        let baru = |teks: &str| {
            let mut k = Kejadian { id: "x".into(), tingkat: Tingkat::Merah, teks: teks.into(), rinci: String::new() };
            kejadian(&mut k);
            (k.teks, k.rinci)
        };
        let sama = |a: &str, b: (&str, &str)| assert_eq!(baru(a), (b.0.into(), b.1.into()));
        sama("LAN hang 54 kali, 19:24–19:32", ("LAN hung 54 times", "19:24 to 19:32"));
        sama("DualSense putus lalu tersambung lagi 1 kali, 19:40", ("DualSense dropped, reconnected", "19:40"));
        sama("CPU sampai 96 °C, 71% waktu di 90 °C ke atas, clock tetap normal", ("CPU reached 96 °C, clock normal", "71% of play over 90 °C"));
        sama("RAM game naik 1,2 GB dalam 15 menit, kemungkinan bocor", ("Game RAM grew 1.2 GB in 15 minutes", "May be a leak"));
        sama("VRAM sampai 11,6 GB, hampir penuh", ("VRAM reached 11.6 GB, almost full", ""));
        sama("Game keluar tidak normal: crashed (kode 139)", ("The game closed abnormally", "crashed, code 139"));
        // Yang sudah berbahasa Inggris tidak diubah.
        sama("LAN hung 3 times", ("LAN hung 3 times", ""));
    }
}
