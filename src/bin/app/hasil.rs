//! Hasil satu sesi dibanding sesi lain. Dipakai di monitor kedua dan di aplikasi utama.

use crate::{grafik::{self, FPS, Garis, Grafik, Isi, LAMA, banding}, widget::*};
use catatan_gta::{banding::*, dasar::{Lokasi, maks, median}, model::*, simpanan::{pengguna, ubah_pengguna}};
use gtk::{Align, Box as Kotak, Grid, Overlay, ToggleButton, prelude::*};
use std::rc::Rc;

pub const RASA: [&str; 5] = ["Mulus", "Patah-patah", "Blur", "Ghosting", "Input telat"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bentuk {
    Penuh,
    Ringkas,
    Utama,
}

impl Bentuk {
    /// Nilai menurut bentuk: layar penuh, strip, aplikasi utama.
    fn pilih<T>(self, penuh: T, ringkas: T, utama: T) -> T {
        match self {
            Self::Penuh => penuh,
            Self::Ringkas => ringkas,
            Self::Utama => utama,
        }
    }

    fn kartu(self, isi: &Kotak) -> Overlay {
        kartu(isi, None, self.pilih(16, 14, 18), self.pilih(24, 16, 20))
    }
}

/// Nama, warna, nilai, satuan, desimal, dan batas selisih yang dianggap nyata (0 berarti tidak dinilai).
type Ukur = (&'static str, &'static str, fn(&Ringkas) -> Option<f64>, &'static str, usize, f64);
const UBIN: [Ukur; 6] = [
    ("Waktu patah", "w-fps", |r| r.patah, "%", 1, 11.0),
    ("Jeda terlama", "w-fps", |r| r.jeda_maks, "ms", 0, 0.0),
    ("CPU tertinggi", "w-cpu", |r| r.cpu_maks, "°C", 0, 0.0),
    ("GPU tertinggi", "w-gpu", |r| r.hotspot_maks, "°C", 0, 0.0),
    ("RAM game", "w-ram", |r| r.ram_maks.map(|x| x / 1024.0), "GB", 1, 0.0),
    ("VRAM", "w-vram", |r| r.vram_maks.map(|x| x / 1024.0), "GB", 1, 0.0),
];

fn ubin(s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk) -> Grid {
    let jarak = bentuk.pilih(16, 12, 14);
    let g = Grid::builder().column_homogeneous(true).column_spacing(jarak).row_spacing(jarak).build();
    // Sesi lama belum punya data sensor, jadi yang kosong tidak ditampilkan.
    let ada: Vec<&Ukur> = UBIN.iter().filter(|u| (u.2)(&s.ringkas).is_some()).collect();
    let kol = bentuk.pilih(6, 2, 3);
    for (i, (nama, kelas, f, satuan, des, nyata)) in ada.into_iter().enumerate() {
        let (x, y) = (f(&s.ringkas).unwrap_or(0.0), b.and_then(|b| f(&b.ringkas)));
        let k = kolom(0);
        k.append(&teks(nama, &["nama", kelas]));
        let n = baris(bentuk.pilih(8, 4, 5));
        // Warna hanya untuk selisih yang lebih besar dari naik turun biasa.
        let beda = y.map(|y| x - y).filter(|d| *nyata > 0.0 && d.abs() > *nyata);
        let warna = beda.map_or("", |d| if d > 0.0 { "merah" } else { "hijau" });
        let v = teks(&angka(x, *des), &["nilai", "kecil", warna]);
        v.set_valign(Align::Baseline);
        n.append(&v);
        let t = teks(satuan, &["satuan", "kecil"]);
        t.set_valign(Align::Baseline);
        n.append(&t);
        k.append(&n);
        let kaki = match (b, y) {
            (None, _) => String::new(),
            (_, Some(y)) => format!("pembanding {}", angka(y, *des)),
            _ => "pembanding nggak tercatat".into(),
        };
        k.append(&teks(&kaki, &["redup", "rinci"]));
        let o = kartu(&k, None, bentuk.pilih(14, 12, 14), bentuk.pilih(24, 14, 18));
        o.set_hexpand(true);
        g.attach(&o, i as i32 % kol, i as i32 / kol, 1, 1);
    }
    g
}

const DUA_SESI: [(&str, &str); 2] = [("w-fps", "sesi ini"), ("redup", "pembanding")];

fn keterangan(bentuk: Bentuk, isi: [(&str, &str); 2]) -> Kotak {
    let k = baris(bentuk.pilih(20, 14, 16));
    for (warna, s) in isi {
        let b = baris(6);
        b.append(&teks("■", &[warna, "rinci"]));
        b.append(&teks(s, &["redup", "rinci"]));
        k.append(&b);
    }
    k
}

fn batang(s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk) -> Overlay {
    let k = kolom(bentuk.pilih(16, 12, 12));
    let atas = baris(10);
    atas.append(&teks("Perbandingan fps", &["nama"]));
    atas.append(&renggang());
    if b.is_some() {
        atas.append(&keterangan(bentuk, DUA_SESI));
    }
    k.append(&atas);
    let f: [(&str, fn(&Ringkas) -> Option<f64>); 3] = [("Median", |r| r.fps), ("5% terendah", |r| r.fps_rendah), ("Di layar", |r| r.layar)];
    let data = f.iter().map(|(nama, f)| {
        let v = [(f(&s.ringkas), FPS), (b.and_then(|b| f(&b.ringkas)), LAMA)];
        (nama.to_string(), v.into_iter().filter_map(|(x, w)| Some((x?, w))).collect())
    }).collect();
    k.append(&banding(data, bentuk.pilih(18.0, 14.0, 13.5), bentuk.pilih(19.0, 15.0, 15.0)));
    bentuk.kartu(&k)
}

/// Gabungkan titik 5 detik jadi satu angka per menit.
fn per_menit(v: impl Iterator<Item = (f64, Option<f64>)>, f: impl Fn(&[f64]) -> Option<f64>) -> Vec<(f64, f64)> {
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

fn grafik(judul: &str, s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk, jeda: bool) -> Overlay {
    let seri = |nama, warna, pekat, s: &Sesi| Garis {
        nama, warna, tebal: bentuk.pilih(3.0, 2.0, 2.0), pekat,
        titik: if jeda { per_menit(s.potongan.iter().map(|p| (p.0, p.2)), |v| maks(v.iter().copied())) } else { per_menit(s.potongan.iter().map(|p| (p.0, Some(p.1))), median) },
    };
    let mut garis = vec![seri("sesi ini", FPS, (1.0, 0.22), s)];
    // Pembanding digambar di atas supaya tidak tertutup.
    garis.extend(b.map(|b| seri("pembanding", LAMA, (1.0, 0.0), b)));
    let atas = baris(10);
    atas.append(&teks(judul, &["nama"]));
    atas.append(&renggang());
    // Grafik jeda selalu di dekat grafik fps, jadi keterangan warnanya cukup sekali.
    if b.is_some() && !jeda {
        atas.append(&keterangan(bentuk, DUA_SESI));
    }
    if garis[0].titik.is_empty() {
        let k = kolom(8);
        k.append(&atas);
        k.append(&teks("Nggak tercatat, karena frame gen mati.", &["redup"]));
        return bentuk.kartu(&k);
    }
    let x = garis.iter().flat_map(|g| g.titik.iter().map(|p| p.0)).fold(5.0, f64::max);
    let puncak = garis.iter().flat_map(|g| g.titik.iter().map(|p| p.1)).fold(0.0, f64::max);
    let langkah = [5.0, 10.0, 20.0, 30.0, 60.0].into_iter().find(|l| x / l <= 6.0).unwrap_or(120.0);
    let tinggi = if jeda { bentuk.pilih(200, 170, 190) } else { bentuk.pilih(280, 190, 230) };
    let g = Grafik::baru(260, tinggi);
    let isi = if jeda {
        let y = [100.0, 200.0, 500.0, 1000.0, 2000.0].into_iter().find(|a| puncak <= *a).unwrap_or(5000.0);
        Isi { y: (10.0, y), log: true, tanda: [100.0, 1000.0].into_iter().filter(|t| *t <= y).collect(), batas: Some(50.0), satuan: "ms", ..Isi::default() }
    } else {
        let y = (puncak / 10.0).ceil().max(4.0) * 10.0;
        Isi { y: (0.0, y), tanda: (1..=(y / 10.0) as i32).map(|i| f64::from(i) * 10.0).collect(), satuan: "fps", ..Isi::default() }
    };
    let sumbu_x = (0..=(x / langkah) as i32).map(|i| (f64::from(i) * langkah, if i == 0 { "menit 0".into() } else { angka(f64::from(i) * langkah, 0) })).collect();
    let hrf = bentuk.pilih(16.0, 12.0, 12.5);
    g.isi(Isi { garis, x, sumbu_x, huruf: hrf, mulai: bentuk.pilih(68.0, 52.0, 58.0) / f64::from(tinggi), ..isi });
    kartu(&atas, Some(&g), bentuk.pilih(16, 14, 16), bentuk.pilih(24, 16, 20))
}

fn kejadian(s: &Sesi, banyak: usize, bentuk: Bentuk) -> Overlay {
    let r = bentuk != Bentuk::Penuh;
    let k = kolom(bentuk.pilih(12, 8, 8));
    k.append(&teks("Yang terjadi", &["nama"]));
    for e in s.kejadian.iter().take(banyak) {
        k.append(&soal(&e.teks, "", "", e.tingkat, false, r));
    }
    for m in s.momen.iter().take(banyak.saturating_sub(s.kejadian.len())) {
        let sebab = if !m.tanda.is_empty() { format!("bersamaan dengan {}", m.tanda.join(", ")) } else if m.sensor { "belum ketahuan sebabnya".into() } else { "sensor nggak tercatat".into() };
        let b = baris(12);
        tepi(&b, 0, bentuk.pilih(18, 12, 12));
        let kiri = paragraf(&format!("Jeda {} ms, {sebab}", angka(m.jeda, 0)), &["rinci"]);
        kiri.set_hexpand(true);
        b.append(&kiri);
        let j = kanan(&m.jam, &["redup", "rinci"]);
        j.set_valign(Align::Start);
        b.append(&j);
        k.append(&b);
    }
    if s.kejadian.is_empty() && s.momen.is_empty() {
        k.append(&paragraf("Nggak ada masalah yang terukur.", &["redup"]));
    }
    bentuk.kartu(&k)
}

fn beda(s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk) -> Overlay {
    let k = kolom(bentuk.pilih(12, 8, 8));
    k.append(&teks("Setting yang berubah", &["nama"]));
    let v = b.map(|b| setting_beda(s, b)).unwrap_or_default();
    if v.is_empty() {
        k.append(&paragraf(if b.is_some() { "Nggak ada, sama persis." } else { "Belum ada pembanding." }, &["redup"]));
    }
    let g = Grid::builder().column_spacing(bentuk.pilih(18, 10, 16)).row_spacing(5).build();
    // Layar penuh tidak bisa digulir, jadi sisanya cukup disebut jumlahnya.
    let muat = bentuk.pilih(4, usize::MAX, usize::MAX);
    for (i, d) in v.iter().take(muat).enumerate() {
        let kini = paragraf(&d.kini, &["judul", "rinci"]);
        kini.set_hexpand(true);
        g.attach(&teks(&d.kunci, &["redup", "rinci"]), 0, i as i32, 1, 1);
        g.attach(&teks(&d.dulu, &["redup", "rinci"]), 1, i as i32, 1, 1);
        g.attach(&teks("→", &["redup", "rinci"]), 2, i as i32, 1, 1);
        g.attach(&kini, 3, i as i32, 1, 1);
    }
    k.append(&g);
    if v.len() > muat {
        k.append(&teks(&format!("dan {} lagi, lihat di aplikasi", v.len() - muat), &["redup", "rinci"]));
    }
    bentuk.kartu(&k)
}

/// Pilihan rasa main. Pembungkusnya diisi pemanggil kalau ada tambahan.
pub fn rasa(lok: &Rc<Lokasi>, id: &str) -> Kotak {
    let k = kolom(10);
    k.append(&teks("Rasanya gimana?", &["nama"]));
    let pilihan = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).column_spacing(4).row_spacing(4).max_children_per_line(5).halign(Align::Start).build();
    let ada = pengguna(lok).catatan.get(id).cloned().unwrap_or_default().rasa;
    for r in RASA {
        let t = ToggleButton::builder().label(r).active(ada.iter().any(|x| x == r)).css_classes(["datar"]).build();
        let (lok, id) = (lok.clone(), id.to_string());
        t.connect_toggled(move |t| {
            ubah_pengguna(&lok, |p| {
                let v = &mut p.catatan.entry(id.clone()).or_default().rasa;
                v.retain(|x| x != r);
                if t.is_active() {
                    v.push(r.into());
                }
            });
        });
        pilihan.insert(&t, -1);
    }
    k.append(&pilihan);
    k
}

pub fn halaman(lok: &Rc<Lokasi>, s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk) -> Kotak {
    let p = putusan(s, b);
    let jarak = bentuk.pilih(16, 12, 14);
    let akar = kolom(jarak);
    akar.add_css_class(bentuk.pilih("penuh", "ringkas", "utama"));
    let kepala = kolom(bentuk.pilih(6, 4, 4));
    kepala.append(&paragraf(p.judul, &["putusan", match p.hasil { Hasil::Baik => "hijau", Hasil::Buruk => "merah", _ => "biasa" }]));
    kepala.append(&paragraf(&p.kalimat, &["kalimat"]));
    if let (Some(b), true) = (b, bentuk != Bentuk::Utama) {
        let lain = if b.pemain != s.pemain { format!(", save {}", b.pemain.as_deref().unwrap_or("lain")) } else { String::new() };
        kepala.append(&paragraf(&format!("Pembanding: {}, {}, {}{lain}", tanggal(b.mulai), b.port, ringkas_setting(b)), &["redup", "rinci"]));
    }
    let kartu_kepala = bentuk.kartu(&kepala);
    kartu_kepala.set_hexpand(true);
    let fps = grafik("FPS asli per menit", s, b, bentuk, false);
    let jeda = grafik("Jeda terlama per menit", s, b, bentuk, true);
    fps.set_hexpand(true);
    let sejajar = |v: &[&Overlay]| {
        let k = baris(jarak);
        for w in v {
            k.append(*w);
        }
        k
    };
    match bentuk {
        Bentuk::Penuh => {
            let r = bentuk.kartu(&rasa(lok, &s.id));
            r.set_size_request(620, -1);
            akar.append(&sejajar(&[&kartu_kepala, &r]));
            let bt = batang(s, b, bentuk);
            bt.set_size_request(620, -1);
            akar.append(&sejajar(&[&fps, &bt]));
            akar.append(&ubin(s, b, bentuk));
            let bawah = sejajar(&[&kejadian(s, 3, bentuk), &jeda, &beda(s, b, bentuk)]);
            bawah.set_homogeneous(true);
            bawah.set_vexpand(true);
            akar.append(&bawah);
        }
        Bentuk::Ringkas => {
            for w in [&kartu_kepala, &batang(s, b, bentuk)] {
                akar.append(w);
            }
            akar.append(&ubin(s, b, bentuk));
            for w in [&kejadian(s, 5, bentuk), &fps, &jeda, &beda(s, b, bentuk), &bentuk.kartu(&rasa(lok, &s.id))] {
                akar.append(w);
            }
        }
        Bentuk::Utama => {
            let bt = batang(s, b, bentuk);
            bt.set_hexpand(true);
            let kj = kejadian(s, 6, bentuk);
            kj.set_hexpand(true);
            akar.append(&kartu_kepala);
            let k = sejajar(&[&bt, &kj]);
            k.set_homogeneous(true);
            akar.append(&k);
            akar.append(&ubin(s, b, bentuk));
            for w in [&fps, &jeda, &beda(s, b, bentuk)] {
                akar.append(w);
            }
        }
    }
    akar
}

/// Rata-rata per setting sebagai batang: median, lalu 5% terendah dengan warna yang sama tapi redup.
pub fn batang_setting(data: Vec<(String, f64, f64)>) -> Overlay {
    let redup = (FPS.0 * 0.45, FPS.1 * 0.45, FPS.2 * 0.45);
    let k = kolom(16);
    k.append(&keterangan(Bentuk::Utama, [("w-fps", "median"), ("w-fps-redup", "5% terendah")]));
    k.append(&grafik::banding(data.into_iter().map(|(n, a, b)| (n, vec![(a, FPS), (b, redup)])).collect(), 14.0, 16.0));
    Bentuk::Utama.kartu(&k)
}

/// Satu masalah. Latar berwarna hanya untuk yang sedang terjadi.
fn soal(judul: &str, kapan: &str, rinci: &str, tingkat: Tingkat, aktif: bool, ringkas: bool) -> Kotak {
    let luar = kolom(0);
    luar.add_css_class("soal");
    if aktif {
        tandai(&luar, Some(tingkat));
    }
    let k = kolom(if ringkas { 1 } else { 3 });
    tepi(&k, if ringkas { 8 } else { 12 }, if ringkas { 12 } else { 18 });
    let atas = baris(10);
    let j = paragraf("", &["judul"]);
    j.set_hexpand(true);
    isi(&j, judul, Some(tingkat));
    atas.append(&j);
    let w = kanan(kapan, &["redup", "rinci"]);
    w.set_valign(Align::Start);
    w.set_margin_top(2);
    atas.append(&w);
    k.append(&atas);
    if !rinci.is_empty() {
        k.append(&paragraf(rinci, &["redup", "rinci"]));
    }
    luar.append(&k);
    luar
}
