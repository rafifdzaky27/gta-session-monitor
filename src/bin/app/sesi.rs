//! Halaman satu sesi di aplikasi utama: gambar PC, putusan, lalu rinciannya.

use crate::{foto::{Foto, potongan}, garis::{self, Lukisan}, gaya::*, isi::{self, kolom}, papan::*};
use catatan_gta::{banding::*, dasar::Lokasi, heat::{Look, Pc}, model::*, panas::puncak, petunjuk::gb};
use gtk::{Align, Box as Kotak, Button, CheckButton, Entry, Orientation, Revealer, prelude::*};
use std::rc::Rc;

/// Tempat sesuatu di gambar PC, dihitung dari sudut gambarnya.
struct Tempat {
    foto: [f64; 4],
    pudar: f64,
    cpu: (Letak, Gaya, f64),
    cpu_ket: Letak,
    gpu: Letak,
    gpu_ket: Letak,
    kanan: f64,
    /// Lubang kabel sesi ini dan sesi pembandingnya, lalu lubang kosong saat menarik.
    lubang: [(f64, f64); 2],
    kosong: (f64, f64),
    /// Gambar di kepala yang menyusut, dan tinggi dua kabelnya.
    kecil: [f64; 4],
    kabel_kecil: [f64; 2],
}

const AI: Tempat = Tempat {
    foto: [-72., -51.8, 1036.8, 583.2], pudar: 98.,
    cpu: (tengah(360.5, 92.), angka_besar(88., -1.), 90.), cpu_ket: di(279., 6.), gpu: di(180., 367.), gpu_ket: di(264., 378.), kanan: 640.,
    lubang: [(104., 189.36), (104., 322.56)], kosong: (104., 322.),
    kecil: [-10.8, -130.5, 648., 364.5], kabel_kecil: [20.25, 103.5],
};
const MB530P: Tempat = Tempat {
    foto: [-155.8, -49.2, 1180.8, 664.2], pudar: 90.,
    cpu: (tengah(355.5, 119.), angka_besar(64., -2.), 75.), cpu_ket: di(288., 56.), gpu: di(176., 346.), gpu_ket: di(252., 362.), kanan: 590.,
    lubang: [(92., 199.), (92., 299.)], kosong: (106., 299.),
    kecil: [-50., -127.5, 720., 405.], kabel_kecil: [24., 85.],
};

pub const TINGGI: f64 = 410.;
/// Tinggi kepala yang menyusut waktu halamannya digulir.
pub const TINGGI_KECIL: f64 = 124.;

/// Gambar PC di atas halaman, dan versi pendeknya yang muncul waktu digulir.
pub struct Kasus {
    pub papan: Papan,
    pub kecil: Papan,
    pub lubang: [(f64, f64); 2],
    pub ganti: Button,
    foto: [Foto; 2],
    t: &'static Tempat,
    cpu: Tulisan,
    cpu_ket: Tulisan,
    gpu: Tulisan,
    gpu_ket: Tulisan,
    memori: [[Tulisan; 3]; 2],
    kosong: gtk::DrawingArea,
    kabel: Lukisan<bool>,
    ringkas: Kotak,
}

/// Potongan foto sampai tepi kanan gambarnya, yang memudar di jendela yang lebih lebar.
fn pasang_foto(papan: &Papan, lok: &Lokasi, pc: Pc, utuh: [f64; 4], pudar: f64, tinggi: f64) -> Foto {
    let atas = utuh[1].max(0.);
    let (w, h) = (utuh[0] + utuh[2], (utuh[1] + utuh[3]).min(tinggi) - atas);
    let f = Foto::baru(lok, pc, potongan(utuh, [0., atas, w, h]), w as usize, h as usize);
    papan.taruh(&f.gambar, kotak(0., atas, w.floor(), h.floor()));
    papan.taruh(&Kotak::builder().css_classes(["tutup-kiri"]).build(), kotak(0., 0., pudar, tinggi));
    papan.taruh(&Kotak::builder().css_classes(["tutup-kanan"]).build(), kotak(w.floor() - 90., 0., 90., tinggi));
    f
}

impl Kasus {
    pub fn baru(lok: &Lokasi, pc: Pc) -> Self {
        let t = if pc == Pc::Ai { &AI } else { &MB530P };
        let papan = Papan::lentur(836., TINGGI);
        let besar = pasang_foto(&papan, lok, pc, t.foto, t.pudar, TINGGI);
        let cpu = papan.tulis(t.cpu.0, t.cpu.1, "");
        let cpu_ket = papan.tulis(t.cpu_ket, biasa(17., TERANG), "");
        let gpu = papan.tulis(t.gpu, angka_besar(34., 0.), "");
        let gpu_ket = papan.tulis(t.gpu_ket, biasa(17., TERANG), "");
        let memori = [(60., "Game RAM"), (190., "VRAM")].map(|(y, nama)| [
            papan.tulis(di(t.kanan, y), angka_besar(34., 0.), ""),
            papan.tulis(di(t.kanan + 2., y + 40.), biasa(15., TERANG), nama),
            papan.tulis(di(t.kanan + 2., y + 60.), biasa(15., LAMA), ""),
        ]);
        let kosong = garis::colokan(36, KUNING, 3., [6., 5.]);
        papan.taruh(&kosong, di(t.kosong.0 - 18., t.kosong.1 - 18.));
        let ganti = tombol_teks("Change PC", 17., || ());
        ganti.add_css_class("pekat");
        papan.taruh(&ganti, Letak { w: 130., h: 44., ..dari_kanan(20., 350.) });

        let kecil = Papan::lentur(836., TINGGI_KECIL);
        kecil.akar.add_css_class("dasar");
        let foto = pasang_foto(&kecil, lok, pc, t.kecil, 95., TINGGI_KECIL);
        kecil.taruh(&Kotak::builder().css_classes(["alas-teks"]).build(), sampai(200., 0., 0., TINGGI_KECIL));
        let kabel = Lukisan::baru(100, TINGGI_KECIL as i32, false, move |cr, w, _, dua| {
            for (y, warna) in t.kabel_kecil.into_iter().zip([TERANG, LAMA]).take(if *dua { 2 } else { 1 }) {
                garis::kabel_sesi(cr, warna, || { cr.move_to(0., y); cr.line_to(w, y); })?;
            }
            Ok(())
        });
        kecil.taruh(&kabel.area, di(0., 0.));
        let ringkas = Kotak::builder().spacing(21).valign(Align::Center).build();
        kecil.taruh(&ringkas, sampai(226., 0., 20., TINGGI_KECIL));
        Self { papan, kecil, lubang: t.lubang, ganti, foto: [besar, foto], t, cpu, cpu_ket, gpu, gpu_ket, memori, kosong, kabel, ringkas }
    }

    /// `menarik`: sesi lain sedang ditarik, jadi angka pembandingnya belum ada.
    pub fn perbarui(&self, s: &Sesi, b: Option<&Sesi>, menarik: bool) {
        let (r, q) = (&s.ringkas, b.filter(|_| !menarik).map(|b| &b.ringkas));
        self.foto.iter().for_each(|f| f.atur(puncak(r), Look::All));
        let dulu = |x: Option<f64>| x.map_or(String::new(), |x| format!(", was {x:.0}°"));
        let suhu = |besar: &Tulisan, ket: &Tulisan, x: Option<f64>, nama: &str, y: Option<f64>| {
            besar.isi(&x.map_or(String::new(), |x| format!("{x:.0}°")));
            ket.isi(&x.map_or(String::new(), |_| nama.to_string() + &dulu(y)));
        };
        suhu(&self.cpu, &self.cpu_ket, r.cpu_maks, "CPU peak", q.and_then(|q| q.cpu_maks));
        self.cpu.warna(if r.cpu_maks.is_some_and(|c| c >= self.t.cpu.2) { GELAP } else { TERANG });
        suhu(&self.gpu, &self.gpu_ket, r.hotspot_maks, "GPU peak", q.and_then(|q| q.hotspot_maks));
        if r.cpu_maks.is_none() && r.hotspot_maks.is_none() {
            self.gpu_ket.isi("Temperatures not recorded");
        }
        for x in [self.gpu.label.upcast_ref::<gtk::Widget>(), self.gpu_ket.label.upcast_ref(), self.ganti.upcast_ref()] {
            x.set_opacity(if menarik { 0. } else { 1. });
        }
        for (t, f) in self.memori.iter().zip([|r: &Ringkas| r.ram_maks, |r: &Ringkas| r.vram_maks]) {
            let (x, y) = (f(r), q.and_then(f));
            t[0].isi(&x.map_or(String::new(), gb));
            t[1].label.set_visible(x.is_some());
            t[2].isi(&y.filter(|_| x.is_some()).map_or(String::new(), |y| format!("was {}", gb(y))));
        }
        self.kosong.set_visible(menarik);
        self.kabel.isi(b.is_some());
        while let Some(w) = self.ringkas.first_child() {
            self.ringkas.remove(&w);
        }
        let judul = putusan(s, b);
        let besar = matches!(judul.hasil, Hasil::Baik | Hasil::Buruk);
        self.ringkas.set_orientation(if besar { Orientation::Horizontal } else { Orientation::Vertical });
        self.ringkas.set_spacing(if besar { 21 } else { 4 });
        self.ringkas.append(&Tulisan::baru(if besar { angka_besar(44., -1.) } else { angka_besar(28., 0.) }, judul.judul).label);
        self.ringkas.append(&Tulisan::baru(biasa(17., TERANG).baris(1.35), &dua_baris(s, b)).label);
    }
}

/// "Median 28.6 fps, up from 25.9 on 22 Dec 21:05", lalu waktu patahnya atau 5% terendahnya.
fn dua_baris(s: &Sesi, b: Option<&Sesi>) -> String {
    let banding = |x: f64, y: Option<f64>, f: fn(f64) -> String| y.map_or(String::new(), |y| {
        let arah = if f(x) == f(y) { "same as" } else if x > y { "up from" } else { "down from" };
        format!(", {arah} {}", f(y))
    });
    let (r, q) = (&s.ringkas, b.map(|b| &b.ringkas));
    let satu: fn(f64) -> String = |x| angka(x, 1);
    let atas = r.fps.map(|x| format!("Median {} fps{}{}", satu(x), banding(x, q.and_then(|q| q.fps), satu), b.filter(|b| b.ringkas.fps.is_some()).map_or(String::new(), |b| format!(" on {}", tanggal(b.mulai)))));
    let bawah = match (r.patah, r.fps_rendah) {
        (Some(x), _) if q.is_none_or(|q| q.patah.is_some()) => Some(format!("Hitching {} of the time{}", persen(x), banding(x, q.and_then(|q| q.patah), persen))),
        (_, Some(x)) => Some(format!("Lowest 5% at {} fps{}", satu(x), banding(x, q.and_then(|q| q.fps_rendah), satu))),
        _ => None,
    };
    atas.into_iter().chain(bawah).collect::<Vec<_>>().join("\n")
}

/// Putusan, atau perkenalan sesi yang sedang ditarik.
pub fn kepala_putusan(s: &Sesi, b: Option<&Sesi>, ditarik: Option<&Sesi>, patokan: bool) -> Kotak {
    let (judul, kalimat, besar) = if let Some(t) = ditarik {
        let preset = t.setting.get("Preset").map_or(String::new(), |v| format!(", played on the {} preset", nilai("Preset", v)));
        let patah = t.ringkas.patah.map_or(String::new(), |p| format!(" with {} of it hitching", persen(p)));
        let awal = if patokan { "your baseline" } else { "a session" };
        (t.ringkas.fps.map_or("No fps".into(), |f| angka(f, 1) + " fps"), format!("This is {awal} from {}{preset} for {} minutes{patah}.", hari(t.mulai), angka(t.ringkas.menit, 0)), true)
    } else {
        let q = putusan(s, b);
        (q.judul.to_string(), q.singkat, matches!(q.hasil, Hasil::Baik | Hasil::Buruk))
    };
    let k = if besar { Kotak::builder().spacing(20).height_request(54).build() } else { kolom(4) };
    let j = Tulisan::baru(if besar { angka_besar(54., -1.) } else { angka_besar(34., 0.) }, &judul);
    let a = Tulisan::baru(biasa(17., TERANG).baris(1.4), &kalimat).lipat();
    a.label.set_hexpand(true);
    a.label.set_valign(Align::Center);
    k.append(&j.label);
    k.append(&a.label);
    k
}

type Hitung = (&'static str, fn(&Ringkas) -> Option<f64>, f64);
const HITUNG: [Hitung; 3] = [("Median", |r| r.fps, 6.), ("Lowest 5%", |r| r.fps_rendah, 6.), ("On screen", |r| r.layar, 4.)];

/// Jumlah garis sama dengan frame yang tampil dalam satu detik.
pub fn frame_sedetik(s: &Sesi, b: Option<&Sesi>) -> Papan {
    let ada: Vec<_> = HITUNG.iter().filter_map(|(n, f, t)| Some((n, f(&s.ringkas)?, b.and_then(|b| f(&b.ringkas)), *t))).collect();
    let p = Papan::lentur(792., 36. + 46. * ada.len() as f64 - 14.);
    p.tulis(di(0., 0.), tebal(17., TERANG), "Frames shown in one second");
    if let Some(b) = b {
        p.tulis(dari_kanan(0., 0.), biasa(15., LAMA), &format!("Teal is {}", tanggal(b.mulai)));
    }
    for (i, (nama, ini, dulu, tebal_garis)) in ada.into_iter().enumerate() {
        let y = 36. + 46. * i as f64;
        p.tulis(di(0., y + 6.5), biasa(15., TERANG), nama);
        p.taruh(&isi::frame(530, 13, ini, TERANG, tebal_garis), sampai(94., y, 168., 13.));
        p.tulis(dari_kanan(86., y + 4.), angka_besar(24., 0.), &angka(ini, 1));
        if let Some(d) = dulu {
            p.taruh(&isi::frame(530, 13, d, LAMA_ISI, tebal_garis), sampai(94., y + 17., 168., 13.));
            p.tulis(dari_kanan(28., y + 5.), biasa(17., LAMA), &angka(d, 1));
        }
    }
    p
}

fn judul(s: &str) -> gtk::Label {
    Tulisan::baru(tebal(17., TERANG), s).label
}

fn dua(kiri: &Kotak, kanan: &Kotak) -> Kotak {
    let k = Kotak::builder().spacing(28).homogeneous(true).build();
    k.append(kiri);
    k.append(kanan);
    k
}

/// Grafik, kejadian, setting, rasa, catatan, dan patokan.
/// `rasa` dipanggil setelah rasa main berubah, `patokan` setelah patokannya dipilih.
pub fn rincian(lok: &Rc<Lokasi>, p: &Pengguna, s: &Sesi, b: Option<&Sesi>, rasa: impl Fn() + Clone + 'static, patokan: impl Fn(bool) + 'static) -> (Kotak, CheckButton) {
    let k = kolom(16);
    let (kiri, kanan) = (kolom(8), kolom(8));
    kiri.append(&judul("Real fps, minute by minute"));
    kiri.append(&isi::grafik_fps(s, b, 382., 124., 15.).akar);
    kanan.append(&judul("Longest gap, minute by minute"));
    if let Some(g) = isi::grafik_jeda(s, b, 382., 124., 15.) {
        kanan.append(&g.akar);
    } else {
        kanan.append(&Tulisan::baru(biasa(15., REDUP), "Frame gaps were not recorded in this session.").label);
    }
    k.append(&dua(&kiri, &kanan));

    let (kiri, kanan) = (kolom(7), kolom(7));
    kiri.append(&judul("What happened"));
    for (teks, kapan, warna) in isi::yang_terjadi(s, usize::MAX, true) {
        let baris = Kotak::builder().spacing(10).build();
        let t = Tulisan::baru(biasa(15., warna), &teks).lipat();
        t.label.set_hexpand(true);
        baris.append(&t.label);
        baris.append(&Tulisan::baru(biasa(15., REDUP), &kapan).label);
        kiri.append(&baris);
    }
    let (nama, daftar) = isi::setting(s, b, usize::MAX);
    kanan.append(&judul(&nama));
    kanan.append(&isi::daftar_setting(&daftar, 382., 110., 15., 7));
    let semua: Vec<_> = s.setting.iter().map(|(k, v)| (catatan_gta::terjemah::setting(k).to_string(), nilai(k, v))).collect();
    let laci = Revealer::builder().child(&isi::daftar_setting(&semua, 382., 110., 15., 7)).build();
    let (tutup, buka) = (ikon("chevron-right", 22), ikon("chevron-down", 22));
    buka.set_visible(false);
    let label = Kotak::builder().spacing(6).build();
    label.append(&tutup);
    label.append(&buka);
    label.append(&Tulisan::baru(biasa(15., TERANG), "All settings for this session").label);
    let tombol = gtk::ToggleButton::builder().child(&label).css_classes(["tombol", "biasa", "laci"]).halign(Align::Start).build();
    let l = laci.clone();
    tombol.connect_toggled(move |t| {
        l.set_reveal_child(t.is_active());
        tutup.set_visible(!t.is_active());
        buka.set_visible(t.is_active());
    });
    kanan.append(&tombol);
    kanan.append(&laci);
    k.append(&dua(&kiri, &kanan));

    let bawah = kolom(10);
    bawah.add_css_class("bagian");
    bawah.append(&judul("How did it feel?"));
    bawah.append(&isi::rasa(lok, &s.id, 17., "tepi-16", 5, 8, rasa));
    let nama = Tulisan::baru(biasa(15., TERANG), "Note").label;
    bawah.append(&nama);
    let catatan = Entry::builder().text(p.catatan.get(&s.id).map_or("", |c| c.teks.as_str())).max_length(200).css_classes(["catatan"]).build();
    catatan.update_relation(&[gtk::accessible::Relation::LabelledBy(&[nama.upcast_ref()])]);
    let (l, id) = (lok.clone(), s.id.clone());
    catatan.connect_changed(move |e| { catatan_gta::simpanan::ubah_pengguna(&l, |p| p.catatan.entry(id.clone()).or_default().teks = e.text().to_string()); });
    bawah.append(&catatan);
    let aktif = p.patokan.as_ref() == Some(&s.id);
    let c = centang("Use as baseline, so other sessions are compared with this one", aktif);
    // Sesi pendek tidak bisa jadi pembanding.
    c.set_visible(aktif || s.ringkas.menit >= MIN_MENIT);
    c.connect_toggled(move |c| patokan(c.is_active()));
    bawah.append(&c);
    k.append(&bawah);
    (k, c)
}
