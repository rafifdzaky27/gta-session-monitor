//! Bagian isi sesi yang sama di halaman hasil dan aplikasi utama.

use crate::{garis::{self, Lukisan}, gaya::*, hasil::setting_utama, papan::*};
use catatan_gta::{banding::*, dasar::{Lokasi, maks, median}, model::*, simpanan::{pengguna, ubah_pengguna}, terjemah};
use gtk::{Box as Kotak, Grid, Orientation, cairo::LineJoin, prelude::*};
use std::rc::Rc;

pub fn kolom(jarak: i32) -> Kotak {
    Kotak::builder().orientation(Orientation::Vertical).spacing(jarak).build()
}

/// Apa yang terjadi di sesi ini, paling banyak `muat` baris: teks, kapan, warnanya.
/// Yang merah dulu, lalu jeda terparah dengan sebabnya, lalu sisanya.
pub fn yang_terjadi(s: &Sesi, muat: usize, pendek: bool) -> Vec<(String, String, Warna)> {
    let mut v: Vec<_> = s.kejadian.iter().map(|k| (k.teks.clone(), if pendek { k.rinci.replace(" of play over ", " over ").replace("unknown reason, ", "") } else { k.rinci.clone() }, warna_masalah(k.tingkat))).collect();
    v.sort_by_key(|k| k.2 != MERAH);
    let lebih = v.len().saturating_sub(muat);
    let mut momen = s.momen.iter().map(|m| {
        let sebab = match (m.tanda.join(" and "), m.sensor) {
            (t, _) if !t.is_empty() => if pendek { format!("{t} too") } else { format!("same time as {t}") },
            (_, true) => "cause unknown".into(),
            _ => "sensors not recorded".into(),
        };
        (format!("{} ms gap, {sebab}", angka(m.jeda, 0)), m.jam.clone(), TERANG)
    });
    if v.len() < muat && let Some(m) = momen.next() {
        v.insert(v.iter().take_while(|k| k.2 == MERAH).count(), m);
    }
    v.extend(momen);
    v.truncate(muat);
    if lebih > 0 {
        v.pop();
        v.push((format!("And {} more, see the app", lebih + 1), String::new(), REDUP));
    }
    if v.is_empty() {
        v.push(("No problems recorded".into(), String::new(), TERANG));
    }
    v
}

/// Setting yang berbeda: nama, dulu, sekarang. Pindah port ikut dihitung.
pub fn berubah(s: &Sesi, b: &Sesi) -> Vec<(String, String, String)> {
    let port = (s.port != b.port).then(|| ("Port".to_string(), b.port.clone(), s.port.clone()));
    port.into_iter().chain(setting_beda(s, b).into_iter().map(|d| (terjemah::setting(&d.kunci).to_string(), d.dulu, d.kini))).collect()
}

/// Judul dan isi daftar setting, paling banyak `muat` baris.
pub fn setting(s: &Sesi, b: Option<&Sesi>, muat: usize) -> (String, Vec<(String, String)>) {
    let Some(b) = b else { return ("Settings used".into(), setting_utama(s)) };
    let v = berubah(s, b);
    let judul = match v.len() {
        0 => return ("Same settings as before".into(), setting_utama(s)),
        1 => "You changed 1 setting".into(),
        n => format!("You changed {n} settings"),
    };
    let mut d: Vec<_> = v.iter().take(if v.len() > muat { muat - 1 } else { muat }).map(|(n, dari, ke)| (n.clone(), format!("{dari} to {ke}"))).collect();
    if v.len() > d.len() {
        d.push((format!("And {} more, see the app", v.len() - d.len()), String::new()));
    }
    (judul, d)
}

/// Nama setting dan nilainya. Kolom nama selebar `nama`, atau lebih kalau ada yang panjang.
pub fn daftar_setting(v: &[(String, String)], lebar: f64, nama: f64, besar: f64, jarak: i32) -> Grid {
    let g = Grid::builder().row_spacing(jarak).build();
    let label: Vec<_> = v.iter().map(|(n, _)| Tulisan::baru(biasa(besar, REDUP), n)).collect();
    let kolom = label.iter().zip(v).filter(|(_, v)| !v.1.is_empty()).map(|(t, _)| f64::from(t.label.measure(Orientation::Horizontal, -1).1) + 14.).fold(nama, f64::max);
    for (i, (t, (_, isi))) in label.iter().zip(v).enumerate() {
        if isi.is_empty() {
            g.attach(&t.label, 0, i as i32, 2, 1);
            continue;
        }
        t.label.set_width_request(kolom as i32);
        g.attach(&t.label, 0, i as i32, 1, 1);
        g.attach(&Tulisan::baru(biasa(besar, TERANG), isi).muat(lebar - kolom).label, 1, i as i32, 1, 1);
    }
    g
}

/// Pilihan rasa main, `sebaris` tombol tiap baris. Langsung disimpan.
pub fn rasa(lok: &Rc<Lokasi>, id: &str, besar: f64, tepi: &str, sebaris: usize, jarak: i32, selesai: impl Fn() + Clone + 'static) -> Kotak {
    let k = kolom(jarak);
    let ada = pengguna(lok).catatan.get(id).cloned().unwrap_or_default().rasa;
    for bagian in terjemah::RASA.chunks(sebaris) {
        let b = Kotak::builder().spacing(jarak).build();
        for (simpan, nama) in bagian {
            let t = pilihan_centang(nama, besar, ada.iter().any(|x| x == simpan));
            t.add_css_class(tepi);
            let (lok, id, selesai) = (lok.clone(), id.to_string(), selesai.clone());
            t.connect_toggled(move |t| {
                ubah_pengguna(&lok, |p| {
                    let v = &mut p.catatan.entry(id.clone()).or_default().rasa;
                    v.retain(|x| x != simpan);
                    if t.is_active() {
                        v.push((*simpan).into());
                    }
                });
                selesai();
            });
            b.append(&t);
        }
        k.append(&b);
    }
    k
}

type Seri = Vec<(f64, f64)>;

/// Gabungkan titik 5 detik jadi satu angka per menit.
fn per_menit(v: impl Iterator<Item = (f64, Option<f64>)>, f: impl Fn(&[f64]) -> Option<f64>) -> Seri {
    let mut kumpul: Vec<(f64, Vec<f64>)> = vec![];
    for (m, y) in v {
        let (m, Some(y)) = (m.floor(), y) else { continue };
        match kumpul.last_mut() {
            Some(k) if k.0 == m => k.1.push(y),
            _ => kumpul.push((m, vec![y])),
        }
    }
    kumpul.into_iter().filter_map(|(m, v)| Some((m, f(&v)?))).collect()
}

/// Grafik per menit: sesi ini terang, pembanding teal di belakangnya. `y` memberi tinggi 0 sampai 1.
fn grafik(seri: [Seri; 2], w: f64, h: f64, huruf: f64, tanda: &[f64], y: impl Fn(f64) -> f64 + 'static) -> Papan {
    let p = Papan::lentur(w, h);
    let kiri = tanda.iter().map(|t| angka(*t, 0).len()).max().unwrap_or(2) as f64 * huruf * 0.62 + 8.;
    let x = seri.iter().flatten().map(|t| t.0).fold(1., f64::max);
    let garis: Vec<f64> = tanda.iter().map(|t| y(*t)).collect();
    for (t, g) in tanda.iter().zip(&garis) {
        // Tulisan paling atas tidak keluar dari grafiknya.
        p.tulis(di(0., ((1. - g) * h - huruf * 0.6).max(0.)), biasa(huruf, REDUP), &angka(*t, 0));
    }
    let l = Lukisan::baru((w - kiri) as i32, h as i32, (), move |cr, w, h, ()| {
        cr.set_line_join(LineJoin::Round);
        sumber(cr, TERANG, 0.2);
        cr.set_line_width(1.);
        for g in &garis {
            let y = ((1. - g) * (h - 1.)).round() + 0.5;
            cr.move_to(0., y);
            cr.line_to(w, y);
        }
        cr.stroke()?;
        for (s, warna, tebal) in [(&seri[1], 0x4F9AA0, 2.5), (&seri[0], TERANG, 3.)] {
            sumber(cr, warna, 1.);
            cr.set_line_width(tebal);
            // Menit yang bolong berarti menu atau loading, jangan disambung.
            for bagian in s.chunk_by(|a, b| b.0 - a.0 < 3.) {
                bagian.iter().for_each(|t| cr.line_to(t.0 / x * w, h - tebal / 2. - y(t.1).clamp(0., 1.) * (h - tebal)));
                cr.stroke()?;
            }
        }
        Ok(())
    });
    p.taruh(&l.area, sampai(kiri, 0., 0., h));
    p
}

pub fn grafik_fps(s: &Sesi, b: Option<&Sesi>, w: f64, h: f64, huruf: f64) -> Papan {
    let seri = [Some(s), b].map(|s| s.map_or(vec![], |s| per_menit(s.potongan.iter().map(|p| (p.0, Some(p.1))), median)));
    let semua = || seri.iter().flatten().map(|t| t.1);
    let hi = ((semua().fold(0., f64::max) / 10.).ceil() * 10.).max(30.);
    let lo = ((semua().fold(f64::MAX, f64::min) / 10.).floor() * 10.).min(hi - 30.).max(0.);
    let langkah = [10., 20., 50., 100.].into_iter().find(|l| (hi - lo) / l <= 4.).unwrap_or(200.);
    let tanda: Vec<f64> = (0..5).map(|i| hi - langkah * f64::from(i)).filter(|t| *t > lo).collect();
    grafik(seri, w, h, huruf, &tanda, move |v| (v - lo) / (hi - lo))
}

/// Jeda terlama tiap menit, skala log supaya 50 ms dan 1 detik sama-sama terbaca. `None` kalau tidak tercatat.
pub fn grafik_jeda(s: &Sesi, b: Option<&Sesi>, w: f64, h: f64, huruf: f64) -> Option<Papan> {
    let seri = [Some(s), b].map(|s| s.map_or(vec![], |s| per_menit(s.potongan.iter().map(|p| (p.0, p.2)), |v| maks(v.iter().copied()))));
    if seri[0].is_empty() {
        return None;
    }
    let hi = seri.iter().flatten().map(|t| t.1).fold(150., f64::max) * 1.1;
    let tanda: Vec<f64> = [50., 100., 500., 2000., 10000.].into_iter().filter(|t| *t < hi).collect();
    let lo = 30f64.ln();
    Some(grafik(seri, w, h, huruf, &tanda, move |v| (v.max(1.).ln() - lo) / (hi.ln() - lo)))
}

/// Garis pendek yang jumlahnya sama dengan frame dalam satu detik.
pub fn frame(w: i32, h: i32, fps: f64, warna: Warna, tebal: f64) -> gtk::DrawingArea {
    Lukisan::baru(w, h, (), move |cr, w, h, ()| {
        sumber(cr, warna, 1.);
        for i in 0..fps.min(400.).ceil() as i32 {
            // Garis paling sempit setengah jaraknya, supaya fps tinggi tidak jadi satu blok.
            cr.rectangle(f64::from(i) * w / fps, 0., tebal.min(w / fps / 2.), h);
        }
        cr.fill()
    }).area
}

/// Garis di bawah baris sesi, bolong di menit yang patah. Tipis kalau jedanya tidak tercatat.
pub fn garis_menit(w: i32, s: &Sesi, warna: Warna) -> Lukisan<Warna> {
    let (menit, tanda) = (s.ringkas.menit, garis::tanda_sesi(s, s.ringkas.menit.round().max(1.) as usize));
    Lukisan::baru(w, 12, warna, move |cr, w, _, warna| {
        let panjang = (menit * 4.15).min(w);
        sumber(cr, *warna, 1.);
        if tanda.is_empty() {
            cr.rectangle(0., 5.5, panjang, 1.);
        }
        let langkah = panjang / tanda.len().max(1) as f64;
        for (i, _) in tanda.iter().enumerate().filter(|(_, t)| **t != garis::Tanda::Patah) {
            cr.rectangle(i as f64 * langkah, 4., langkah + 0.1, 4.);
        }
        cr.fill()
    })
}
