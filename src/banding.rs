//! Aturan perbandingan (REQUIREMENTS.md bagian 4) dan cara menulis angkanya.

use crate::model::Sesi;
use serde_json::Value;

pub const MIN_MENIT: f64 = 15.0;
const NYATA_FPS: f64 = 2.0;
const NYATA_RENDAH: f64 = 6.0;
const NYATA_PATAH: f64 = 11.0;

/// Angka gaya Indonesia: 1.290,9
pub fn angka(x: f64, desimal: usize) -> String {
    let s = format!("{:.desimal$}", x.abs());
    let (bulat, pecah) = s.split_once('.').unwrap_or((&s, ""));
    let mut hasil = String::new();
    for (i, c) in bulat.chars().enumerate() {
        if i > 0 && (bulat.len() - i) % 3 == 0 {
            hasil.push('.');
        }
        hasil.push(c);
    }
    let pecah = pecah.trim_end_matches('0');
    if !pecah.is_empty() {
        hasil = format!("{hasil},{pecah}");
    }
    if x < 0.0 && hasil != "0" { format!("-{hasil}") } else { hasil }
}

pub fn persen(x: f64) -> String {
    angka(x, 1) + "%"
}

pub fn tanggal(t: jiff::civil::DateTime) -> String {
    const BULAN: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des"];
    format!("{} {} {}", t.day(), BULAN[t.month() as usize - 1], crate::dasar::jam(t))
}

/// Nilai setting dalam bahasa yang dipakai di game.
pub fn nilai(kunci: &str, v: &Value) -> String {
    let s = match v {
        Value::Null => return "bawaan preset".into(),
        Value::Number(n) if kunci == "Jarak detail" => return format!("{}%", angka(n.as_f64().unwrap_or(0.0) * 100.0, 0)),
        Value::Bool(b) => return if *b { "Nyala" } else { "Mati" }.into(),
        Value::String(s) => s.clone(),
        lain => lain.to_string(),
    };
    if kunci == "Sharpening" && let Ok(x) = s.parse::<f64>() {
        return angka(x, 2);
    }
    match s.as_str() {
        "series_x" => "Series X", "series_s" => "Series S", "ps5" => "PS5", "ps5_pro" => "PS5 Pro", "fsr4" => "FSR 4", "fsr" => "FSR",
        "ultra_quality" => "Ultra Quality", "quality" => "Quality", "balanced" => "Balanced", "performance" => "Performance", "ultra_performance" => "Ultra Performance",
        "native" => "Native AA", "xefg" => "XeFG 2x", "xess 2x" => "XeSS 2x", "off" | "false" => "Mati", "on" | "true" => "Nyala",
        "low" => "Low", "medium" => "Medium", "high" => "High", "ultra" => "Ultra", "full" => "Full",
        _ => return s,
    }.into()
}

fn setting(s: &Sesi, kunci: &str) -> String {
    nilai(kunci, s.setting.get(kunci).unwrap_or(&Value::Null))
}

/// "PS5 Pro, FSR Ultra Quality, XeFG 2x"
pub fn ringkas_setting(s: &Sesi) -> String {
    let fg = setting(s, "Frame gen");
    format!("{}, FSR {}, {}", setting(s, "Preset"), setting(s, "Kualitas FSR"), if fg == "Mati" { "tanpa frame gen".into() } else { fg })
}

pub struct Beda {
    pub kunci: String,
    pub kini: String,
    pub dulu: String,
}

/// Setting yang berbeda. Nilai yang tidak tercatat di salah satu port tidak dianggap beda.
pub fn setting_beda(a: &Sesi, b: &Sesi) -> Vec<Beda> {
    let mut kunci: Vec<&String> = a.setting.keys().collect();
    kunci.extend(b.setting.keys().filter(|k| !a.setting.contains_key(*k)));
    kunci.into_iter().filter_map(|k| {
        let ambil = |s: &Sesi| s.setting.get(k).filter(|v| !v.is_null()).cloned();
        let (x, y) = (ambil(a), ambil(b));
        if a.port != b.port && (x.is_none() || y.is_none()) {
            return None;
        }
        let (kini, dulu) = (nilai(k, &x.unwrap_or_default()), nilai(k, &y.unwrap_or_default()));
        (kini != dulu).then(|| Beda { kunci: k.clone(), kini, dulu })
    }).collect()
}

/// Sesi terakhir sebelum `s` yang cukup lama, diutamakan pemain yang sama. `semua` terurut terbaru di depan.
pub fn pembanding<'a>(semua: &'a [Sesi], s: &Sesi) -> Option<&'a Sesi> {
    let lama = || semua.iter().filter(|x| x.mulai < s.mulai && x.ringkas.menit >= MIN_MENIT);
    lama().find(|x| s.pemain.is_some() && x.pemain == s.pemain).or_else(|| lama().next())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hasil {
    Baik,
    Buruk,
    Campur,
    Sama,
    Belum,
}

pub struct Putusan {
    pub hasil: Hasil,
    pub judul: &'static str,
    pub kalimat: String,
}

fn kapital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
}

pub fn putusan(a: &Sesi, b: Option<&Sesi>) -> Putusan {
    let r = &a.ringkas;
    if r.menit < MIN_MENIT {
        return Putusan { hasil: Hasil::Belum, judul: "Sesi terlalu pendek untuk disimpulkan", kalimat: format!("Baru {} menit gameplay, minimal {MIN_MENIT}.", angka(r.menit, 0)) };
    }
    let Some(q) = b.map(|b| &b.ringkas) else {
        return Putusan { hasil: Hasil::Belum, judul: "Belum ada pembanding", kalimat: "Sesi berikutnya akan dibandingkan dengan yang ini.".into() };
    };
    let (mut baik, mut buruk) = (vec![], vec![]);
    let mut nilai = |x: Option<f64>, y: Option<f64>, batas: f64, nama: &str| {
        if let (Some(x), Some(y)) = (x, y) && (x - y).abs() > batas {
            let arah = if x > y { "naik" } else { "turun" };
            if x > y { &mut baik } else { &mut buruk }.push(format!("{nama} {arah} dari {} ke {}", angka(y, 1), angka(x, 1)));
        }
    };
    nilai(r.fps, q.fps, NYATA_FPS, "fps");
    nilai(r.fps_rendah, q.fps_rendah, NYATA_RENDAH, "5% terendah");
    if let (Some(x), Some(y)) = (r.patah, q.patah) && (x - y).abs() > NYATA_PATAH {
        let arah = if x < y { "jarang" } else { "sering" };
        if x < y { &mut baik } else { &mut buruk }.push(format!("lebih {arah} patah, {} waktu main, tadinya {}", persen(x), persen(y)));
    }
    let (hasil, judul, kalimat) = match (baik.is_empty(), buruk.is_empty()) {
        (false, false) => (Hasil::Campur, "Ada yang naik, ada yang turun", format!("{}. Tapi {}.", kapital(&baik.join(", ")), buruk.join(", "))),
        (false, true) => (Hasil::Baik, "Lebih baik", kapital(&baik.join(", ")) + "."),
        (true, false) => (Hasil::Buruk, "Lebih buruk", kapital(&buruk.join(", ")) + "."),
        (true, true) => (Hasil::Sama, "Kurang lebih sama", format!("{} fps dan {} fps, masih dalam naik turun biasa.", angka(r.fps.unwrap_or(0.0), 1), angka(q.fps.unwrap_or(0.0), 1))),
    };
    Putusan { hasil, judul, kalimat }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::model::Ringkas;
    use jiff::civil::date;

    fn sesi(hari: i8, pemain: &str, menit: f64, fps: f64, rendah: f64, patah: Option<f64>) -> Sesi {
        let t = date(2026, 12, hari).at(20, 0, 0, 0);
        Sesi { id: hari.to_string(), port: "PengVIn".into(), versi: None, mulai: t, selesai: t, pemain: Some(pemain.into()), setting: Default::default(), diubah: vec![],
            ringkas: Ringkas { menit, fps: Some(fps), fps_rendah: Some(rendah), patah, ..Default::default() }, kejadian: vec![], momen: vec![], potongan: vec![], sensor: vec![] }
    }

    #[test]
    fn format_angka() {
        assert_eq!([angka(1290.92, 1), angka(29.0, 1), angka(-0.04, 1), angka(12.5, 0)], ["1.290,9", "29", "0", "12"]);
    }

    #[test]
    fn pembanding_lewati_sesi_pendek_dan_utamakan_pemain_sama() {
        let v = [sesi(24, "Main", 40.0, 30.0, 26.0, None), sesi(23, "Main", 5.0, 30.0, 26.0, None), sesi(22, "Kedua", 90.0, 30.0, 26.0, None), sesi(21, "Main", 60.0, 30.0, 26.0, None)];
        assert_eq!(pembanding(&v, &v[0]).unwrap().id, "21");
        assert_eq!(pembanding(&v, &v[2]).unwrap().id, "21"); // belum punya sesi sendiri
        assert!(pembanding(&v, &v[3]).is_none());
    }

    #[test]
    fn kesimpulan() {
        let dulu = sesi(1, "Main", 60.0, 29.2, 25.6, Some(0.0));
        let hasil = |fps, rendah, patah| putusan(&sesi(2, "Main", 60.0, fps, rendah, patah), Some(&dulu)).hasil;
        assert_eq!(hasil(27.8, 24.2, Some(0.0)), Hasil::Sama);
        assert_eq!(hasil(27.8, 24.2, Some(14.0)), Hasil::Buruk);
        assert_eq!(hasil(35.0, 30.0, None), Hasil::Baik);
        assert_eq!(hasil(35.0, 30.0, Some(40.0)), Hasil::Campur);
        assert_eq!(putusan(&sesi(2, "Main", 9.0, 50.0, 40.0, None), Some(&dulu)).hasil, Hasil::Belum);
    }
}
