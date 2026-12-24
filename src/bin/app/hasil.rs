//! Hasil satu sesi dibanding sesi sebelumnya, untuk layar penuh dan strip.
//! Bagian yang juga dipakai aplikasi utama ada di `isi`.

use crate::{foto::{Foto, potongan}, garis, gaya::*, isi::{self, kolom}, monitor::{KABEL_AI, KABEL_MB530P}, papan::*, strip::LEBAR};
use catatan_gta::{banding::*, dasar::Lokasi, heat::{FULL, Look, Pc}, model::*, panas::puncak, terjemah};
use gtk::{Box as Kotak, CenterBox, Orientation, Widget, prelude::*};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bentuk {
    Penuh,
    Ringkas,
}

type Ukur = (&'static str, fn(&Ringkas) -> Option<String>);

fn derajat(c: Option<f64>) -> Option<String> {
    c.map(|c| format!("{c:.0} °C"))
}

fn gb(mb: Option<f64>) -> Option<String> {
    mb.map(catatan_gta::petunjuk::gb)
}

fn ms(x: Option<f64>) -> Option<String> {
    x.map(|x| angka(x, 0) + " ms")
}

fn satu(x: Option<f64>) -> Option<String> {
    x.map(|x| angka(x, 1))
}

/// Tempat angka di kartu 910x512.
struct Kartu {
    cpu: (Letak, Gaya, f64),
    cpu_ket: Letak,
    gpu: (Letak, Gaya),
    gpu_ket: Letak,
    fps: (Letak, Gaya, f64),
    fps_ket: Letak,
    patah: (Letak, Gaya),
    patah_ket: (Letak, &'static str, &'static str),
}

const MB530P: Kartu = Kartu {
    cpu: (tengah(393., 127.), angka_besar(52., -1.), 75.),
    cpu_ket: di(358., 74.),
    gpu: (di(250., 306.), angka_besar(50., -1.)),
    gpu_ket: di(352., 326.),
    fps: (di(248., 370.), angka_besar(84., -3.).baris(0.9), 212.),
    fps_ket: di(252., 452.),
    patah: (di(470., 388.), angka_besar(50., -1.)),
    patah_ket: (di(472., 452.), "time hitching", "gaps not recorded"),
};

const AI: Kartu = Kartu {
    cpu: (tengah(387., 108.), angka_besar(80., -3.), 90.),
    cpu_ket: di(310., 40.),
    gpu: (di(470., 378.), angka_besar(60., -1.)),
    gpu_ket: di(474., 444.),
    fps: (di(42., 380.), angka_besar(96., -2.).baris(0.9), 280.),
    fps_ket: di(46., 476.),
    patah: (di(640., 196.), angka_besar(60., -1.)),
    patah_ket: (di(642., 262.), "of play time\nspent hitching", "Frame gaps\nnot recorded"),
};

fn kartu(pc: Pc, foto: &Foto, s: &Sesi, judul: &str, patah: Warna) -> Papan {
    let (t, r) = (if pc == Pc::Ai { &AI } else { &MB530P }, &s.ringkas);
    let p = Papan::baru(910., 512., false);
    p.taruh(&foto.gambar, kotak(0., 0., 910., 512.));
    foto.atur(puncak(r), Look::All);
    let jalur: Vec<_> = if pc == Pc::Ai { KABEL_AI } else { KABEL_MB530P }.iter().map(|k| (k.0 * 910. / 1920., k.1 * 512. / 1080.)).collect();
    let (kabel, letak) = garis::kabel(&jalur, 5.);
    kabel.isi(garis::tanda_sesi(s, 40));
    p.taruh(&kabel.area, letak);
    p.tulis(di(20., 14.), tebal(26., TERANG), judul);
    p.tulis(di(20., 46.), biasa(21., REDUP), &format!("{}, {} min", tanggal(s.mulai), angka(r.menit, 0)));
    p.tulis(t.fps.0, t.fps.1, &satu(r.fps).unwrap_or("–".into())).muat(t.fps.2);
    p.tulis(t.fps_ket, biasa(21., TERANG), if r.fps.is_some() { "median fps" } else { "fps not recorded" });
    if let Some(c) = r.cpu_maks {
        let g = Gaya { warna: if c >= t.cpu.2 { GELAP } else { TERANG }, ..t.cpu.1 };
        p.tulis(t.cpu.0, g, &format!("{c:.0}°"));
        p.tulis(t.cpu_ket, biasa(21., TERANG), "CPU peak");
    }
    if let Some(c) = r.hotspot_maks {
        p.tulis(t.gpu.0, t.gpu.1, &format!("{c:.0}°"));
        p.tulis(t.gpu_ket, biasa(21., TERANG), "GPU peak");
    } else if r.cpu_maks.is_none() {
        p.tulis(t.gpu.0, biasa(21., TERANG), "Temperatures not recorded");
    }
    let (letak, ada, kosong) = t.patah_ket;
    if let Some(x) = r.patah {
        p.tulis(t.patah.0, Gaya { warna: patah, ..t.patah.1 }, &persen(x));
    }
    p.tulis(letak, biasa(21., TERANG).baris(1.2), if r.patah.is_some() { ada } else { kosong });
    p
}

/// Pengganti kartu kanan kalau tidak ada yang bisa dibandingkan.
fn kartu_kosong(s: &Sesi, pendek: bool) -> Papan {
    let p = Papan::baru(910., 512., false);
    p.akar.add_css_class("kosong");
    if !pendek {
        p.tulis(di(60., 150.), tebal(40., TERANG), "Your next session goes here");
        p.tulis(di(60., 214.), biasa(24., REDUP).baris(1.35), "Play for at least 15 minutes and the two sessions\nwill be shown side by side.");
        p.taruh(&garis::colokan(58, REDUP, 2.5, [7., 7.]), di(60., 304.));
        return p;
    }
    let menit = s.ringkas.menit.floor() as usize;
    p.tulis(di(60., 150.), tebal(40., TERANG), &format!("{menit} of the {MIN_MENIT} minutes needed"));
    for i in 0..15 {
        let k = Kotak::builder().css_classes([if i < menit { "isi-terang" } else { "isi-redup" }]).build();
        p.taruh(&k, kotak((60. + 52.67 * f64::from(i as u8)).round(), 240., 45., 36.));
    }
    for (x, t) in [(60., "0"), (323.3, "5"), (586.7, "10"), (778., "15 min")] {
        p.tulis(di(x, 290.), biasa(21., REDUP), t);
    }
    p.tulis(di(60., 350.), biasa(21., REDUP), "Menus and loading screens are not counted.");
    p
}

const ANGKA: [Ukur; 6] = [
    ("Lowest 5% fps", |r| satu(r.fps_rendah)),
    ("Fps on screen", |r| satu(r.layar)),
    ("Longest gap", |r| ms(r.jeda_maks)),
    ("GPU edge peak", |r| derajat(r.edge_maks)),
    ("Game RAM", |r| gb(r.ram_maks)),
    ("VRAM", |r| gb(r.vram_maks)),
];

/// Angka sesi ini di sebelah angka sebelumnya. Yang tidak tercatat di sesi ini tidak ditulis.
fn tabel(p: &Papan, s: &Sesi, b: Option<&Sesi>) {
    let kanan = |x: f64, y| Letak { jangkar: 1., ..di(x, y) };
    let ini = if b.is_some() { 370. } else { 470. };
    p.tulis(di(40., 736.), tebal(26., TERANG), "Numbers");
    p.tulis(kanan(ini, 736.), biasa(21., TERANG), "this");
    if b.is_some() {
        p.tulis(kanan(470., 736.), biasa(21., REDUP), "before");
    }
    for (i, (nama, isi, f)) in ANGKA.iter().filter_map(|(n, f)| Some((n, f(&s.ringkas)?, f))).enumerate() {
        let y = 775. + 42. * i as f64;
        p.taruh(&Kotak::builder().css_classes(["garis-atas"]).build(), kotak(40., y, 430., 1.));
        p.tulis(di(40., y + 7.5), biasa(21., TERANG), nama);
        p.tulis(kanan(ini, y + 7.5), tebal(21., TERANG), &isi);
        if let Some(b) = b {
            p.tulis(kanan(470., y + 7.5), biasa(21., REDUP), &f(&b.ringkas).unwrap_or("–".into()));
        }
    }
}

fn penuh(lok: &Rc<Lokasi>, pc: Pc, s: &Sesi, b: Option<&Sesi>) -> Widget {
    let p = Papan::baru(1920., 1080., false);
    let q = putusan(s, b);
    let besar = matches!(q.hasil, Hasil::Baik | Hasil::Buruk);
    let judul = p.tulis(di(40., if besar { 24. } else { 28. }), if besar { angka_besar(104., -2.) } else { angka_besar(64., -1.) }, q.judul);
    let lebar = f64::from(judul.label.measure(Orientation::Horizontal, -1).1);
    let alasan = Tulisan::baru(biasa(26., TERANG).baris(1.4), &q.kalimat).lipat();
    let tinggi = f64::from(alasan.label.measure(Orientation::Vertical, 770).1);
    p.taruh(&alasan.label, kotak(80. + lebar, (24. + (if besar { 104. } else { 72. } - tinggi) / 2.).max(16.), 770., 0.));

    let b = b.filter(|_| q.hasil != Hasil::Pendek);
    let lebih = b.and_then(|b| lebih_patah(&s.ringkas, &b.ringkas));
    let [ini, dulu] = Foto::beberapa(lok, pc, FULL, 910, 512);
    p.taruh(&kartu(pc, &ini, s, "This session", if lebih == Some(true) { MERAH } else { TERANG }).akar, kotak(40., 196., 910., 512.));
    let kanan = b.map_or_else(|| kartu_kosong(s, q.hasil == Hasil::Pendek), |b| kartu(pc, &dulu, b, "Session before", if lebih == Some(false) { MERAH } else { TERANG }));
    p.taruh(&kanan.akar, kotak(970., 196., 910., 512.));

    tabel(&p, s, b);
    p.tulis(di(510., 736.), tebal(26., TERANG), "Real fps, minute by minute");
    p.taruh(&isi::grafik_fps(s, b, 440., 200., 21.).akar, di(510., 779.));
    if b.is_some() {
        p.tulis(di(510., 989.), biasa(21., LAMA), "Teal is the session before");
    }

    p.tulis(di(990., 736.), tebal(26., TERANG), "What happened");
    let k = kolom(10);
    for (teks, kapan, warna) in isi::yang_terjadi(s, 4, false) {
        let satu = kolom(0);
        satu.append(&Tulisan::baru(biasa(21., warna), &teks).muat(430.).label);
        satu.append(&Tulisan::baru(biasa(21., REDUP), &kapan).muat(430.).label);
        k.append(&satu);
    }
    p.taruh(&k, kotak(990., 779., 430., 0.));

    let (judul, daftar) = isi::setting(s, b, 3);
    let k = kolom(8);
    k.append(&Tulisan::baru(tebal(26., TERANG), &judul).label);
    k.append(&isi::daftar_setting(&daftar, 440., 130., 21., 8));
    let t = Tulisan::baru(tebal(26., TERANG), "How did it feel?");
    t.label.set_margin_top(6);
    k.append(&t.label);
    k.append(&isi::rasa(lok, &s.id, 21., "tepi-16", 3, 8, || ()));
    p.taruh(&k, kotak(1440., 736., 440., 0.));
    p.akar.upcast()
}

const ANGKA_STRIP: [Ukur; 8] = [
    ("median fps", |r| satu(r.fps)),
    ("time hitching", |r| r.patah.map(persen)),
    ("lowest 5%", |r| satu(r.fps_rendah)),
    ("on screen", |r| satu(r.layar)),
    ("longest gap", |r| ms(r.jeda_maks)),
    ("GPU peak", |r| derajat(r.hotspot_maks)),
    ("VRAM", |r| gb(r.vram_maks)),
    ("game RAM", |r| gb(r.ram_maks)),
];

/// "You changed the preset from PS5 Pro to PS5 and sun shadows from Ultra to High."
fn kalimat_setting(s: &Sesi, b: &Sesi) -> String {
    let v = isi::berubah(s, b);
    if v.is_empty() {
        return "You used the same settings as before.".into();
    }
    let mut bagian: Vec<String> = v.iter().take(3).map(|(nama, dari, ke)| {
        let nama = match nama.as_str() {
            "Preset" => "the preset".into(),
            "Port" => "the port".into(),
            "FSR quality" => "FSR".into(),
            // Singkatan seperti RT tetap huruf besar.
            n if n.chars().nth(1).is_some_and(char::is_lowercase) => n[..1].to_lowercase() + &n[1..],
            n => n.into(),
        };
        format!("{nama} from {dari} to {ke}")
    }).collect();
    if v.len() > 3 {
        bagian.push(format!("{} more", v.len() - 3));
    }
    let akhir = bagian.pop().unwrap_or_default();
    if bagian.is_empty() { format!("You changed {akhir}.") } else { format!("You changed {} and {akhir}.", bagian.join(", ")) }
}

fn ringkas(lok: &Rc<Lokasi>, pc: Pc, s: &Sesi, b: Option<&Sesi>) -> Widget {
    let q = putusan(s, b);
    let b = b.filter(|_| q.hasil != Hasil::Pendek);
    let k = kolom(0);
    let sisip = |w: &Widget, atas: i32| {
        w.set_margin_start(16);
        w.set_margin_end(16);
        w.set_margin_top(atas);
        k.append(w);
    };
    let judul = Tulisan::baru(biasa(17., TERANG), &format!("{}, {} min", hari(s.mulai), angka(s.ringkas.menit, 0)));
    judul.label.set_height_request(30);
    sisip(judul.label.upcast_ref(), 8);
    let besar = matches!(q.hasil, Hasil::Baik | Hasil::Buruk);
    sisip(Tulisan::baru(if besar { angka_besar(76., -1.) } else { angka_besar(38., 0.) }, q.judul).lipat().label.upcast_ref(), 18);
    sisip(Tulisan::baru(biasa(17., TERANG).baris(1.3), &q.singkat.replace(" the time before", " before")).lipat().label.upcast_ref(), 16);

    // Pendingin CPU dibelah dua, supaya suhunya terbaca berdampingan.
    let (y, x) = (if pc == Pc::Ai { 118.5 } else { 112. }, -344.2);
    let papan = Papan::baru(LEBAR, 214., false);
    let taruh = |f: &Foto, s: &Sesi, geser: f64, lebar: f64| {
        f.atur(puncak(&s.ringkas), Look::All);
        papan.taruh(&f.gambar, kotak(geser, 0., lebar, 214.));
        let Some(c) = s.ringkas.cpu_maks else { return };
        let (gelap, tengahnya) = (c >= if pc == Pc::Ai { 90. } else { 75. }, geser + lebar / 2. - if pc == Pc::Ai { 18. } else { 0. });
        let warna = if gelap { GELAP } else { TERANG };
        let (atas, besar, bawah, ket) = if pc == Pc::Ai { (36., 76., 124., warna) } else { (58., 58., 156., TERANG) };
        papan.tulis(tengah(tengahnya - 2., atas), Gaya { warna, ..angka_besar(besar, -1.) }, &format!("{c:.0}°"));
        papan.tulis(tengah(tengahnya, bawah), tebal(17., ket), "CPU peak");
    };
    let utuh = |x| [x, y, 1036.8, 583.2];
    if let Some(b) = b {
        let [ini, dulu] = Foto::beberapa(lok, pc, potongan(utuh(x), [0., 202., 209., 214.]), 209, 214);
        taruh(&ini, s, 0., 209.);
        taruh(&dulu, b, 211., 209.);
    } else {
        taruh(&Foto::baru(lok, pc, potongan(utuh(x + 105.5), [0., 202., LEBAR, 214.]), 420, 214), s, 0., LEBAR);
    }
    papan.akar.set_margin_top(10);
    k.append(&papan.akar);

    let baris = |ini: &str, nama: &str, dulu: &str, besar: f64, tinggi: i32| {
        let c = CenterBox::builder().css_classes(["garis-bawah"]).height_request(tinggi).build();
        c.set_start_widget(Some(&Tulisan::baru(tebal(besar, TERANG), ini).label));
        c.set_center_widget(Some(&Tulisan::baru(biasa(17., REDUP), nama).label));
        c.set_end_widget(Some(&Tulisan::baru(if besar > 17. { tebal(besar, REDUP) } else { biasa(17., REDUP) }, dulu).label));
        c
    };
    sisip(baris("This session", "", if b.is_some() { "Before" } else { "" }, 17., 26).upcast_ref(), 8);
    for (i, (nama, f)) in ANGKA_STRIP.iter().enumerate() {
        let Some(ini) = f(&s.ringkas) else { continue };
        let dulu = b.map_or(String::new(), |b| f(&b.ringkas).unwrap_or("–".into()));
        let (besar, tinggi) = if i < 2 { (25., 38) } else { (17., 27) };
        sisip(baris(&ini, nama, &dulu, besar, tinggi).upcast_ref(), 0);
    }

    let judul = |s: &str| Tulisan::baru(tebal(19., TERANG), s).label.upcast::<Widget>();
    sisip(&judul("What happened"), 10);
    for (teks, kapan, warna) in isi::yang_terjadi(s, 4, true) {
        sisip(crate::strip::baris(&teks.replace(" reached ", " ").replace(", reconnected", "").replace("The game", "Game"), warna, &kapan, REDUP).upcast_ref(), 5);
    }
    let teks = b.map_or_else(|| format!("You played {}, {}.", s.port, ringkas_setting(s)), |b| kalimat_setting(s, b));
    sisip(Tulisan::baru(biasa(17., TERANG).baris(1.3), &teks).lipat().label.upcast_ref(), 12);
    sisip(&judul("How did it feel?"), 12);
    sisip(isi::rasa(lok, &s.id, 17., "tepi-13", 3, 6, || ()).upcast_ref(), 5);
    k.set_margin_bottom(16);
    k.upcast()
}

pub fn halaman(lok: &Rc<Lokasi>, pc: Pc, s: &Sesi, b: Option<&Sesi>, bentuk: Bentuk) -> Widget {
    if bentuk == Bentuk::Penuh { penuh(lok, pc, s, b) } else { ringkas(lok, pc, s, b) }
}

/// Nama dan nilai setting utama sesi ini, untuk halaman tanpa pembanding.
pub fn setting_utama(s: &Sesi) -> Vec<(String, String)> {
    ["Preset", "Kualitas FSR", "Bayangan matahari"].iter().filter_map(|k| Some((terjemah::setting(k).to_string(), nilai(k, s.setting.get(*k)?)))).collect()
}
