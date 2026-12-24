//! Pencatat yang jalan terus: isi monitor, simpan sensor, dan olah hasil setelah game ditutup.

use crate::{dasar::*, log_live::LogLive, model::*, petunjuk::{Pengawas, Pesan, pesan_kernel}, sensor::{LogKernel, Sensor, mulai_game, proses_game}, simpanan::{impor, pengguna, simpan}};
use std::{collections::VecDeque, fs::File, io::{self, Write}, path::PathBuf, process::{Command, Stdio}, thread::sleep, time::{Duration, Instant}};

const SELANG: Duration = Duration::from_secs(2);
const JEJAK: usize = 150; // 5 menit
const KOLOM: &str = "waktu,ram_game_mb,ram_bebas_mb,swap_mb,vram_mb,gpu_persen,gpu_c,hotspot_c,gpu_w,cpu_c,cpu_mhz_max,kipas_cpu_rpm,cpu_persen,gpu_mhz,gpu_mem_c,nvme_c,io_tunggu,swap_masuk_mb";

/// Tampilan menyentuh berkas ini selama terbuka, supaya pencatat tahu perlu mengisi data live.
pub const TANDA_DILIHAT: &str = "dilihat";

fn status(lok: &Lokasi, s: &Status) {
    if let Err(e) = simpan(&lok.live.join("status.json"), s) {
        eprintln!("status not written: {e}");
    }
}

fn jalankan(program: &str, arg: &[&str]) {
    match Command::new(program).args(arg).stdout(Stdio::null()).stderr(Stdio::null()).status() {
        Ok(_) => {}
        Err(e) => eprintln!("{program}: {e}"),
    }
}

fn kabari(judul: &str, isi: &str) {
    jalankan("notify-send", &["-a", "Catatan GTA", "-i", "catatan-gta", judul, isi]);
}

/// Buka monitor kedua di unit sendiri, supaya tidak ikut mati bersama pencatat.
/// Kalau sudah terbuka, systemd menolak nama unit yang sama dan tidak terjadi apa-apa.
fn buka_layar(lok: &Lokasi) {
    let app = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("catatan-gta"))).filter(|p| p.exists());
    if let (true, Some(app)) = (pengguna(lok).layar_otomatis, app.as_ref().and_then(|p| p.to_str())) {
        jalankan("systemd-run", &["--user", "--collect", "--quiet", "--unit=catatan-gta-layar", app, "layar"]);
    }
}

fn dilihat(lok: &Lokasi) -> bool {
    lok.live.join(TANDA_DILIHAT).metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d < Duration::from_secs(6)))
}

/// Satu sesi yang sedang berjalan.
struct Rekaman {
    csv: File,
    csv_terakhir: Option<Instant>,
    puncak: (f64, f64),
    log: LogLive,
    kernel: LogKernel,
    baris: VecDeque<String>,
    pesan: Vec<Pesan>,
    awas: Pengawas,
    mulai: i64,
}

impl Rekaman {
    fn mulai(lok: &Lokasi, game: &[PathBuf]) -> io::Result<Self> {
        let f = lok.sensor().join(sekarang().strftime("%Y-%m-%d_%H%M%S.csv").to_string());
        let mut csv = File::create(&f)?;
        writeln!(csv, "{KOLOM}")?;
        println!("recording to {}", f.display());
        Ok(Self { csv, csv_terakhir: None, puncak: (0.0, 0.0), log: LogLive::default(), kernel: LogKernel::default(), baris: VecDeque::new(), pesan: vec![], awas: Pengawas::default(), mulai: mulai_game(game).unwrap_or_else(|| jiff::Timestamp::now().as_second()) })
    }

    fn simpan(&mut self, u: &Ukuran) {
        // Lonjakan singkat jangan sampai terlewat di antara dua baris.
        self.puncak = (self.puncak.0.max(u.io_tunggu), self.puncak.1.max(u.swap_masuk));
        if self.csv_terakhir.is_some_and(|t| t.elapsed() < Duration::from_secs(10)) {
            return;
        }
        self.csv_terakhir = Some(Instant::now());
        let (io, swap) = std::mem::take(&mut self.puncak);
        let baris = writeln!(self.csv, "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{io:.1},{swap:.1}", sekarang().strftime("%H:%M:%S"),
            u.ram_game_mb, u.ram_bebas_mb, u.swap_mb, u.vram_mb, u.gpu_persen, u.gpu_c, u.hotspot_c, u.gpu_w, u.cpu_c, u.cpu_mhz, u.kipas, u.cpu_persen.unwrap_or(0.0), u.gpu_mhz, u.gpu_mem_c, u.nvme_c);
        if let Err(e) = baris {
            eprintln!("sensors not saved: {e}");
        }
    }

    fn masalah(&mut self, u: &Ukuran) -> Vec<Masalah> {
        let awal = self.baris.len();
        self.baris.extend(self.kernel.baru());
        if self.baris.len() != awal {
            while self.baris.len() > 400 {
                self.baris.pop_front();
            }
            self.pesan = pesan_kernel(self.baris.iter().map(String::as_str), sekarang().year());
        }
        self.awas.periksa(sekarang(), u, &self.pesan)
    }
}

fn selesai(lok: &Lokasi) {
    status(lok, &Status { keadaan: Keadaan::Mengolah, ..Default::default() });
    buka_layar(lok);
    let mut h = impor(lok, false);
    for _ in 0..18 {
        // PengVIn menutup catatannya beberapa detik setelah game keluar.
        if !h.baru.is_empty() || !h.gagal.is_empty() {
            break;
        }
        sleep(Duration::from_secs(1));
        h = impor(lok, false);
    }
    status(lok, &Status { keadaan: Keadaan::Selesai, hasil: h.baru.last().map(|s| s.id.clone()), gagal: h.gagal.last().cloned() });
    for s in &h.baru {
        println!("{}: {:?}", s.id, s.ringkas);
        let r = &s.ringkas;
        let patah = r.patah.map_or(String::new(), |p| format!(", hitching {}", crate::banding::persen(p)));
        kabari("GTA session recorded", &format!("{} min, {} fps{patah}", crate::banding::angka(r.menit, 0), crate::banding::angka(r.fps.unwrap_or(0.0), 1)));
    }
    for g in &h.gagal {
        eprintln!("could not process: {g}");
    }
    if let Some(g) = h.gagal.last() {
        kabari("The GTA session could not be read", g);
    }
}

pub fn pantau(lok: &Lokasi) -> io::Result<()> {
    lok.siapkan()?;
    status(lok, &Status::default());
    for g in impor(lok, false).gagal {
        eprintln!("could not process: {g}");
    }
    let mut sensor = Sensor::default();
    let mut jejak: VecDeque<Jejak> = VecDeque::new();
    let (mut rekam, mut kosong, mut game): (Option<Rekaman>, u32, Vec<PathBuf>) = (None, 0, vec![]);
    let mut pindai: Option<Instant> = None;
    loop {
        let awal = Instant::now();
        if game.is_empty() || !game.iter().all(|p| p.exists()) || pindai.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
            game = proses_game();
            pindai = Some(awal);
        }
        if game.is_empty() && rekam.is_none() && !dilihat(lok) {
            jejak.clear();
            sleep(SELANG * 2);
            continue;
        }
        if !game.is_empty() && rekam.is_none() {
            rekam = Some(Rekaman::mulai(lok, &game)?);
            jejak.clear();
            status(lok, &Status { keadaan: Keadaan::Mencatat, ..Default::default() });
            buka_layar(lok);
        }
        kosong = if game.is_empty() { kosong + 1 } else { 0 };
        if rekam.is_some() && kosong >= 3 {
            rekam = None;
            selesai(lok);
            continue;
        }
        let mut u = sensor.ukur(&game);
        let (mut masalah, mut jendela) = (vec![], vec![]);
        if let Some(r) = rekam.as_mut().filter(|_| !game.is_empty()) {
            let a = r.log.ikuti(&lok.runs, sekarang());
            (u.fps, u.layar, u.jeda, u.menu) = (a.fps, a.layar, a.jeda, a.menu);
            jendela = r.log.jendela(sekarang());
            r.simpan(&u);
            masalah = r.masalah(&u);
        }
        jejak.push_back([u.fps, u.layar, Some(u.cpu_c), Some(u.hotspot_c), u.cpu_persen, Some(u.gpu_persen)]);
        if jejak.len() > JEJAK {
            jejak.pop_front();
        }
        let live = Live { t: jiff::Timestamp::now().as_second(), main: !game.is_empty(), mulai: rekam.as_ref().map(|r| r.mulai), kini: u, jejak: jejak.iter().copied().collect(), jendela, masalah };
        if let Err(e) = simpan(&lok.live.join("live.json"), &live) {
            eprintln!("live data not written: {e}");
        }
        sleep(SELANG.saturating_sub(awal.elapsed()).max(Duration::from_millis(200)));
    }
}
