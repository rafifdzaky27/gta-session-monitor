//! Halaman pemantau: fps paling besar, lalu satu kartu berwarna per komponen, lalu masalah.

use crate::{grafik::{self, Batang, Garis, Grafik, Isi, Warna}, widget::*};
use catatan_gta::{banding::angka, dasar::jam, model::*, petunjuk::{CPU_BATAS, CPU_PANAS, HOTSPOT, NVME_PANAS, VRAM_PENUH}};
use gtk::{Align, Box as Kotak, Grid, Label, Overlay, prelude::*};
use std::cell::RefCell;

const TITIK: f64 = 149.0; // 5 menit, tiap 2 detik

struct Ubin {
    akar: Overlay,
    nilai: Label,
    satuan: Label,
    kanan: [Label; 2],
    kaki: Label,
    grafik: Option<Grafik>,
    batang: Option<Batang>,
}

#[derive(Clone, Copy, PartialEq)]
enum Isian {
    Jejak,
    Penuh(Warna),
    Teks,
}

impl Ubin {
    fn baru(nama: &str, kelas: &str, satuan: &str, isian: Isian, ringkas: bool) -> Self {
        let besar = isian == Isian::Jejak;
        let kecil: &[&str] = if besar { &["nilai"] } else if ringkas { &["nilai", "kecil"] } else { &["nilai"] };
        let u = Self {
            akar: Overlay::new(),
            nilai: teks("–", kecil),
            satuan: teks(satuan, if besar || !ringkas { &["satuan"] } else { &["satuan", "kecil"] }),
            kanan: [kanan("", &["redup", "rinci"]), kanan("", &["redup", "rinci"])],
            kaki: teks("", &["redup", "rinci"]),
            grafik: besar.then(|| Grafik::baru(100, if ringkas { 146 } else { 236 })),
            batang: if let Isian::Penuh(w) = isian { Some(Batang::baru(60, if ringkas { 7 } else { 16 }, w, false)) } else { None },
        };
        let isi = kolom(0);
        let atas = baris(8);
        let nama = teks(nama, &["nama", kelas]);
        let tengah = baris(if ringkas { 4 } else { 8 });
        u.nilai.set_valign(Align::Baseline);
        u.satuan.set_valign(Align::Baseline);
        tengah.append(&u.nilai);
        tengah.append(&u.satuan);
        for l in &u.kanan {
            l.set_justify(gtk::Justification::Right);
            l.set_hexpand(true);
        }
        if ringkas {
            u.kanan[0].set_ellipsize(gtk::pango::EllipsizeMode::End);
            u.kanan[0].set_halign(Align::Fill);
            atas.append(&nama);
            atas.append(&u.kanan[0]);
            isi.append(&atas);
            isi.append(&tengah);
        } else {
            let (kiri, sisi) = (kolom(0), kolom(2));
            kiri.append(&nama);
            kiri.append(&tengah);
            sisi.set_margin_top(4);
            sisi.append(&u.kanan[0]);
            sisi.append(&u.kanan[1]);
            atas.append(&kiri);
            atas.append(&sisi);
            isi.append(&atas);
        }
        if let Some(b) = &u.batang {
            b.area.set_margin_top(if ringkas { 7 } else { 14 });
            isi.append(&b.area);
        } else if !besar && !ringkas {
            u.kaki.set_margin_top(6);
            isi.append(&u.kaki);
        }
        let akar = kartu(&isi, u.grafik.as_ref(), if ringkas { 12 } else { 20 }, if ringkas { 13 } else { 26 });
        akar.set_hexpand(true);
        Self { akar, ..u }
    }

    fn tulis(&self, nilai: &str, tingkat: Option<Tingkat>, atas: &str, bawah: &str) {
        isi(&self.nilai, nilai, tingkat);
        tandai(&self.akar, tingkat);
        atur(&self.kanan[0], atas);
        atur(&self.kanan[1], bawah);
    }

    fn jejak(&self, warna: Warna, titik: Vec<(f64, f64)>, y: (f64, f64), batas: Option<f64>, ringkas: bool) {
        if let Some(g) = &self.grafik {
            g.isi(Isi { garis: vec![Garis { nama: "", warna, tebal: if ringkas { 2.0 } else { 3.0 }, pekat: (1.0, 0.22), titik }], x: TITIK, y, batas, mulai: 0.5, ..Isi::default() });
        }
    }
}

pub struct Monitor {
    pub akar: Kotak,
    ringkas: bool,
    fps: Label,
    layar: Label,
    jeda: Label,
    grafik_fps: Grafik,
    cpu: [Ubin; 2],
    gpu: [Ubin; 2],
    ram: Ubin,
    vram: Ubin,
    ssd: Ubin,
    lan: Ubin,
    core: Batang,
    masalah: Kotak,
    masalah_lalu: RefCell<String>,
}

fn gb(mb: f64) -> String {
    format!("{:.1}", mb / 1024.0).replace('.', ",")
}

fn batas(x: f64, kuning: f64, merah: f64) -> Option<Tingkat> {
    if x >= merah { Some(Tingkat::Merah) } else if x >= kuning { Some(Tingkat::Kuning) } else { None }
}

impl Monitor {
    pub fn baru(mode: Mode) -> Self {
        let ringkas = mode == Mode::Ringkas;
        let fps = teks("–", &["fps"]);
        let (layar, jeda) = (teks("–", &["sedang"]), teks("–", &["sedang"]));
        let grafik_fps = Grafik::baru(200, if ringkas { 266 } else { 400 });
        let isi_fps = baris(if ringkas { 8 } else { 18 });
        let utama = baris(if ringkas { 8 } else { 18 });
        utama.set_valign(Align::Start);
        utama.add_css_class("hero");
        for w in [&fps, &teks("fps asli", &["satuan"])] {
            w.set_valign(Align::Baseline);
            utama.append(w);
        }
        isi_fps.append(&utama);
        if ringkas {
            isi_fps.append(&renggang());
            let k = kolom(3);
            for (l, s) in [(&layar, "di layar"), (&jeda, "jeda")] {
                let b = baris(6);
                b.set_halign(Align::End);
                l.set_valign(Align::Baseline);
                let t = teks(s, &["redup", "rinci"]);
                t.set_valign(Align::Baseline);
                b.append(l);
                b.append(&t);
                k.append(&b);
            }
            isi_fps.append(&k);
        } else {
            for (l, s) in [(&layar, "di layar"), (&jeda, "jeda terlama")] {
                let k = kolom(0);
                k.set_margin_start(46);
                k.append(&teks(s, &["redup"]));
                k.append(l);
                isi_fps.append(&k);
            }
        }
        let kartu_fps = kartu(&isi_fps, Some(&grafik_fps), if ringkas { 16 } else { 22 }, if ringkas { 18 } else { 32 });
        kartu_fps.set_hexpand(true);

        let u = |nama: &str, kelas: &str, satuan: &str, isian| Ubin::baru(nama, kelas, satuan, isian, ringkas);
        let cpu = [u("CPU suhu", "w-cpu", "°C", Isian::Jejak), u("CPU beban", "w-cpu", "%", Isian::Jejak)];
        let gpu = [u("GPU suhu", "w-gpu", "°C", Isian::Jejak), u("GPU beban", "w-gpu", "%", Isian::Jejak)];
        let ram = u("RAM", "w-ram", "GB", Isian::Penuh(grafik::RAM));
        let vram = u("VRAM", "w-vram", "GB", Isian::Penuh(grafik::VRAM));
        let ssd = u("SSD GTA", "w-ssd", "MB/s", Isian::Teks);
        let lan = u("LAN", "w-lan", "Mbps", Isian::Teks);
        let core = Batang::baru(150, 54, grafik::CPU, true);
        if !ringkas && let Some(k) = cpu[1].kanan[1].parent().and_downcast::<Kotak>() {
            core.area.set_halign(Align::End);
            core.area.set_margin_top(10);
            cpu[1].kanan[1].set_visible(false);
            k.append(&core.area);
        }

        let jarak = if ringkas { 12 } else { 20 };
        let papan = Grid::builder().column_homogeneous(true).column_spacing(jarak).row_spacing(jarak).build();
        let kol = if ringkas { 2 } else { 4 };
        for (i, x) in [&cpu[0], &cpu[1], &gpu[0], &gpu[1], &ram, &vram, &ssd, &lan].into_iter().enumerate() {
            papan.attach(&x.akar, i as i32 % kol, i as i32 / kol, 1, 1);
        }

        let masalah = kolom(if ringkas { 8 } else { 12 });
        let isi_masalah = kolom(if ringkas { 10 } else { 16 });
        isi_masalah.append(&teks("Masalah", &["nama"]));
        isi_masalah.append(&masalah);
        let kartu_masalah = kartu(&isi_masalah, None, if ringkas { 14 } else { 22 }, if ringkas { 14 } else { 24 });

        let akar = kolom(jarak);
        if ringkas {
            akar.append(&kartu_fps);
            akar.append(&papan);
            kartu_masalah.set_vexpand(true);
            akar.append(&kartu_masalah);
        } else {
            let atas = baris(jarak);
            atas.set_vexpand(true);
            atas.append(&kartu_fps);
            kartu_masalah.set_size_request(520, -1);
            kartu_masalah.set_hexpand(false);
            atas.append(&kartu_masalah);
            akar.append(&atas);
            akar.append(&papan);
        }
        akar.set_vexpand(true);
        akar.add_css_class(if ringkas { "ringkas" } else { "penuh" });
        Self { akar, ringkas, fps, layar, jeda, grafik_fps, cpu, gpu, ram, vram, ssd, lan, core, masalah, masalah_lalu: RefCell::new("-".into()) }
    }

    pub fn perbarui(&self, l: &Live) {
        let k = &l.kini;
        let kosong = if k.menu { "menu" } else { "–" };
        atur(&self.fps, &k.fps.map_or("–".into(), |x| angka(x, 0)));
        atur(&self.layar, &k.layar.map_or(kosong.into(), |x| angka(x, 0)));
        let patah = k.jeda.and_then(|j| batas(j, 50.01, 100.01));
        isi(&self.jeda, &k.jeda.map_or("–".into(), |x| angka(x, 0) + " ms"), patah);

        let c = |x: f64| format!("{x:.0}");
        let rpm = |x: f64| if x > 0.0 { format!("{} RPM", angka(x, 0)) } else { "kipas mati".into() };
        let ghz = format!("{:.2} GHz", k.cpu_mhz / 1000.0).replace('.', ",");
        self.cpu[0].tulis(&c(k.cpu_c), batas(k.cpu_c, CPU_PANAS, CPU_BATAS), &ghz, "");
        self.cpu[1].tulis(&c(k.cpu_persen.unwrap_or(0.0)), None, &rpm(k.kipas), "");
        self.gpu[0].tulis(&c(k.hotspot_c), batas(k.hotspot_c, HOTSPOT, HOTSPOT + 4.0), &format!("{:.0} W", k.gpu_w), &format!("edge {:.0} °C\nmemori {:.0} °C", k.gpu_c, k.gpu_mem_c));
        self.gpu[1].tulis(&c(k.gpu_persen), None, &format!("{} MHz", angka(k.gpu_mhz, 0)), &format!("kipas {}", rpm(k.gpu_kipas).replace("kipas ", "")));
        self.core.isi(&k.core);

        let terpakai = k.ram_total_mb - k.ram_bebas_mb;
        let keping: Vec<_> = k.ram_c.iter().map(|c| format!("{c:.0} °C")).collect();
        let swap = if k.swap_mb < 100.0 { String::new() } else { format!("\nswap {} GB", gb(k.swap_mb)) };
        self.ram.tulis(&gb(terpakai), (k.ram_bebas_mb < 2048.0).then_some(Tingkat::Merah), &format!("game {}", gb(k.ram_game_mb)), &format!("{}{swap}", keping.join(", ")));
        self.vram.tulis(&gb(k.vram_mb), batas(k.vram_mb / k.vram_total_mb.max(1.0), VRAM_PENUH, 1.1), &format!("dari {}", gb(k.vram_total_mb)), &format!("{:.0}%", 100.0 * k.vram_mb / k.vram_total_mb.max(1.0)));
        for (u, p) in [(&self.ram, terpakai / k.ram_total_mb.max(1.0)), (&self.vram, k.vram_mb / k.vram_total_mb.max(1.0))] {
            if let Some(b) = &u.batang {
                b.isi(&[p * 100.0]);
            }
        }
        // Disk pertama berisi game, sisanya diringkas di bawahnya.
        let sisa = |d: &Disk| d.sisa_gb.map_or(String::new(), |x| format!("sisa {} GB", angka(x, 0)));
        if let Some(d) = k.disk.first() {
            let suhu = d.suhu.map_or(String::new(), |c| format!("{c:.0} °C"));
            self.ssd.tulis(&angka(d.baca + d.tulis, 0), d.suhu.and_then(|c| batas(c, NVME_PANAS, NVME_PANAS + 10.0)), &sisa(d), &suhu);
        }
        atur(&self.ssd.kaki, &k.disk.iter().skip(1).map(|d| format!("{} {} MB/s, {}", d.nama, angka(d.baca + d.tulis, 0), sisa(d))).collect::<Vec<_>>().join("\n"));
        let putus = (!k.lan.aktif).then_some(Tingkat::Merah);
        self.lan.tulis(&if k.lan.aktif { angka(k.lan.turun, 1) } else { "putus".into() }, putus, &format!("naik {}", angka(k.lan.naik, 1)), "");
        atur(&self.lan.satuan, if k.lan.aktif { "Mbps" } else { "" });
        // Tidak semua driver LAN punya sensor suhu.
        atur(&self.lan.kaki, &if k.lan.suhu > 0.0 { format!("suhu {:.0} °C", k.lan.suhu) } else { String::new() });
        self.gambar_jejak(l);
        self.tulis_masalah(l);
    }

    fn gambar_jejak(&self, l: &Live) {
        let geser = TITIK - (l.jejak.len() as f64 - 1.0);
        let seri = |kol: usize| l.jejak.iter().enumerate().filter_map(|(i, r)| Some((i as f64 + geser, r[kol]?))).collect::<Vec<_>>();
        let puncak = l.jejak.iter().flat_map(|r| [r[0], r[1]]).flatten().fold(60.0, f64::max);
        // Batas 60 fps sering lewat sedikit, jangan sampai skalanya loncat.
        let atas = ((puncak - 3.0) / 30.0).ceil() * 30.0;
        let (tipis, tebal) = if self.ringkas { (1.5, 2.5) } else { (2.0, 3.5) };
        self.grafik_fps.isi(Isi {
            garis: vec![
                Garis { nama: "di layar", warna: grafik::FPS, tebal: tipis, pekat: (0.45, 0.08), titik: seri(1) },
                Garis { nama: "asli", warna: grafik::FPS, tebal, pekat: (1.0, 0.24), titik: seri(0) },
            ],
            x: TITIK, y: (0.0, atas), tanda: (1..=(atas / 30.0) as i32).map(|i| f64::from(i) * 30.0).collect(), mulai: if self.ringkas { 0.42 } else { 0.37 },
            satuan: "fps", huruf: if self.ringkas { 12.0 } else { 18.0 }, ..Isi::default()
        });
        let r = self.ringkas;
        self.cpu[0].jejak(grafik::CPU, seri(2), (40.0, 100.0), Some(CPU_BATAS), r);
        self.cpu[1].jejak(grafik::CPU, seri(4), (0.0, 100.0), None, r);
        self.gpu[0].jejak(grafik::GPU, seri(3), (40.0, 110.0), Some(HOTSPOT), r);
        self.gpu[1].jejak(grafik::GPU, seri(5), (0.0, 100.0), None, r);
    }

    fn tulis_masalah(&self, l: &Live) {
        // Masalah yang sama cukup satu baris: yang terbaru, dengan jumlah semuanya.
        let jenis: Vec<_> = l.masalah.iter().enumerate().filter(|(i, m)| !l.masalah[..*i].iter().any(|x| x.teks == m.teks)).map(|(_, m)| m).collect();
        let daftar: Vec<_> = jenis.into_iter().take(if self.ringkas { 3 } else { 4 }).map(|m| {
            let sama: Vec<_> = l.masalah.iter().filter(|x| x.teks == m.teks).collect();
            let jumlah: u32 = sama.iter().map(|x| x.kali).sum();
            let (a, b) = (jam(m.mulai), jam(m.akhir));
            let kapan = if m.aktif { "sekarang".into() } else if a == b || sama.len() > 1 { b } else { format!("{a}–{b}") };
            let kali = if jumlah > 1 { format!("{jumlah} kali") } else { String::new() };
            let rinci = [m.rinci.clone(), kali].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            (m.teks.clone(), kapan, rinci, m.tingkat, m.aktif)
        }).collect();
        let kunci = format!("{}{daftar:?}", l.main);
        if *self.masalah_lalu.borrow() == kunci {
            return;
        }
        *self.masalah_lalu.borrow_mut() = kunci;
        kosongkan(&self.masalah);
        if daftar.is_empty() {
            self.masalah.append(&paragraf(if l.main { "Belum ada yang terukur." } else { "GTA nggak jalan." }, &["redup"]));
        }
        for (judul, kapan, rinci, tingkat, aktif) in daftar {
            self.masalah.append(&soal(&judul, &kapan, &rinci, tingkat, aktif, self.ringkas));
        }
    }
}

/// Satu masalah. Latar berwarna hanya untuk yang sedang terjadi.
pub fn soal(judul: &str, kapan: &str, rinci: &str, tingkat: Tingkat, aktif: bool, ringkas: bool) -> Kotak {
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
