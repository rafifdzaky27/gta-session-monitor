//! Cari tanda masalah, saat main maupun sesudahnya.
//!
//! Yang ditulis adalah gejala yang terukur. Dua hal yang terjadi bersamaan disebut
//! bersamaan, bukan penyebab.

use crate::{banding::angka, dasar::{detik, jam, maks, median, sekarang}, model::*, terjemah::kali};
use jiff::{ToSpan, civil::DateTime};
use regex_lite::Regex;
use std::collections::VecDeque;
use std::sync::LazyLock;

// Batas dari sesi 22 Desember: CPU 94–99 °C masih 4,8 GHz ke atas, VRAM 11 GB masih mulus.
pub const CPU_PANAS: f64 = 90.0;
pub const CPU_BATAS: f64 = 95.0;
pub const CPU_MHZ_TURUN: f64 = 4500.0;
pub const HOTSPOT: f64 = 105.0;
pub const NVME_PANAS: f64 = 70.0;
pub const VRAM_PENUH: f64 = 0.96;
const VRAM_TOTAL_MB: f64 = 12272.0;
const RAM_NAIK_MB: f64 = 1024.0;
const RAM_MENIT: i64 = 15;
/// Persen waktu ada proses yang menunggu disk.
const IO_TUNGGU: f64 = 20.0;
const FPS_TURUN: f64 = 0.85;

#[derive(Clone, Debug, PartialEq)]
pub struct Pesan {
    pub t: DateTime,
    pub id: &'static str,
    pub tingkat: Tingkat,
    pub teks: String,
    /// Perangkatnya tersambung lagi tidak lama kemudian.
    pub pulih: bool,
}

static KERNEL: LazyLock<Vec<(&str, Tingkat, &str, Regex)>> = LazyLock::new(|| {
    use Tingkat::*;
    [
        ("lan", Merah, "LAN hung", r"NETDEV WATCHDOG.*transmit queue"),
        ("sata", Merah, "SATA reset", r"\bata\d+(\.\d+)?: (hard resetting link|exception Emask)"),
        ("disk", Merah, "Disk error", r"nvme\d.*(timeout|resetting|I/O error)|I/O error, dev "),
        ("gpu", Merah, "GPU driver reset", r"amdgpu.*(ring \S+ timeout|GPU reset|GPU hang|device lost)"),
        ("hardware", Merah, "Hardware error (MCE)", r"\[Hardware Error\]"),
        ("memori", Merah, "Out of memory, a process was closed", r"Out of memory: Killed process"),
        ("usb", Kuning, "USB device disconnected", r"usb [\d.-]+: USB disconnect"),
    ]
    .into_iter()
    .map(|(a, b, c, p)| (a, b, c, Regex::new(p).expect("pola kernel")))
    .collect()
});

fn waktu_kernel(l: &str, tahun: i16) -> Option<DateTime> {
    DateTime::strptime("%Y %b %d %H:%M:%S", format!("{tahun} {}", l.get(..15)?)).ok()
}

/// Pesan kernel yang dikenal, dari `journalctl -k -o short`.
pub fn pesan_kernel<'a>(baris: impl IntoIterator<Item = &'a str>, tahun: i16) -> Vec<Pesan> {
    let baris: Vec<_> = baris.into_iter().collect();
    let mut hasil = vec![];
    for (i, l) in baris.iter().enumerate() {
        let Some((id, tingkat, teks, _)) = KERNEL.iter().find(|k| k.3.is_match(l)) else { continue };
        let Some(t) = waktu_kernel(l, tahun) else { continue };
        let (mut teks, mut pulih) = (teks.to_string(), false);
        if *id == "usb" {
            // Perangkat yang sama muncul lagi: sebut namanya.
            let port = l.split("usb ").nth(1).and_then(|s| s.split(':').next()).unwrap_or_default();
            let kunci = format!("usb {port}: Product: ");
            if let Some(n) = baris.iter().skip(i + 1).take(24).find_map(|x| x.split_once(&kunci)) {
                let n = if n.1.trim() == "Wireless Controller" { "DualSense" } else { n.1.trim() };
                (teks, pulih) = (format!("{n} disconnected"), true);
            }
        }
        hasil.push(Pesan { t, id, tingkat: *tingkat, teks, pulih });
    }
    hasil
}

fn unik(kern: &[Pesan]) -> Vec<&str> {
    let mut v: Vec<&str> = vec![];
    for e in kern {
        if !v.contains(&e.teks.as_str()) {
            v.push(&e.teks);
        }
    }
    v
}

pub fn gb(mb: f64) -> String {
    format!("{} GB", angka(mb / 1024.0, 1))
}

// ---------- sesudah main ----------

/// Kejadian penting satu sesi, untuk halaman hasil.
pub fn rangkum(sensor: &[Sampel], kern: &[Pesan]) -> Vec<Kejadian> {
    let mut hasil = vec![];
    for teks in unik(kern) {
        let e: Vec<_> = kern.iter().filter(|x| x.teks == teks).collect();
        let (a, b) = (jam(e[0].t), jam(e[e.len() - 1].t));
        let kapan = if a == b { a } else { format!("{a} to {b}") };
        let judul = match teks.strip_suffix(" disconnected") {
            Some(n) if e.len() > 1 => format!("{n} dropped{}", kali(e.len())),
            Some(n) if e[0].pulih => format!("{n} dropped, reconnected"),
            _ => teks.to_string() + &kali(e.len()),
        };
        hasil.push(Kejadian { id: e[0].id.into(), tingkat: e[0].tingkat, teks: judul, rinci: kapan });
    }
    if sensor.is_empty() {
        return hasil;
    }
    let mut tambah = |id: &str, tingkat, teks: String, rinci: String| hasil.push(Kejadian { id: id.into(), tingkat, teks, rinci });
    let cpu: Vec<f64> = sensor.iter().map(|r| r.cpu_c).filter(|c| *c > 0.0).collect();
    let cpu_maks = maks(cpu.iter().copied()).unwrap_or(0.0);
    if cpu_maks >= CPU_PANAS {
        let turun = sensor.iter().any(clock_turun);
        let panas = 100.0 * cpu.iter().filter(|c| **c >= CPU_PANAS).count() as f64 / cpu.len() as f64;
        let ekor = if turun { "dropped" } else { "normal" };
        tambah("cpu", if turun { Tingkat::Merah } else { Tingkat::Kuning }, format!("CPU reached {cpu_maks:.0} °C, clock {ekor}"), format!("{panas:.0}% of play over {CPU_PANAS:.0} °C"));
    }
    if let Some(naik) = ram_naik(sensor.iter().map(|r| (r.t, r.ram_game_mb))) {
        tambah("ram", Tingkat::Merah, format!("Game RAM grew {} in {RAM_MENIT} minutes", gb(naik)), "May be a leak".into());
    }
    if sensor.iter().filter(|r| r.swap_masuk > 5.0).count() >= 3 {
        tambah("swap", Tingkat::Merah, "The system kept using swap".into(), String::new());
    }
    let vram = maks(sensor.iter().map(|r| r.vram_mb)).unwrap_or(0.0);
    if vram >= VRAM_PENUH * VRAM_TOTAL_MB {
        tambah("vram", Tingkat::Kuning, format!("VRAM reached {}, almost full", gb(vram)), String::new());
    }
    let hotspot = maks(sensor.iter().map(|r| r.hotspot_c)).unwrap_or(0.0);
    if hotspot >= HOTSPOT {
        tambah("hotspot", Tingkat::Merah, format!("GPU hotspot reached {hotspot:.0} °C"), String::new());
    }
    hasil
}

fn clock_turun(r: &Sampel) -> bool {
    r.cpu_c >= CPU_BATAS - 1.0 && r.cpu_mhz > 0.0 && r.cpu_mhz < CPU_MHZ_TURUN
}

/// Kenaikan RAM game terbesar dalam 15 menit, 10 menit pertama tidak dihitung. None kalau wajar.
pub fn ram_naik(titik: impl IntoIterator<Item = (DateTime, f64)>) -> Option<f64> {
    let (mut jendela, mut terbesar, mut mulai) = (VecDeque::<(DateTime, f64)>::new(), 0.0_f64, None);
    for (t, mb) in titik {
        let mulai = *mulai.get_or_insert(t);
        if detik(t, mulai) < 600.0 {
            continue;
        }
        while jendela.front().is_some_and(|x| detik(t, x.0) > RAM_MENIT as f64 * 60.0) {
            jendela.pop_front();
        }
        jendela.push_back((t, mb));
        terbesar = terbesar.max(mb - jendela[0].1);
    }
    (terbesar >= RAM_NAIK_MB).then_some(terbesar)
}

/// Jeda terparah dan apa yang terukur pada saat yang sama. `awal` untuk hitungan menit.
pub fn momen_patah(potongan: &[Potong], sensor: &[Sampel], kern: &[Pesan], awal: DateTime) -> Vec<Momen> {
    struct K { mulai: DateTime, selesai: DateTime, jeda: f64, kali: u32, fps: f64 }
    let mut kumpul: Vec<K> = vec![];
    for p in potongan {
        let Some(j) = p.jeda.filter(|j| *j > 50.0) else { continue };
        match kumpul.last_mut() {
            Some(k) if detik(p.t, k.selesai) <= 60.0 => {
                k.selesai = p.t;
                k.jeda = k.jeda.max(j);
                k.kali += 1;
                k.fps = k.fps.min(p.fps);
            }
            _ => kumpul.push(K { mulai: p.t, selesai: p.t, jeda: j, kali: 1, fps: p.fps }),
        }
    }
    let biasa = median(&potongan.iter().map(|p| p.fps).collect::<Vec<_>>()).unwrap_or(0.0);
    kumpul.sort_by(|a, b| b.jeda.total_cmp(&a.jeda));
    kumpul.truncate(5);
    let menit = |t| crate::dasar::bulat(detik(t, awal) / 60.0, 2);
    kumpul.into_iter().map(|k| {
        let dalam = |t: DateTime| t >= k.mulai - 10.seconds() && t <= k.selesai + 5.seconds();
        let sen: Vec<_> = sensor.iter().filter(|r| dalam(r.t)).collect();
        let mut tanda: Vec<String> = unik(kern).into_iter()
            .filter(|teks| kern.iter().any(|e| e.teks == *teks && dalam(e.t))).map(Into::into).collect();
        if sen.iter().any(|r| r.io_tunggu >= IO_TUNGGU) { tanda.push("disk busy".into()); }
        if sen.iter().any(|r| r.swap_masuk > 5.0) { tanda.push("swap in use".into()); }
        if sen.iter().any(|r| clock_turun(r)) { tanda.push("CPU clock drop from heat".into()); }
        if k.fps < FPS_TURUN * biasa && median(&sen.iter().map(|r| r.gpu_persen).collect::<Vec<_>>()).is_some_and(|g| g >= 95.0) {
            tanda.push("heavy scene, GPU full".into());
        }
        Momen { mulai: menit(k.mulai), selesai: menit(k.selesai), jam: jam(k.mulai), jeda: k.jeda, kali: k.kali, fps: k.fps, tanda, sensor: !sen.is_empty() }
    }).collect()
}

// ---------- saat main ----------

/// Terima ukuran tiap 2 detik, simpan daftar masalah beserta jamnya.
pub struct Pengawas {
    mulai: DateTime,
    dekat: VecDeque<Ukuran>,
    fps: Vec<f64>,
    ram: Vec<(DateTime, f64)>,
    fps_akhir: DateTime,
    kernel_lihat: Vec<(DateTime, &'static str)>,
    daftar: Vec<Masalah>,
}

impl Default for Pengawas {
    fn default() -> Self {
        Self::mulai(sekarang())
    }
}

impl Pengawas {
    pub fn mulai(t: DateTime) -> Self {
        Self { mulai: t, dekat: VecDeque::new(), fps: vec![], ram: vec![], fps_akhir: t, kernel_lihat: vec![], daftar: vec![] }
    }

    fn rata(&self, f: impl Fn(&Ukuran) -> f64) -> f64 {
        self.dekat.iter().map(f).sum::<f64>() / self.dekat.len().max(1) as f64
    }

    pub fn periksa(&mut self, kini: DateTime, u: &Ukuran, kernel: &[Pesan]) -> Vec<Masalah> {
        use Tingkat::*;
        self.dekat.push_back(u.clone());
        if self.dekat.len() > 5 {
            self.dekat.pop_front();
        }
        if let Some(f) = u.fps {
            self.fps.push(f);
        }
        if u.fps.is_some() || u.menu {
            self.fps_akhir = kini;
        }
        if self.ram.last().is_none_or(|r| detik(kini, r.0) >= 60.0) {
            self.ram.push((kini, u.ram_game_mb));
        }
        let mut aktif: Vec<(&str, Tingkat, [String; 2], String)> = vec![];
        let mut tanda = |id, tingkat, teks: &str, pendek: &str, rinci: String| aktif.push((id, tingkat, [teks.into(), pendek.into()], rinci));
        let ghz = format!("{:.1} GHz", u.cpu_mhz / 1000.0);
        let cpu = self.rata(|x| x.cpu_c);
        if cpu >= CPU_BATAS - 1.0 && self.rata(|x| x.cpu_mhz) < CPU_MHZ_TURUN {
            tanda("cpu", Merah, "CPU is too hot, clock dropping", "CPU too hot, clock drops", format!("{cpu:.0} °C, {ghz}"));
        } else if cpu >= CPU_BATAS - 0.5 {
            tanda("cpu", Merah, "CPU is at its heat limit", "CPU at its limit", format!("{cpu:.0} °C, clock still {ghz}"));
        } else if cpu >= CPU_PANAS {
            tanda("cpu", Kuning, "CPU is running hot", "CPU is hot", format!("{cpu:.0} °C, clock still {ghz}"));
        }
        if self.rata(|x| x.hotspot_c) >= HOTSPOT {
            tanda("hotspot", Merah, "GPU is near its heat limit", "GPU near its limit", format!("hotspot {:.0} °C", u.hotspot_c));
        }
        if u.vram_total_mb > 0.0 && self.rata(|x| x.vram_mb) >= VRAM_PENUH * u.vram_total_mb {
            tanda("vram", Kuning, "VRAM is almost full", "VRAM almost full", gb(u.vram_mb));
        }
        let ram_puncak = maks(self.ram.iter().map(|r| r.1)).unwrap_or(0.0);
        if let Some(naik) = ram_naik(self.ram.iter().copied()).filter(|_| u.ram_game_mb >= ram_puncak - 512.0) {
            tanda("ram", Merah, "Game RAM keeps growing", "Game RAM growing", format!("up {} in {RAM_MENIT} min, may be a leak", gb(naik)));
        }
        if u.ram_bebas_mb < 2048.0 {
            tanda("ram_habis", Merah, "RAM is almost full", "RAM almost full", format!("{} left", gb(u.ram_bebas_mb)));
        }
        if self.rata(|x| x.swap_masuk) > 5.0 {
            tanda("swap", Merah, "The system is using swap", "Using swap", "the game may stutter".into());
        }
        let jeda = u.jeda.unwrap_or(0.0);
        if u.io_tunggu >= IO_TUNGGU && jeda > 50.0 {
            tanda("io", Kuning, "Disk busy during a hitch", "Disk busy, hitching", format!("{:.0}% of the time waiting", u.io_tunggu));
        }
        if u.nvme_c >= NVME_PANAS {
            tanda("nvme", Kuning, "The GTA SSD is hot", "GTA SSD is hot", format!("{:.0} °C", u.nvme_c));
        }
        if let Some(d) = u.disk.iter().find(|d| d.isi == "CachyOS" && d.sisa_gb.is_some_and(|s| s < 5.0)) {
            tanda("ruang", Kuning, "Disk space is almost out", "Disk almost full", format!("{:.0} GB left on {}", d.sisa_gb.unwrap_or(0.0), d.nama));
        }
        if jeda > 50.0 {
            tanda("patah", if jeda > 100.0 { Merah } else { Kuning }, "Hitching", &format!("Hitching, {jeda:.0} ms gap"), format!("{jeda:.0} ms gap"));
        }
        // 300 angka = 10 menit, supaya "biasanya" tidak ditentukan oleh awal sesi saja.
        if let (Some(f), Some(biasa)) = (u.fps, median(&self.fps).filter(|_| self.fps.len() >= 300)) {
            let gpu = self.rata(|x| x.gpu_persen);
            if f < FPS_TURUN * biasa && gpu >= 95.0 {
                tanda("berat", Kuning, "Heavy scene, GPU is full", "Heavy scene, GPU full", format!("{f:.0} fps, usually {biasa:.0}"));
            } else if f < FPS_TURUN * biasa && gpu < 80.0 {
                tanda("berat", Kuning, "Fps is down, GPU is not busy", "Fps down, GPU not busy", "could be the CPU or loading".into());
            }
        }
        if !u.menu && detik(kini, self.fps_akhir) > 300.0 {
            tanda("log", Kuning, "No fps readings", "No fps readings", "the log format may have changed".into());
        }
        for (id, tingkat, teks, rinci) in aktif {
            self.catat(id.into(), kini, tingkat, teks, rinci, false);
        }
        for e in kernel {
            if detik(e.t, self.mulai) < -5.0 {
                continue;
            }
            let (id, rinci) = (format!("kernel-{}", e.id), if e.pulih { "back on its own" } else { "" });
            if !self.kernel_lihat.contains(&(e.t, e.id)) {
                self.kernel_lihat.push((e.t, e.id));
                self.catat(id, e.t, e.tingkat, [e.teks.clone(), e.teks.clone()], rinci.into(), true);
            } else if let Some(d) = self.daftar.iter_mut().find(|d| e.pulih && d.id == id && d.akhir == e.t) {
                // Baru ketahuan nama perangkatnya, dan bahwa ia tersambung lagi.
                (d.teks, d.pendek, d.rinci) = (e.teks.clone(), e.teks.clone(), rinci.into());
            }
        }
        self.daftar.sort_by_key(|d| std::cmp::Reverse(d.akhir));
        self.daftar.truncate(40);
        for d in &mut self.daftar {
            d.aktif = detik(kini, d.akhir) < if d.id.starts_with("kernel") { 20.0 } else { 4.0 };
        }
        self.daftar.clone()
    }

    /// Masalah yang sama dalam 2 menit dihitung satu kejadian yang berulang.
    fn catat(&mut self, id: String, t: DateTime, tingkat: Tingkat, [teks, pendek]: [String; 2], rinci: String, kernel: bool) {
        match self.daftar.iter_mut().find(|d| d.id == id && detik(t, d.akhir) <= 120.0) {
            Some(d) => {
                d.kali += u32::from(kernel || detik(t, d.akhir) > 6.0);
                d.tingkat = if id == "patah" { d.tingkat.max(tingkat) } else { tingkat };
                (d.teks, d.pendek, d.rinci) = (teks, pendek, rinci);
                d.akhir = d.akhir.max(t);
            }
            None => self.daftar.push(Masalah { id, tingkat, teks, pendek, rinci, mulai: t, akhir: t, kali: 1, aktif: true }),
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use jiff::civil::date;

    fn t0() -> DateTime {
        date(2026, 12, 23).at(15, 0, 0, 0)
    }
    fn sehat() -> Ukuran {
        Ukuran { fps: Some(30.0), cpu_c: 80.0, cpu_mhz: 4950.0, ram_bebas_mb: 18000.0, ram_game_mb: 6000.0, gpu_persen: 99.0, vram_mb: 10000.0, vram_total_mb: 12272.0, ..Default::default() }
    }
    fn jalankan(n: i64, f: impl Fn(i64) -> Ukuran, kern: &[Pesan]) -> Vec<Masalah> {
        let mut p = Pengawas::mulai(t0());
        (0..n).map(|i| p.periksa(t0() + (i * 2).seconds(), &f(i), kern)).last().unwrap_or_default()
    }

    #[test]
    fn kernel_dikenali() {
        let log = "Dec 23 15:10:26 toby kernel: r8169 enp9s0: NETDEV WATCHDOG: CPU: 6: transmit queue 0 timed out 5247 ms\n\
                   Dec 23 15:34:43 toby kernel: usb 3-1: USB disconnect, device number 2\n\
                   Dec 23 15:34:44 toby kernel: usb 3-1: Product: Wireless Controller\n\
                   Dec 23 15:40:00 toby kernel: ata1: hard resetting link\n\
                   Dec 23 15:41:00 toby kernel: MCE: In-kernel MCE decoding enabled.";
        let e = pesan_kernel(log.lines(), 2026);
        assert_eq!(e.iter().map(|e| e.id).collect::<Vec<_>>(), ["lan", "usb", "sata"]);
        assert_eq!(e[1].teks, "DualSense disconnected");
        assert!(e[1].pulih && !e[0].pulih);
        assert_eq!(e[0].t, date(2026, 12, 23).at(15, 10, 26, 0));
    }

    #[test]
    fn sesi_sehat_tidak_memunculkan_apa_pun() {
        assert!(jalankan(400, |_| sehat(), &[]).is_empty());
    }

    #[test]
    fn panas_dan_clock_turun_dibedakan() {
        let panas = jalankan(10, |_| Ukuran { cpu_c: 95.0, ..sehat() }, &[]);
        assert_eq!((panas[0].teks.as_str(), panas[0].tingkat), ("CPU is at its heat limit", Tingkat::Merah));
        let turun = jalankan(10, |_| Ukuran { cpu_c: 95.0, cpu_mhz: 3800.0, ..sehat() }, &[]);
        assert_eq!(turun[0].teks, "CPU is too hot, clock dropping");
    }

    #[test]
    fn ram_bocor_terdeteksi_tapi_loading_awal_tidak() {
        // Loading: 1 GB jadi 6 GB di lima menit pertama, lalu datar.
        assert!(jalankan(1200, |i| Ukuran { ram_game_mb: 1000.0 + (i as f64 * 33.0).min(5000.0), ..sehat() }, &[]).is_empty());
        let bocor = jalankan(1200, |i| Ukuran { ram_game_mb: 6000.0 + i as f64 * 4.0, ..sehat() }, &[]);
        assert_eq!(bocor[0].id, "ram");
    }

    #[test]
    fn lan_hang_berulang_jadi_satu_baris() {
        let kern: Vec<_> = (0..5).map(|i| Pesan { t: t0() + (i * 7).seconds(), id: "lan", tingkat: Tingkat::Merah, teks: "LAN hung".into(), pulih: false }).collect();
        let m = jalankan(20, |_| sehat(), &kern);
        assert_eq!((m.len(), m[0].kali), (1, 5));
    }

    #[test]
    fn usb_yang_tersambung_lagi_diberi_nama() {
        let e = |teks: &str, pulih| [Pesan { t: t0(), id: "usb", tingkat: Tingkat::Kuning, teks: teks.into(), pulih }];
        let mut p = Pengawas::mulai(t0());
        p.periksa(t0(), &sehat(), &e("USB device disconnected", false));
        let m = p.periksa(t0() + 2.seconds(), &sehat(), &e("DualSense disconnected", true));
        assert_eq!((m.len(), m[0].kali, m[0].teks.as_str(), m[0].rinci.as_str()), (1, 1, "DualSense disconnected", "back on its own"));
        assert_eq!(rangkum(&[], &e("DualSense disconnected", true))[0].teks, "DualSense dropped, reconnected");
    }
}
