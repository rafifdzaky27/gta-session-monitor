//! Strip di pinggir layar: isi yang sama dengan layar penuh, disusun ke bawah.
//! Semua tempat memakai koordinat 420x1080 dari desain.

use crate::{foto::{self, Foto, potongan}, garis::{self, Lukisan, Riwayat, Tanda}, gaya::*, monitor::{Aksi, gabung, derajat, lama, pesan_untuk}, papan::*};
use catatan_gta::{banding::{angka, tanggal}, dasar::Lokasi, heat::{Look, Pc, Temps}, keadaan::Tampil, model::*, panas::Termal, petunjuk::{CPU_BATAS, HOTSPOT, gb}, tempat::{Tempat, susun}};
use gtk::{Align, Box as Kotak, Orientation, prelude::*};
use std::cell::{Cell, RefCell};

pub const LEBAR: f64 = 420.0;
pub const TINGGI: f64 = 1080.0;

/// Bingkai tiap potongan: GPU, CPU, RAM, VRAM, SSD game, LAN.
const BINGKAI: [[f64; 4]; 6] = [[0., 284., 420., 112.], [0., 478., 420., 124.], [0., 676., 206., 54.], [214., 676., 206., 54.], [0., 820., 206., 54.], [214., 820., 206., 54.]];
/// Tempat foto utuhnya di balik tiap bingkai.
const UTUH_MB530P: [[f64; 4]; 6] = [[-522., -186.4, 1728., 972.], [-1113., 26.5, 3024., 1701.], [-1139.2, 308., 2304., 1296.], [-962., 4., 2304., 1296.], [-872., 263.2, 2304., 1296.], [-808.4, 181.6, 3456., 1944.]];
const UTUH_AI: [[f64; 4]; 6] = [[-453.6, -287.2, 1728., 972.], [-810.2, -5.4, 2400.5, 1350.3], [-1180.8, 298.4, 2304., 1296.], [-1066., -98.4, 2304., 1296.], [-876.8, 157.6, 2304., 1296.], [-740.8, -53.6, 4032., 2268.]];
const KABEL: &[(f64, f64)] = &[(400., 262.), (0., 262.)];

struct Utama {
    papan: Papan,
    foto: Vec<Foto>,
    fps: Tulisan,
    ket: [Tulisan; 2],
    jeda: [Tulisan; 2],
    selubung: gtk::Box,
    kabel: Lukisan<Vec<Tanda>>,
    gpu: [Tulisan; 3],
    cpu: [Tulisan; 3],
    /// Angka, nama, rincian: RAM, VRAM, SSD game, LAN.
    kecil: [[Tulisan; 3]; 4],
    riwayat: [Lukisan<Riwayat>; 5],
    masalah: Kotak,
    masalah_lalu: RefCell<Option<Vec<(String, String, Warna)>>>,
}

struct Pesan {
    papan: Papan,
    foto: Foto,
    kaca: Option<Papan>,
    suhu: [(Tulisan, Tulisan); 2],
    judul: Tulisan,
    rinci: Tulisan,
    terakhir: Kotak,
    ringkas: Tulisan,
}

pub struct Strip {
    pub papan: Papan,
    pc: Pc,
    termal: Cell<Termal>,
    judul: Tulisan,
    utama: Utama,
    pesan: Pesan,
}

fn utama(lok: &Lokasi, pc: Pc) -> Utama {
    let p = Papan::baru(LEBAR, TINGGI, false);
    let utuh = if pc == Pc::Ai { UTUH_AI } else { UTUH_MB530P };
    let selubung = Kotak::builder().css_classes(["selubung"]).build();
    p.taruh(&selubung, kotak(-14., 255., 426., 40.));
    let foto: Vec<Foto> = BINGKAI.iter().zip(utuh).map(|(b, u)| {
        let f = Foto::baru(lok, pc, potongan(u, *b), b[2] as usize, b[3] as usize);
        p.taruh(&f.gambar, kotak(b[0], b[1], b[2], b[3]));
        f
    }).collect();
    let (kabel, letak) = garis::kabel(KABEL, 7.);
    p.taruh(&kabel.area, letak);
    let r = |x, y, w, h, isian| {
        let g = garis::riwayat(w, h, 2., isian);
        p.taruh(&g.area, di(x, y));
        g
    };
    let riwayat = [r(16., 216., 388, 28, true), r(316., 408., 88, 20, false), r(316., 436., 88, 20, false), r(316., 612., 88, 20, false), r(316., 638., 88, 20, false)];
    let kecil = [(16., 736., 186.), (218., 736., 196.), (16., 880., 186.), (218., 880., 196.)].map(|(x, y, w)| [
        p.tulis(di(x, y), angka_besar(29., 0.), "–").muat(w),
        p.tulis(di(x, y + 34.), biasa(17., TERANG), "").muat(w),
        p.tulis(di(x, y + 55.), biasa(17., REDUP), "").muat(w),
    ]);
    let masalah = Kotak::builder().orientation(Orientation::Vertical).spacing(5).css_classes(["masalah"]).build();
    p.taruh(&masalah, kotak(0., 964., LEBAR, 116.));
    Utama {
        foto, selubung, kabel, kecil, riwayat, masalah, masalah_lalu: RefCell::default(),
        fps: p.tulis(kotak(10., 70., 0., 128.), angka_besar(150., -6.).baris(0.85), "–").muat(190.),
        ket: [p.tulis(di(212., 70.), biasa(17., TERANG), "").muat(200.), p.tulis(di(212., 92.), biasa(17., REDUP), "")],
        jeda: [p.tulis(di(212., 122.), angka_besar(48., 0.), "").muat(196.), p.tulis(di(212., 176.), biasa(17., TERANG), "")],
        gpu: [p.tulis(di(14., 408.), angka_besar(48., 0.), "–").muat(100.), p.tulis(di(124., 404.), tebal(19., TERANG), ""), p.tulis(di(124., 430.), biasa(17., REDUP), "").muat(184.)],
        cpu: [p.tulis(di(if pc == Pc::Ai { 14. } else { 36. }, 492.), angka_besar(104., -2.), "–"), p.tulis(di(16., 608.), tebal(19., TERANG), "").muat(290.), p.tulis(di(16., 634.), biasa(17., REDUP), "").muat(292.)],
        papan: p,
    }
}

fn pesan(lok: &Lokasi, pc: Pc, aksi: &Aksi) -> Pesan {
    let p = Papan::baru(LEBAR, TINGGI, false);
    let ai = pc == Pc::Ai;
    let foto = Foto::baru(lok, pc, potongan([if ai { -637.3 } else { -620. }, 0., 1920., 1080.], [0., 0., LEBAR, TINGGI]), 420, 1080);
    p.taruh(&foto.gambar, kotak(0., 0., LEBAR, TINGGI));
    let kaca = (!ai).then(|| {
        let k = Papan::baru(LEBAR, 728., false);
        k.taruh(&foto::kaca(lok, 820, 790, 0.36, &[("liverpool-photo", [216., 36., 96.4, 128.]), ("captain-photo", [493.7, 36., 112.3, 128.])]), kotak(-200., -20., 820., 790.));
        p.taruh(&k.akar, kotak(0., 48., LEBAR, 728.));
        k
    });
    for (y, h) in [(776., 304.), (0., 48.)] {
        p.taruh(&Kotak::builder().css_classes(["alas"]).build(), kotak(0., y, LEBAR, h));
    }
    let suhu = if ai {
        [(di(50., 250.), 128., -2., di(58., 366.)), (di(20., 664.), 48., 0., di(108., 680.))]
    } else {
        [(di(130., 274.), 102., -2., di(190., 446.)), (di(16., 660.), 60., 0., di(122., 690.))]
    };
    let mut nama = ["CPU", "GPU"].into_iter();
    let suhu = suhu.map(|(a, besar, spasi, b)| (p.tulis(a, angka_besar(besar, spasi), ""), p.tulis(b, tebal(19., TERANG), nama.next().unwrap_or(""))));
    let k = Kotak::builder().orientation(Orientation::Vertical).spacing(12).build();
    let judul = Tulisan::baru(tebal(38., TERANG).baris(1.02), "").lipat();
    let rinci = Tulisan::baru(biasa(19., TERANG).baris(1.35), "").lipat();
    let ringkas = Tulisan::baru(biasa(17., REDUP), "").muat(388.);
    let terakhir = Kotak::builder().orientation(Orientation::Vertical).spacing(12).build();
    let f = aksi.lihat_terakhir.clone();
    let tombol = tombol_utama("See last session", 19., move || f());
    tombol.add_css_class("tepi-20");
    tombol.set_halign(Align::Start);
    terakhir.append(&ringkas.label);
    terakhir.append(&tombol);
    k.append(&judul.label);
    k.append(&rinci.label);
    k.append(&terakhir);
    p.taruh(&k, kotak(16., 796., 388., 0.));
    Pesan { foto, kaca, suhu, judul, rinci, terakhir, ringkas, papan: p }
}

impl Strip {
    pub fn baru(lok: &Lokasi, pc: Pc, aksi: &Aksi) -> Self {
        let papan = Papan::baru(LEBAR, TINGGI, false);
        let (utama, pesan) = (utama(lok, pc), pesan(lok, pc, aksi));
        for p in [&utama.papan, &pesan.papan] {
            p.akar.set_visible(false);
            papan.taruh(&p.akar, di(0., 0.));
        }
        let judul = papan.tulis(di(16., 13.), biasa(17., TERANG), "GTA VI").muat(146.);
        Self { papan, pc, termal: Cell::default(), judul, utama, pesan }
    }

    pub fn perbarui(&self, tampil: Tampil, l: Option<&Live>, pilih: Panas, terakhir: Option<&Sesi>, tutup: &str, gagal: Option<&str>) {
        let main = tampil == Tampil::Main;
        self.utama.papan.akar.set_visible(main);
        self.pesan.papan.akar.set_visible(!main);
        let nol = Ukuran::default();
        let mut termal = self.termal.get();
        let (suhu, rupa) = termal.perbarui(l.map_or(&nol, |l| &l.kini), pilih);
        self.termal.set(termal);
        self.judul.isi(&match l.and_then(|l| Some(l.t - l.mulai?)).filter(|_| main) {
            Some(d) => format!("GTA VI, {}", lama(d)),
            None => "GTA VI".into(),
        });
        match l {
            Some(l) if main => {
                self.utama.foto.iter().for_each(|f| f.atur(suhu, rupa));
                self.isi_utama(l, pilih, termal);
            }
            _ => {
                let p = &self.pesan;
                let berhenti = tampil == Tampil::Berhenti;
                if berhenti { p.foto.atur(Temps::COLD, Look::Off) } else { p.foto.atur(suhu, rupa) }
                if berhenti { p.foto.gambar.add_css_class("pudar") } else { p.foto.gambar.remove_css_class("pudar") }
                if let Some(k) = &p.kaca {
                    k.akar.set_visible(tampil == Tampil::TidakJalan);
                }
                let (judul, rinci) = pesan_untuk(tampil, l, tutup, gagal);
                p.judul.tulis(&judul, if berhenti { MERAH } else { TERANG });
                p.rinci.isi(&rinci);
                let diam = matches!(tampil, Tampil::Mulai | Tampil::TidakJalan);
                for ((t, nama), c) in p.suhu.iter().zip([l.map_or(0., |l| l.kini.cpu_c), l.map_or(0., |l| l.kini.hotspot_c)]) {
                    t.isi(&if diam && c > 0. { format!("{c:.0}°") } else { String::new() });
                    nama.label.set_visible(diam && c > 0.);
                }
                let sesi = terakhir.filter(|_| tampil == Tampil::TidakJalan);
                p.terakhir.set_visible(sesi.is_some());
                if let Some(s) = sesi {
                    p.ringkas.isi(&format!("Last session: {}, {} min{}", tanggal(s.mulai), angka(s.ringkas.menit, 0), s.ringkas.fps.map_or(String::new(), |f| format!(", {} fps", angka(f, 1)))));
                }
            }
        }
    }

    fn isi_utama(&self, l: &Live, pilih: Panas, termal: Termal) {
        let (u, k) = (&self.utama, &l.kini);
        let c = |c: f64| if c > 0. { format!("{c:.0}°") } else { "–".into() };
        u.fps.isi(&if k.menu { "Menu".into() } else { k.fps.map_or("–".into(), |f| angka(f, 0)) });
        u.ket[0].isi(if k.menu { "" } else { "real fps" });
        u.ket[1].isi(&k.layar.map_or(String::new(), |f| format!("{} on screen", angka(f, 0))));
        let (jeda, kali) = (l.jendela.iter().copied().fold(0., f64::max), l.jendela.iter().filter(|j| **j > garis::PATAH).count());
        let ada = !l.jendela.is_empty();
        u.jeda[0].tulis(&if ada { format!("{} ms", angka(jeda, 0)) } else { String::new() }, if kali > 0 { MERAH } else { TERANG });
        u.jeda[1].isi(&if ada { garis::hitch(kali) + " in 5 min" } else { String::new() });
        u.kabel.isi(garis::tanda_live(&l.jendela));
        let foto = matches!(pilih, Panas::Auto | Panas::Mati);
        if foto { u.selubung.add_css_class("netral") } else { u.selubung.remove_css_class("netral") }

        u.gpu[0].isi(&c(k.hotspot_c));
        u.gpu[1].isi(&format!("GPU {:.0}% busy", k.gpu_persen));
        u.gpu[2].isi(&format!("{} MHz, {:.0} W", angka(k.gpu_mhz, 0), k.gpu_w));
        u.cpu[0].tulis(&c(k.cpu_c), if termal.cpu_gelap(pilih, k.cpu_c, if self.pc == Pc::Ai { 90. } else { 75. }) { GELAP } else { TERANG });
        let soal = susun(&l.masalah);
        let beban = k.cpu_persen.map(|p| format!("{p:.0}%"));
        let ghz = format!("{:.2} GHz", k.cpu_mhz / 1000.);
        let kipas = (k.kipas > 0.).then(|| format!("{} RPM", angka(k.kipas, 0)));
        match soal.iter().find(|s| s.tempat == Tempat::Cpu && s.aktif) {
            Some(s) => {
                u.cpu[1].tulis(&s.judul(false), warna_masalah(s.tingkat));
                u.cpu[2].isi(&gabung([beban.map(|b| b + " load"), Some(ghz), kipas]));
            }
            None => {
                u.cpu[1].tulis(&beban.map_or("CPU".into(), |b| format!("CPU {b} busy")), TERANG);
                u.cpu[2].isi(&gabung([Some(ghz), Some(kipas.map_or("fan off".into(), |k| format!("fan {k}")))]));
            }
        }
        let keping = k.ram_c.iter().filter_map(|c| derajat(*c)).collect::<Vec<_>>().join(" and ");
        let laju = |d: &Disk| format!("{} MB/s", angka(d.baca + d.tulis, 0));
        let sisa = |d: &Disk| d.sisa_gb.map(|x| format!("{} GB free", angka(x, 0)));
        let (game, lain) = (k.disk.first(), k.disk.get(1));
        let isi = [
            [gb(k.ram_total_mb - k.ram_bebas_mb), gabung([Some("RAM".into()), Some(keping).filter(|s| !s.is_empty())]), format!("Game {}", gb(k.ram_game_mb))],
            [gb(k.vram_mb), "VRAM".into(), format!("{:.0}% of {}", 100. * k.vram_mb / k.vram_total_mb.max(1.), gb(k.vram_total_mb))],
            [game.map_or("–".into(), |d| gabung([Some(laju(d)), d.suhu.and_then(derajat)])), gabung([Some("GTA SSD".into()), game.and_then(sisa)]), lain.map_or(String::new(), |d| gabung([Some(d.nama.replace(" SSD", "")), sisa(d)]))],
            [format!("{} Mbps", angka(k.lan.turun, 0)), gabung([Some("LAN".into()), derajat(k.lan.suhu)]), if k.lan.aktif { "Connected".into() } else { "Disconnected".into() }],
        ];
        for (t, s) in u.kecil.iter().zip(&isi) {
            t.iter().zip(s).for_each(|(t, s)| t.isi(s));
        }
        u.kecil[3][2].warna(if k.lan.aktif { REDUP } else { MERAH });

        let puncak = l.jejak.iter().filter_map(|j| j[0]).fold(40., f64::max);
        let rentang = [(0, (10., (puncak / 10.).ceil() * 10.), None), (5, (0., 102.), None), (3, (60., 110.), Some(HOTSPOT)), (4, (0., 100.), None), (2, (60., 100.), Some(CPU_BATAS))];
        for (g, (kolom, rentang, batas)) in u.riwayat.iter().zip(rentang) {
            g.isi(Riwayat { nilai: l.jejak.iter().map(|j| j[kolom]).collect(), rentang, batas });
        }

        let daftar: Vec<_> = soal.iter().take(4).map(|s| (s.nama(), s.kapan(" to "), warna_masalah(s.tingkat))).collect();
        if u.masalah_lalu.borrow().as_ref() == Some(&daftar) {
            return;
        }
        while let Some(w) = u.masalah.first_child() {
            u.masalah.remove(&w);
        }
        if daftar.is_empty() {
            u.masalah.remove_css_class("ada");
            u.masalah.append(&Tulisan::baru(tebal(19., TERANG), "No problems so far").label);
            u.masalah.append(&Tulisan::baru(biasa(17., REDUP).baris(1.3), "Anything that goes wrong is listed here with its time.").lipat().label);
        } else {
            u.masalah.add_css_class("ada");
        }
        for (nama, kapan, warna) in &daftar {
            u.masalah.append(&baris(nama, *warna, kapan, TERANG));
        }
        *u.masalah_lalu.borrow_mut() = Some(daftar);
    }
}

/// Satu baris: apa yang terjadi di kiri, kapan di kanan.
pub fn baris(nama: &str, warna: Warna, kapan: &str, warna_kapan: Warna) -> Kotak {
    let b = Kotak::builder().spacing(10).build();
    let (n, k) = (Tulisan::baru(biasa(17., warna), nama), Tulisan::baru(biasa(17., warna_kapan), kapan).kanan());
    n.label.set_hexpand(true);
    n.label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    b.append(&n.label);
    b.append(&k.label);
    b
}

