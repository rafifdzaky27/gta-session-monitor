//! Layar penuh: PC-nya sendiri, dan tiap angka serta masalah menempel di komponennya.
//! Semua tempat memakai koordinat 1920x1080 dari desain.

use crate::{foto::{self, Foto}, garis::{self, Lukisan, Riwayat, Tanda}, gaya::*, papan::*};
use catatan_gta::{banding::{angka, persen, tanggal}, dasar::{Lokasi, jam}, heat::{FULL, Look, Pc, Temps}, keadaan::Tampil, model::*, panas::Termal, petunjuk::{CPU_BATAS, HOTSPOT, gb}, tempat::{Soal, Tempat, susun}};
use gtk::{Align, Box as Kotak, DrawingArea, Orientation, Picture, ToggleButton, gdk, glib, prelude::*};
use std::{cell::{Cell, RefCell}, rc::Rc};

/// Yang berbeda antara dua gambar PC.
struct Tata {
    cpu: (Letak, Gaya, f64),
    cpu_diam: (Letak, Gaya),
    /// Mulai suhu ini angka CPU ditulis gelap di atas warna panas.
    cpu_gelap: f64,
    cpu_judul: Letak,
    cpu_rinci: Letak,
    gpu: (Letak, f64, i32, f64),
    gpu_diam: Letak,
    gpu_judul: Letak,
    gpu_rinci: Letak,
    ram: (f64, f64),
    ssd: (f64, f64),
    vram: (f64, f64),
    disk: Letak,
    disk_masalah: Letak,
    lebar_kolom: f64,
    atas: f64,
    lan: (f64, f64),
    jeda: (Letak, f64, f64),
    jeda_ket: Letak,
    fps: (Letak, Gaya, f64),
    fps_ket: (Letak, f64),
    garis: [&'static [(f64, f64)]; 3],
    garis_usb: &'static [(f64, f64)],
    garis_lan: &'static [(f64, f64)],
    pub kabel: &'static [(f64, f64)],
}

pub const KABEL_AI: &[(f64, f64)] = &[(362., 692.), (323., 691.), (284., 692.), (246., 696.), (168., 726.), (134., 746.), (104., 770.), (76., 797.), (53., 828.), (36., 862.), (18., 896.), (2., 922.)];
pub const KABEL_MB530P: &[(f64, f64)] = &[(413., 567.), (376., 574.), (343., 590.), (314., 613.), (288., 641.), (265., 670.), (244., 702.), (227., 735.), (208., 768.), (186., 798.), (161., 826.), (134., 852.), (104., 874.), (72., 893.), (38., 911.), (8., 925.)];

const MB530P: Tata = Tata {
    cpu: (tengah(831., 274.), angka_besar(102., -3.), 196.),
    cpu_diam: (tengah(835., 274.), angka_besar(102., -2.)),
    cpu_gelap: 75.,
    cpu_judul: di(690., 154.),
    cpu_rinci: di(690., 186.),
    gpu: (di(523., 648.), 92., 32, 362.),
    gpu_diam: di(523., 648.),
    gpu_judul: di(900., 652.),
    gpu_rinci: di(900., 692.),
    ram: (1196., 150.),
    ssd: (1196., 346.),
    vram: (1196., 520.),
    disk: di(1196., 672.),
    disk_masalah: kotak(1196., 724., 236., 0.),
    lebar_kolom: 236.,
    atas: 122.,
    lan: (222., 240.),
    jeda: (di(1010., 828.), 60., 300.),
    jeda_ket: di(1012., 900.),
    fps: (kotak(528., 804., 0., 156.), angka_besar(184., -7.).baris(0.85), 262.),
    fps_ket: (di(800., 838.), 26.),
    garis: [&[(1025., 262.), (1130., 262.), (1184., 200.)], &[(901., 487.), (1090., 487.), (1184., 386.)], &[(1147., 556.), (1184., 556.)]],
    garis_usb: &[(590., 338.), (450., 338.), (380., 142.), (340., 142.)],
    garis_lan: &[(612., 375.), (430., 375.), (350., 252.), (226., 252.)],
    kabel: KABEL_MB530P,
};

const AI: Tata = Tata {
    cpu: (tengah(806., 246.), angka_besar(190., -4.), 330.),
    cpu_diam: (tengah(840., 250.), angka_besar(170., -2.)),
    cpu_gelap: 90.,
    cpu_judul: di(648., 62.),
    cpu_rinci: di(648., 104.),
    gpu: (di(462., 792.), 104., 26, 404.),
    gpu_diam: di(462., 784.),
    gpu_judul: di(880., 794.),
    gpu_rinci: di(880., 832.),
    ram: (1296., 150.),
    ssd: (1296., 340.),
    vram: (1310., 520.),
    disk: di(1236., 1000.),
    disk_masalah: di(1236., 1030.),
    lebar_kolom: 226.,
    atas: 158.,
    lan: (262., 284.),
    jeda: (di(176., 574.), 50., 186.),
    jeda_ket: di(178., 632.),
    fps: (kotak(84., 800., 0., 189.), angka_besar(222., -6.).baris(0.85), 280.),
    fps_ket: (di(92., 1000.), 23.),
    garis: [&[(1105., 190.), (1284., 190.)], &[(908., 575.), (1130., 575.), (1284., 380.)], &[(1290., 690.), (1302., 690.), (1302., 560.)]],
    garis_usb: &[(494., 388.), (420., 388.), (360., 204.), (334., 204.)],
    garis_lan: &[],
    kabel: KABEL_AI,
};

/// Angka, nama, rincian, dan masalah di satu tempat.
struct Kolom {
    nilai: Tulisan,
    rinci: Tulisan,
    masalah: Tulisan,
}

impl Kolom {
    fn baru(p: &Papan, (x, y): (f64, f64), nama: &str, lebar: f64) -> Self {
        let rinci = Tulisan::baru(biasa(21., REDUP).baris(1.2), "");
        let masalah = Tulisan::baru(tebal(21., KUNING).baris(1.2), "").lipat();
        // Masalah tepat di bawah rincian, yang tingginya satu atau dua baris.
        let k = Kotak::builder().orientation(Orientation::Vertical).spacing(2).build();
        k.append(&rinci.label);
        k.append(&masalah.label);
        let nilai = p.tulis(di(x, y), angka_besar(50., 0.), "–").muat(lebar);
        p.tulis(di(x, y + 56.), tebal(26., TERANG), nama);
        p.taruh(&k, kotak(x, y + 86., lebar, 0.));
        Self { nilai, rinci, masalah }
    }

    fn tulis(&self, nilai: &str, rinci: &str, redup: Warna, soal: Option<&Soal>) {
        self.nilai.isi(nilai);
        self.rinci.tulis(rinci, redup);
        menempel(&self.masalah, soal);
    }
}

fn menempel(t: &Tulisan, soal: Option<&Soal>) {
    t.label.set_visible(soal.is_some());
    if let Some(s) = soal {
        t.tulis(&s.judul(true), warna_masalah(s.tingkat));
    }
}

struct Utama {
    papan: Papan,
    cpu: Tulisan,
    cpu_judul: Tulisan,
    cpu_rinci: Tulisan,
    gpu: [Tulisan; 2],
    gpu_judul: Tulisan,
    gpu_rinci: Tulisan,
    ram: Kolom,
    ssd: Kolom,
    vram: Kolom,
    disk: Tulisan,
    disk_masalah: Tulisan,
    atas: [Tulisan; 2],
    garis_usb: DrawingArea,
    garis_lan: Option<DrawingArea>,
    lan: [Tulisan; 3],
    kabel: Lukisan<Vec<Tanda>>,
    jeda: [Tulisan; 2],
    fps: Tulisan,
    fps_ket: Tulisan,
    layar: Option<Tulisan>,
    riwayat: Vec<(Tulisan, Lukisan<Riwayat>)>,
}

/// Kolom kanan bawah: pilihan tampilan panas dan skala warnanya.
struct Panel {
    papan: Papan,
    pilihan: [(Panas, ToggleButton); 4],
    bantu: Tulisan,
    skala: [Papan; 2],
    kabel: Tulisan,
}

struct Pesan {
    papan: Papan,
    kotak: Kotak,
    judul: Tulisan,
    rinci: Tulisan,
    cpu: Tulisan,
    gpu: Tulisan,
    /// Ringkasan sesi terakhir, dan nilainya.
    terakhir: gtk::Widget,
    nilai: Vec<Tulisan>,
}

pub struct Monitor {
    pub papan: Papan,
    pc: Pc,
    t: &'static Tata,
    foto: Foto,
    kaca: Option<Picture>,
    kaca_x: Rc<Cell<f64>>,
    gerak: RefCell<Option<gtk::TickCallbackId>>,
    termal: Cell<Termal>,
    lama: Tulisan,
    utama: Utama,
    panel: Panel,
    pesan: Pesan,
    tadi: Cell<Option<Tampil>>,
}

/// Yang dilakukan layar kedua waktu tombol di halaman ini ditekan.
pub struct Aksi {
    pub panas: Rc<dyn Fn(Panas)>,
    pub lihat_terakhir: Rc<dyn Fn()>,
}

pub fn gabung(v: impl IntoIterator<Item = Option<String>>) -> String {
    v.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// Suhu dari sensor yang ada saja.
pub fn derajat(c: f64) -> Option<String> {
    (c > 0.0).then(|| format!("{c:.0} °C"))
}

fn kipas(rpm: f64) -> String {
    if rpm > 0.0 { format!("fan {} RPM", angka(rpm, 0)) } else { "fan off".into() }
}

/// Judul dan penjelasan untuk layar yang tidak menampilkan angka main.
pub fn pesan_untuk(tampil: Tampil, l: Option<&Live>, tutup: &str, gagal: Option<&str>) -> (String, String) {
    let (judul, rinci): (String, String) = match tampil {
        Tampil::Mulai => ("GTA VI is starting".into(), "The first fps reading appears once you are past the loading screen.".into()),
        Tampil::Mengolah => ("Working out the results".into(), format!("GTA VI closed at {tutup}. Your results should be ready in about 5 seconds.")),
        Tampil::Berhenti => {
            let sejak = l.and_then(|l| jiff::Timestamp::from_second(l.t).ok()).map(|t| jam(jiff::tz::TimeZone::system().to_datetime(t)));
            (sejak.map_or("No readings yet".into(), |j| format!("No readings since {j}")), "The recorder may have stopped, which turns off the heat view. The game keeps running normally.".into())
        }
        _ if gagal.is_some() => ("The last session could not be read".into(), gagal.unwrap_or_default().into()),
        _ => ("GTA VI isn't running".into(), "The sensors keep running, so these are resting temperatures.".into()),
    };
    (judul, rinci)
}

pub fn lama(detik: i64) -> String {
    let m = detik / 60;
    if m < 60 { format!("{m} min") } else { format!("{} h {} min", m / 60, m % 60) }
}

fn kapital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |a| a.to_uppercase().chain(c).collect())
}

fn utama(t: &'static Tata, pc: Pc) -> Utama {
    let p = Papan::baru(1920., 1080., false);
    let (kabel, letak) = garis::kabel(t.kabel, 9.);
    p.taruh(&kabel.area, letak);
    let tunjuk = |titik, warna| {
        let (a, l) = garis::penunjuk(titik, warna);
        p.taruh(&a, l);
        a
    };
    t.garis.iter().for_each(|g| { tunjuk(g, TERANG); });
    let garis_usb = tunjuk(t.garis_usb, KUNING);
    let garis_lan = (!t.garis_lan.is_empty()).then(|| tunjuk(t.garis_lan, MERAH));
    let gpu_baris = Kotak::builder().spacing(t.gpu.2).build();
    // Beban bisa tiga angka dan persen, jadi jatahnya lebih lebar dari suhu.
    let gpu = [0.42, 0.58].map(|bagian| Tulisan::baru(angka_besar(t.gpu.1, -2.), "–").muat((t.gpu.3 - f64::from(t.gpu.2)) * bagian));
    gpu.iter().for_each(|g| gpu_baris.append(&g.label));
    p.taruh(&gpu_baris, t.gpu.0);

    let kolom = |x, y| kotak(x, y, 288., 0.);
    p.tulis(kolom(1596., 96.), tebal(26., TERANG), "Last 5 minutes");
    let riwayat = ["Real fps", "CPU temperature", "CPU busy", "GPU hotspot", "GPU busy"].iter().enumerate().map(|(i, nama)| {
        let y = 149. + 115. * i as f64;
        p.tulis(di(1596., y), biasa(21., REDUP), nama);
        let nilai = p.tulis(kolom(1596., y), tebal(21., TERANG), "").kanan();
        let g = garis::riwayat(288, 62, 2.2, true);
        p.taruh(&g.area, di(1596., y + 33.));
        (nilai, g)
    }).collect();
    Utama {
        cpu: p.tulis(t.cpu.0, t.cpu.1, "–").muat(t.cpu.2),
        cpu_judul: p.tulis(t.cpu_judul, tebal(26., TERANG), "CPU").muat(490.),
        cpu_rinci: p.tulis(t.cpu_rinci, biasa(21., TERANG), ""),
        gpu,
        gpu_judul: p.tulis(t.gpu_judul, tebal(26., TERANG), "").muat(if pc == Pc::Ai { 340. } else { 284. }),
        gpu_rinci: p.tulis(t.gpu_rinci, biasa(21., TERANG).baris(1.25), ""),
        ram: Kolom::baru(&p, t.ram, "RAM", t.lebar_kolom),
        ssd: Kolom::baru(&p, t.ssd, "GTA SSD", t.lebar_kolom),
        vram: Kolom::baru(&p, t.vram, "VRAM", t.lebar_kolom),
        disk: p.tulis(t.disk, biasa(21., REDUP).baris(1.2), "").muat(if pc == Pc::Ai { 330. } else { 236. }),
        disk_masalah: p.tulis(t.disk_masalah, tebal(21., KUNING), ""),
        atas: [p.tulis(kotak(40., t.atas, 0., 33.), tebal(26., KUNING), "").muat(296.), p.tulis(di(40., t.atas + 34.), biasa(21., TERANG).baris(1.25), "").muat(290.)],
        garis_usb, garis_lan,
        lan: [
            p.tulis(di(40., t.lan.0), angka_besar(50., 0.), "–").muat(184.),
            p.tulis(di(40., t.lan.0 + 62.), biasa(21., TERANG), ""),
            p.tulis(di(40., t.lan.0 + 94.), tebal(26., MERAH).baris(1.2), "").muat(330.),
        ],
        kabel,
        jeda: [p.tulis(t.jeda.0, angka_besar(t.jeda.1, 0.), "").muat(t.jeda.2), p.tulis(t.jeda_ket, biasa(21., TERANG).baris(1.25), "")],
        fps: p.tulis(t.fps.0, t.fps.1, "–").muat(t.fps.2),
        fps_ket: p.tulis(t.fps_ket.0, tebal(t.fps_ket.1, TERANG), "").muat(if pc == Pc::Ai { 280. } else { 200. }),
        layar: (pc == Pc::Mb530p).then(|| p.tulis(di(802., 878.), biasa(21., REDUP), "")),
        riwayat, papan: p,
    }
}

const PENUH: &[(f64, Warna)] = &[(0., 0x0E2A2D), (0.25, 0x13444A), (0.45, 0x541B13), (0.68, 0xE64D1C), (0.84, 0xFFB854), (1., 0xFFF0C7)];
const PANAS: &[(f64, Warna)] = &[(0., 0xE9601F), (0.55, 0xFFB854), (1., 0xFFF0C7)];

fn panel(aksi: &Aksi) -> Panel {
    let p = Papan::baru(288., 352., false);
    p.tulis(di(0., 0.), tebal(26., TERANG), "Heat view");
    let mut x = 0.;
    let mut ketua: Option<ToggleButton> = None;
    let pilihan = [(Panas::Auto, "Auto", 69.), (Panas::Mati, "Off", 57.), (Panas::Pc, "PC only", 97.), (Panas::Semua, "All", 53.)].map(|(nilai, nama, w)| {
        let b = crate::gaya::pilihan(nama, 19.);
        b.set_group(ketua.as_ref());
        ketua.get_or_insert_with(|| b.clone());
        p.taruh(&b, kotak(x, 42., w, 44.));
        x += w + 4.;
        let f = aksi.panas.clone();
        b.connect_clicked(move |b| if b.is_active() { f(nilai) });
        (nilai, b)
    });
    // Tulisan pertama rata kiri, yang terakhir di skala panas rata kanan, sisanya di tengah garisnya.
    let skala = [(PENUH, vec![(0., "30"), (72., "50"), (144., "70"), (216., "90 °C")]), (PANAS, vec![(0., "85"), (143., "95"), (286., "105 °C")])].map(|(warna, tanda)| {
        let s = Papan::baru(288., 66., false);
        s.taruh(&garis::skala(288, 22, warna), di(0., 0.));
        for (x, teks) in tanda {
            let g = DrawingArea::builder().content_width(2).content_height(10).css_classes(["isi-terang"]).build();
            s.taruh(&g, di(x, 26.));
            let jangkar = if x > 250. { 1. } else { 0. };
            s.tulis(Letak { jangkar, ..di(if x > 250. { 288. } else if x > 0. { x - 10. } else { 0. }, 38.) }, biasa(21., TERANG), teks);
        }
        p.taruh(&s.akar, di(0., 106.));
        s
    });
    Panel {
        pilihan, skala,
        bantu: p.tulis(kotak(0., 98., 288., 0.), biasa(21., TERANG).baris(1.25), "").lipat(),
        kabel: p.tulis(kotak(0., 190., 288., 0.), biasa(21., REDUP).baris(1.25), "Each mark on the display cable is 5 seconds of play. A missing mark had a hitch.").lipat(),
        papan: p,
    }
}

impl Panel {
    fn perbarui(&self, pilih: Panas, t: Termal) {
        for (nilai, b) in &self.pilihan {
            if *nilai == pilih && !b.is_active() {
                b.set_active(true);
            }
        }
        let auto = pilih == Panas::Auto;
        self.bantu.label.set_visible(auto);
        self.bantu.isi(match (t.cpu, t.gpu) {
            (true, true) => "The CPU and GPU are over 85\u{a0}°C, so they show their heat.",
            (true, false) => "The CPU is over 85\u{a0}°C, so it shows its heat.",
            (false, true) => "The GPU is over 85\u{a0}°C, so it shows its heat.",
            _ => "Nothing is over 85\u{a0}°C. Parts that get hotter show their heat.",
        });
        let warna = t.berwarna(pilih);
        self.skala[0].akar.set_visible(warna && !auto);
        self.skala[1].akar.set_visible(warna && auto);
        self.papan.pindah(&self.skala[1].akar, di(0., 164.));
        let y = match (auto, warna) {
            (true, true) => 246.,
            (true, false) => 188.,
            (false, true) => 190.,
            (false, false) => 106.,
        };
        self.papan.pindah(&self.kabel.label, kotak(0., y, 288., 0.));
    }
}

fn pesan(t: &'static Tata, pc: Pc, aksi: &Aksi) -> Pesan {
    let p = Papan::baru(1920., 1080., false);
    let ai = pc == Pc::Ai;
    let kotak_pesan = Kotak::builder().orientation(Orientation::Vertical).spacing(if ai { 18 } else { 12 }).build();
    let judul = Tulisan::baru(tebal(if ai { 60. } else { 52. }, TERANG).baris(1.02), "").lipat();
    let rinci = Tulisan::baru(biasa(if ai { 26. } else { 22. }, TERANG).baris(1.35), "").lipat();
    kotak_pesan.append(&judul.label);
    kotak_pesan.append(&rinci.label);
    p.taruh(&kotak_pesan, kotak(1300., 150., 560., 0.));
    let f = aksi.lihat_terakhir.clone();
    let tombol = tombol_utama("See last session", 21., move || f());
    tombol.add_css_class("tepi-22");
    tombol.set_halign(Align::Start);
    let mut nilai = vec![];
    let terakhir = Kotak::builder().orientation(Orientation::Vertical).spacing(if ai { 18 } else { 14 }).build();
    if ai {
        let s = Tulisan::baru(biasa(21., REDUP).baris(1.3), "").lipat();
        terakhir.append(&s.label);
        nilai.push(s);
        kotak_pesan.append(&terakhir);
    } else {
        terakhir.append(&Tulisan::baru(tebal(26., TERANG), "Last session").label);
        for nama in ["Started", "Played", "Median", "Hitching"] {
            let b = Kotak::builder().css_classes(["garis-atas"]).height_request(37).build();
            let v = Tulisan::baru(tebal(21., TERANG), "").kanan();
            v.label.set_hexpand(true);
            for w in [&Tulisan::baru(biasa(21., REDUP), nama).label, &v.label] {
                w.set_margin_top(9);
                b.append(w);
            }
            terakhir.append(&b);
            nilai.push(v);
        }
        p.taruh(&terakhir, kotak(1596., 104., 288., 0.));
    }
    terakhir.append(&tombol);
    Pesan {
        kotak: kotak_pesan, judul, rinci,
        cpu: p.tulis(t.cpu_diam.0, t.cpu_diam.1, ""),
        gpu: p.tulis(t.gpu_diam, angka_besar(t.gpu.1, -2.), ""),
        terakhir: terakhir.upcast(), nilai, papan: p,
    }
}

impl Monitor {
    pub fn baru(lok: &Lokasi, pc: Pc, aksi: &Aksi) -> Self {
        let t = if pc == Pc::Ai { &AI } else { &MB530P };
        let papan = Papan::baru(1920., 1080., false);
        let foto = Foto::baru(lok, pc, FULL, 1920, 1080);
        papan.taruh(&foto.gambar, kotak(0., 0., 1920., 1080.));
        let kaca = (pc == Pc::Mb530p).then(|| foto::kaca(lok, 1017, 972, 0.42, foto::STIKER));
        if let Some(k) = &kaca {
            papan.taruh(k, kotak(456., 32., 1017., 972.));
        }
        let (utama, panel, pesan) = (utama(t, pc), panel(aksi), pesan(t, pc, aksi));
        utama.papan.taruh(&panel.papan.akar, di(1596., 728.));
        for p in [&utama.papan, &pesan.papan] {
            p.akar.set_visible(false);
            papan.taruh(&p.akar, di(0., 0.));
        }
        papan.tulis(di(40., 24.), tebal(26., TERANG), "GTA VI");
        let lama = papan.tulis(di(40., 58.), biasa(21., REDUP), "");
        Self { papan, pc, t, foto, kaca, kaca_x: Rc::new(Cell::new(456.)), gerak: RefCell::default(), termal: Cell::default(), lama, utama, panel, pesan, tadi: Cell::default() }
    }

    pub fn perbarui(&self, tampil: Tampil, l: Option<&Live>, pilih: Panas, terakhir: Option<&Sesi>, tutup: &str, gagal: Option<&str>) {
        let main = tampil == Tampil::Main;
        self.utama.papan.akar.set_visible(main);
        self.pesan.papan.akar.set_visible(!main);
        let nol = Ukuran::default();
        let k = l.map_or(&nol, |l| &l.kini);
        let mut termal = self.termal.get();
        let (suhu, rupa) = termal.perbarui(k, pilih);
        self.termal.set(termal);
        let berhenti = tampil == Tampil::Berhenti;
        if berhenti { self.foto.atur(Temps::COLD, Look::Off) } else { self.foto.atur(suhu, rupa) }
        if berhenti { self.foto.gambar.add_css_class("pudar") } else { self.foto.gambar.remove_css_class("pudar") }
        self.geser_kaca(tampil);
        self.lama.isi(&match l.and_then(|l| Some(l.t - l.mulai?)).filter(|_| main) {
            Some(d) => format!("{}, PengVIn", lama(d)),
            None => String::new(),
        });
        match l {
            Some(l) if main => {
                self.isi_utama(l, pilih, termal);
                self.panel.perbarui(pilih, termal);
            }
            _ => self.isi_pesan(tampil, l, terakhir, tutup, gagal),
        }
        self.tadi.set(Some(tampil));
    }

    fn isi_pesan(&self, tampil: Tampil, l: Option<&Live>, terakhir: Option<&Sesi>, tutup: &str, gagal: Option<&str>) {
        let (p, ai) = (&self.pesan, self.pc == Pc::Ai);
        let (judul, rinci) = pesan_untuk(tampil, l, tutup, gagal);
        let (besar, letak) = match tampil {
            Tampil::Mulai => (44., kotak(528., 808., 420., 0.)),
            Tampil::TidakJalan => (52., kotak(652., 808., 560., 0.)),
            _ => (56., kotak(528., 808., 860., 0.)),
        };
        if !ai {
            p.papan.pindah(&p.kotak, letak);
            p.judul.besar(besar);
        }
        p.judul.tulis(&judul, if tampil == Tampil::Berhenti { MERAH } else { TERANG });
        p.rinci.isi(&rinci);
        let diam = matches!(tampil, Tampil::Mulai | Tampil::TidakJalan);
        for (t, c) in [(&p.cpu, l.map_or(0., |l| l.kini.cpu_c)), (&p.gpu, l.map_or(0., |l| l.kini.hotspot_c))] {
            t.isi(&if diam && c > 0. { format!("{c:.0}°") } else { String::new() });
        }
        let sesi = terakhir.filter(|_| tampil == Tampil::TidakJalan);
        p.terakhir.set_visible(sesi.is_some());
        if let Some(s) = sesi {
            let fps = s.ringkas.fps.map_or("not recorded".into(), |f| format!("{} fps", angka(f, 1)));
            let (mulai, menit) = (tanggal(s.mulai), format!("{} min", angka(s.ringkas.menit, 0)));
            if ai {
                p.nilai[0].isi(&format!("Last session: {mulai}, {menit}, median {fps}"));
            } else {
                let patah = s.ringkas.patah.map_or("not recorded".into(), persen);
                for (t, s) in p.nilai.iter().zip([mulai, menit, fps, patah]) {
                    t.isi(&s);
                }
            }
        }
    }

    fn isi_utama(&self, l: &Live, pilih: Panas, termal: Termal) {
        let (u, k, t, ai) = (&self.utama, &l.kini, self.t, self.pc == Pc::Ai);
        // Di atas foto biasa, teks redup kurang terbaca.
        let redup = if matches!(pilih, Panas::Auto | Panas::Mati) { TERANG } else { REDUP };
        let soal = susun(&l.masalah);
        let cari = |t: Tempat| soal.iter().find(|s| s.tempat == t);

        let c = |c: f64| if c > 0. { format!("{c:.0}°") } else { "–".into() };
        u.cpu.tulis(&c(k.cpu_c), if termal.cpu_gelap(pilih, k.cpu_c, t.cpu_gelap) { GELAP } else { TERANG });
        match cari(Tempat::Cpu) {
            Some(s) => u.cpu_judul.tulis(&s.judul(false), warna_masalah(s.tingkat)),
            None => u.cpu_judul.tulis("CPU", TERANG),
        }
        u.cpu_rinci.isi(&gabung([k.cpu_persen.map(|p| format!("{p:.0}% load")), Some(format!("{:.2} GHz", k.cpu_mhz / 1000.)), Some(kipas(k.kipas))]));

        u.gpu[0].isi(&c(k.hotspot_c));
        u.gpu[1].isi(&format!("{:.0}%", k.gpu_persen));
        match cari(Tempat::Gpu) {
            Some(s) => u.gpu_judul.tulis(&s.judul(true), warna_masalah(s.tingkat)),
            None => u.gpu_judul.tulis("GPU hotspot and load", TERANG),
        }
        let tenaga = format!("{} MHz, {:.0} W", angka(k.gpu_mhz, 0), k.gpu_w);
        let (edge, memori) = (derajat(k.gpu_c).map(|c| format!("edge {c}")), derajat(k.gpu_mem_c).map(|c| format!("memory {c}")));
        let baris = if ai {
            vec![format!("{tenaga}, {}", kipas(k.gpu_kipas)), kapital(&gabung([edge, memori]))]
        } else {
            vec![tenaga, kapital(&gabung([Some(kipas(k.gpu_kipas)), edge])), kapital(&gabung([memori]))]
        };
        u.gpu_rinci.isi(&baris.into_iter().filter(|b| !b.is_empty()).collect::<Vec<_>>().join("\n"));

        let keping = k.ram_c.iter().filter_map(|c| derajat(*c)).collect::<Vec<_>>().join(" and ");
        u.ram.tulis(&gb(k.ram_total_mb - k.ram_bebas_mb), &[format!("{} by the game", gb(k.ram_game_mb)), keping].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n"), redup, cari(Tempat::Ram));
        u.vram.tulis(&gb(k.vram_mb), &format!("{:.0}% of {}", 100. * k.vram_mb / k.vram_total_mb.max(1.), gb(k.vram_total_mb)), redup, cari(Tempat::Vram));
        let sisa = |d: &Disk| d.sisa_gb.map(|x| format!("{} GB free", angka(x, 0)));
        let laju = |d: &Disk| format!("{} MB/s", angka(d.baca + d.tulis, 0));
        // Disk pertama berisi game.
        let game = k.disk.first();
        u.ssd.tulis(&game.map_or("–".into(), laju), &game.map_or(String::new(), |d| gabung([sisa(d), d.suhu.and_then(derajat)])), redup, cari(Tempat::Ssd));
        u.disk.tulis(&k.disk.get(1).map_or(String::new(), |d| {
            let sambung = if ai { ", " } else { "\n" };
            [Some(format!("{}, {}", d.nama, laju(d))), sisa(d)].into_iter().flatten().collect::<Vec<_>>().join(sambung)
        }), redup);
        menempel(&u.disk_masalah, cari(Tempat::DiskLain));
        // Di MB530P baris ini tepat di bawah VRAM, jadi turun kalau VRAM bermasalah.
        let turun = if !ai && cari(Tempat::Vram).is_some() { 22. } else { 0. };
        for (w, l) in [(&u.disk, t.disk), (&u.disk_masalah, t.disk_masalah)] {
            u.papan.pindah(&w.label, Letak { y: l.y + turun, ..l });
        }

        let atas = cari(Tempat::Atas);
        u.garis_usb.set_visible(atas.is_some_and(|s| s.usb));
        match atas {
            Some(s) => {
                u.atas[0].tulis(&s.nama(), warna_masalah(s.tingkat));
                u.atas[1].tulis(&s.keterangan(), TERANG);
            }
            None if soal.is_empty() => {
                u.atas[0].tulis("No problems so far", TERANG);
                u.atas[1].tulis("Anything that goes wrong is\nlisted here with its time.", REDUP);
            }
            None => u.atas.iter().for_each(|t| t.isi("")),
        }
        let lan = cari(Tempat::Lan);
        let y = if lan.is_some() { t.lan.0 } else { t.lan.1 };
        for (i, w) in u.lan.iter().enumerate() {
            u.papan.pindah(&w.label, di(40., y + [0., if ai { 58. } else { 62. }, if ai { 92. } else { 94. }][i]));
        }
        u.lan[0].isi(&format!("{} Mbps", angka(k.lan.turun, 0)));
        let hidup = if k.lan.aktif { "LAN connected" } else { "LAN disconnected" };
        u.lan[1].tulis(&gabung([Some(hidup.into()), derajat(k.lan.suhu)]), if k.lan.aktif { TERANG } else { MERAH });
        u.lan[2].label.set_visible(lan.is_some());
        if let Some(s) = lan {
            u.lan[2].tulis(&format!("{}\n{}", s.tanpa_lan(), s.kapan("–")), warna_masalah(s.tingkat));
        }
        if let Some(g) = &u.garis_lan {
            g.set_visible(lan.is_some());
        }

        u.kabel.isi(garis::tanda_live(&l.jendela));
        let jeda = l.jendela.iter().copied().fold(0., f64::max);
        let kali = l.jendela.iter().filter(|j| **j > garis::PATAH).count();
        u.jeda[0].tulis(&if l.jendela.is_empty() { String::new() } else { format!("{} ms", angka(jeda, 0)) }, if kali > 0 { MERAH } else { TERANG });
        let hitch = garis::hitch(kali);
        u.jeda[1].isi(&if l.jendela.is_empty() { String::new() } else if ai { format!("{hitch} in 5 min") } else { format!("longest gap, with {hitch}\nin the last 5 minutes") });

        let fps = k.fps.map(|f| angka(f, 0));
        u.fps.isi(&if k.menu { "Menu".into() } else { fps.clone().unwrap_or("–".into()) });
        let layar = k.layar.map(|f| format!("{} on screen", angka(f, 0)));
        let log = soal.iter().find(|s| s.tempat == Tempat::Fps && s.aktif && s.nama() == "No fps readings");
        let nama = if k.menu { None } else { Some("real fps".to_string()) };
        match log {
            Some(s) => u.fps_ket.tulis(&s.judul(false), warna_masalah(s.tingkat)),
            None => u.fps_ket.tulis(&gabung([nama, layar.clone().filter(|_| ai)]), TERANG),
        }
        if let Some(t) = &u.layar {
            t.tulis(&layar.unwrap_or_default(), redup);
        }

        // Batas fps 60 sering lewat sedikit, jangan sampai skalanya loncat.
        let puncak = l.jejak.iter().filter_map(|j| j[0]).fold(60., f64::max);
        let atas = ((puncak - 3.) / 30.).ceil() * 30.;
        let nilai = [
            (0, (0., atas), None, fps.unwrap_or("–".into()), false),
            (2, (60., 100.), Some(CPU_BATAS), derajat(k.cpu_c).unwrap_or("–".into()), k.cpu_c >= CPU_BATAS),
            (4, (0., 100.), None, k.cpu_persen.map_or("–".into(), |p| format!("{p:.0}%")), false),
            (3, (60., 110.), Some(HOTSPOT), derajat(k.hotspot_c).unwrap_or("–".into()), k.hotspot_c >= HOTSPOT),
            (5, (0., 100.), None, format!("{:.0}%", k.gpu_persen), false),
        ];
        for ((teks, g), (kolom, rentang, batas, isi, bahaya)) in u.riwayat.iter().zip(nilai) {
            teks.tulis(&isi, if bahaya { MERAH } else { TERANG });
            g.isi(Riwayat { nilai: l.jejak.iter().map(|j| j[kolom]).collect(), rentang, batas });
        }
    }

    /// Tertutup saat game tidak jalan, bergeser setengah saat game dibuka, lalu hilang saat main.
    fn geser_kaca(&self, tampil: Tampil) {
        let Some(k) = &self.kaca else { return };
        if self.tadi.get() == Some(tampil) {
            return;
        }
        let tujuan = match tampil {
            Tampil::TidakJalan => 456.,
            Tampil::Mulai => 980.,
            _ => 1920.,
        };
        if let Some(id) = self.gerak.take() {
            id.remove();
        }
        let animasi = gtk::Settings::default().is_some_and(|s| s.is_gtk_enable_animations());
        let taruh = { let (p, k, x) = (self.papan.clone(), k.clone(), self.kaca_x.clone()); move |baru: f64| {
            x.set(baru);
            k.set_visible(baru < 1920.);
            p.pindah(&k, kotak(baru, 32., 1017., 972.));
        } };
        let awal = self.kaca_x.get();
        // Hanya membuka yang dianimasikan, dan tidak saat layar kedua baru muncul.
        if self.tadi.get().is_none() || !animasi || tujuan <= awal {
            return taruh(tujuan);
        }
        let mulai = Cell::new(None);
        *self.gerak.borrow_mut() = Some(self.papan.akar.add_tick_callback(move |_, jam: &gdk::FrameClock| {
            let t = jam.frame_time();
            let s = ((t - mulai.get().unwrap_or(t)) as f64 / 900_000.).min(1.);
            mulai.set(mulai.get().or(Some(t)));
            taruh(awal + (tujuan - awal) * (1. - (1. - s).powi(3)));
            if s < 1. { glib::ControlFlow::Continue } else { glib::ControlFlow::Break }
        }));
    }
}
