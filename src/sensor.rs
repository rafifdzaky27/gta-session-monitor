//! Baca sensor dari /proc dan /sys. Tidak ada yang butuh izin admin.

use crate::{dasar::{isi_folder, nama}, model::{Disk, Lan, Ukuran}};
use std::{collections::HashMap, fs, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::mpsc::{Receiver, channel}, thread, time::{Duration, Instant}};
use std::io::{BufRead, BufReader};

fn teks(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p).unwrap_or_default()
}

fn baca(p: impl AsRef<Path>) -> f64 {
    teks(p).trim().parse().unwrap_or(0.0)
}

/// Milidegree ke derajat bulat.
fn suhu(p: impl AsRef<Path>) -> f64 {
    (baca(p) / 1000.0).trunc()
}

fn kunci_mb(isi: &str, kunci: &str) -> f64 {
    isi.lines().find_map(|l| l.strip_prefix(kunci)?.strip_prefix(':')?.trim().split(' ').next()?.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}

fn hwmon(awalan: &str) -> Vec<PathBuf> {
    isi_folder(Path::new("/sys/class/hwmon")).into_iter().filter(|h| teks(h.join("name")).trim().starts_with(awalan)).collect()
}

fn hwmon1(awalan: &str) -> PathBuf {
    hwmon(awalan).into_iter().next().unwrap_or_default()
}

/// Sensor suhu milik satu perangkat, apa pun nama drivernya.
fn hwmon_milik(perangkat: &Path) -> PathBuf {
    let Ok(induk) = perangkat.canonicalize() else { return PathBuf::new() };
    isi_folder(Path::new("/sys/class/hwmon")).into_iter().find(|h| h.canonicalize().is_ok_and(|p| p.starts_with(&induk))).unwrap_or_default()
}

/// Proses game yang sedang jalan. Kosong kalau yang terbuka cuma launcher.
pub fn proses_game() -> Vec<PathBuf> {
    // Nama lain dipakai untuk menguji alur tanpa membuka game.
    let game = std::env::var("CATATAN_GTA_GAME").unwrap_or_else(|_| "pengvin".into());
    let (mut pid, mut utama) = (vec![], false);
    for p in fs::read_dir("/proc").into_iter().flatten().flatten().map(|e| e.path()) {
        if !nama(&p).starts_with(|c: char| c.is_ascii_digit()) || teks(p.join("comm")).trim() != game {
            continue;
        }
        let arg = fs::read(p.join("cmdline")).unwrap_or_default();
        match arg.split(|c| *c == 0).nth(1) {
            None | Some(b"" | b"gui" | b"shaders" | b"pick-save" | b"input") => continue,
            Some(a) => utama |= matches!(a, b"title" | b"run"),
        }
        pid.push(p);
    }
    if utama { pid } else { vec![] }
}

/// Kapan game dibuka (detik Unix), dari proses game yang paling tua.
pub fn mulai_game(pid: &[PathBuf]) -> Option<i64> {
    // Kolom ke-22 di /proc/PID/stat: waktu mulai sejak boot, dalam 1/100 detik.
    let tik = pid.iter().filter_map(|p| teks(p.join("stat")).rsplit_once(')')?.1.split_whitespace().nth(19)?.parse::<f64>().ok()).reduce(f64::min)?;
    let nyala: f64 = teks("/proc/uptime").split_whitespace().next()?.parse().ok()?;
    Some(jiff::Timestamp::now().as_second() - (nyala - tik / 100.0) as i64)
}

struct SsdInfo {
    blok: String,
    nama: String,
    isi: &'static str,
    titik: Option<String>,
}

#[derive(Default)]
struct Pelan {
    ram_c: Vec<f64>,
    nvme_c: f64,
    lan_c: f64,
    sisa: Vec<Option<f64>>,
}

pub struct Sensor {
    gpu: PathBuf,
    cpu: PathBuf,
    papan: PathBuf,
    nvme: PathBuf,
    keping: Vec<PathBuf>,
    lan_suhu: PathBuf,
    kartu: PathBuf,
    clock: Vec<PathBuf>,
    lan: PathBuf,
    ssd: Vec<SsdInfo>,
    vram_total: f64,
    pelan: Pelan,
    pelan_terakhir: Option<Instant>,
    lalu: HashMap<String, (f64, Instant)>,
    beban_lalu: Vec<(f64, f64)>,
}

impl Default for Sensor {
    fn default() -> Self {
        let kartu = isi_folder(Path::new("/sys/class/drm")).into_iter().map(|c| c.join("device")).filter(|d| d.join("mem_info_vram_total").exists())
            .max_by(|a, b| baca(a.join("mem_info_vram_total")).total_cmp(&baca(b.join("mem_info_vram_total")))).unwrap_or_default();
        let clock = (0..).map(|i| PathBuf::from(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/scaling_cur_freq"))).take_while(|p| p.exists()).collect();
        let lan = isi_folder(Path::new("/sys/class/net")).into_iter().find(|p| p.join("device").exists() && !p.join("wireless").exists()).unwrap_or_default();
        Self {
            gpu: hwmon1("amdgpu"), cpu: hwmon1("k10temp"), papan: hwmon1("nct"), nvme: hwmon1("nvme"), keping: hwmon("spd5118"), lan_suhu: hwmon_milik(&lan.join("device")),
            vram_total: (baca(kartu.join("mem_info_vram_total")) / 1048576.0).trunc(), kartu, clock, lan, ssd: cari_ssd(),
            pelan: Pelan::default(), pelan_terakhir: None, lalu: HashMap::new(), beban_lalu: vec![],
        }
    }
}

/// SSD yang terpasang, dengan keterangan isinya.
fn cari_ssd() -> Vec<SsdInfo> {
    let mounts = teks("/proc/mounts");
    let pasang: Vec<(&str, &str)> = mounts.lines().filter_map(|l| { let mut x = l.split(' '); Some((x.next()?.strip_prefix("/dev/")?, x.next()?)) }).collect();
    isi_folder(Path::new("/sys/block")).iter().filter(|b| (nama(b).starts_with("sd") || nama(b).starts_with("nvme")) && baca(b.join("size")) > 0.0 && baca(b.join("queue/rotational")) == 0.0).map(|b| {
        let titik: Vec<&str> = pasang.iter().filter(|x| x.0.starts_with(nama(b))).map(|x| x.1).collect();
        let sistem = titik.contains(&"/");
        let merek = teks(b.join("device/model")).split_whitespace().next().unwrap_or("SSD").to_string();
        SsdInfo {
            blok: nama(b).into(), nama: merek,
            isi: if sistem { "CachyOS" } else if titik.iter().any(|t| t.contains("windows-c")) { "Windows, GTA" } else { "" },
            titik: if sistem { Some("/".into()) } else { titik.iter().find(|t| **t != "/boot").map(|t| t.to_string()) },
        }
    }).collect()
}

impl Sensor {
    /// Perubahan per detik sejak pembacaan sebelumnya.
    fn laju(&mut self, kunci: &str, nilai: f64, kini: Instant) -> f64 {
        match self.lalu.insert(kunci.into(), (nilai, kini)) {
            Some((n, t)) if kini > t => ((nilai - n) / (kini - t).as_secs_f64()).max(0.0),
            _ => 0.0,
        }
    }

    /// Persen beban: total, lalu tiap core.
    fn beban(&mut self) -> Vec<Option<f64>> {
        let kini: Vec<(f64, f64)> = teks("/proc/stat").lines().take_while(|l| l.starts_with("cpu")).map(|l| {
            let v: Vec<f64> = l.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
            (v.iter().sum(), v.get(3).unwrap_or(&0.0) + v.get(4).unwrap_or(&0.0))
        }).collect();
        let hasil = kini.iter().enumerate().map(|(i, (total, diam))| {
            let (lt, ld) = self.beban_lalu.get(i)?;
            (total > lt).then(|| (100.0 * (1.0 - (diam - ld) / (total - lt))).round())
        }).collect();
        self.beban_lalu = kini;
        hasil
    }

    pub fn ukur(&mut self, game: &[PathBuf]) -> Ukuran {
        let kini = Instant::now();
        // Suhu keping RAM, SSD dan sisa ruang tidak perlu tiap 2 detik.
        if self.pelan_terakhir.is_none_or(|t| kini - t >= Duration::from_secs(10)) {
            self.pelan_terakhir = Some(kini);
            self.pelan = Pelan {
                ram_c: self.keping.iter().map(|k| suhu(k.join("temp1_input"))).collect(),
                nvme_c: suhu(self.nvme.join("temp1_input")), lan_c: suhu(self.lan_suhu.join("temp1_input")),
                sisa: self.ssd.iter().map(|s| sisa_gb(s.titik.as_deref()?)).collect(),
            };
        }
        let mem = teks("/proc/meminfo");
        let beban = self.beban();
        let stat = teks("/proc/diskstats");
        let mut disk = vec![];
        for i in 0..self.ssd.len() {
            let blok = self.ssd[i].blok.clone();
            let s: Vec<&str> = stat.lines().map(|l| l.split_whitespace().collect::<Vec<_>>()).find(|v| v.get(2) == Some(&blok.as_str())).unwrap_or_default();
            let mb = |n: usize| s.get(n).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) / 2048.0;
            let (b, t) = (self.laju(&format!("{blok}r"), mb(5), kini), self.laju(&format!("{blok}w"), mb(9), kini));
            disk.push(Disk { nama: self.ssd[i].nama.clone(), isi: self.ssd[i].isi.into(), sisa_gb: self.pelan.sisa[i], baca: b, tulis: t, suhu: blok.starts_with("nvme").then_some(self.pelan.nvme_c) });
        }
        let io = teks("/proc/pressure/io").lines().next().and_then(|l| l.rsplit("total=").next()?.trim().parse::<f64>().ok()).unwrap_or(0.0);
        let masuk = teks("/proc/vmstat").lines().find_map(|l| l.strip_prefix("pswpin ")?.parse::<f64>().ok()).unwrap_or(0.0);
        let (rx, tx) = (baca(self.lan.join("statistics/rx_bytes")), baca(self.lan.join("statistics/tx_bytes")));
        let (g, a) = (self.kartu.clone(), self.gpu.clone());
        let mb = |n: &str| (baca(g.join(n)) / 1048576.0).trunc();
        Ukuran {
            cpu_c: suhu(self.cpu.join("temp1_input")),
            cpu_persen: beban.first().copied().flatten(),
            core: beban.iter().skip(1).map(|x| x.unwrap_or(0.0)).collect(),
            cpu_mhz: self.clock.iter().map(|c| (baca(c) / 1000.0).trunc()).fold(0.0, f64::max),
            kipas: baca(self.papan.join("fan2_input")),
            gpu_persen: baca(g.join("gpu_busy_percent")), gpu_c: suhu(a.join("temp1_input")), hotspot_c: suhu(a.join("temp2_input")),
            gpu_mem_c: suhu(a.join("temp3_input")), gpu_mhz: (baca(a.join("freq1_input")) / 1e6).trunc(), gpu_w: (baca(a.join("power1_average")) / 1e6).trunc(),
            gpu_kipas: baca(a.join("fan1_input")), vram_mb: mb("mem_info_vram_used"), vram_total_mb: self.vram_total,
            ram_game_mb: game.iter().map(|p| kunci_mb(&teks(p.join("status")), "VmRSS").trunc()).sum(),
            ram_bebas_mb: kunci_mb(&mem, "MemAvailable").trunc(), ram_total_mb: kunci_mb(&mem, "MemTotal").trunc(), ram_c: self.pelan.ram_c.clone(),
            swap_mb: (kunci_mb(&mem, "SwapTotal") - kunci_mb(&mem, "SwapFree")).trunc(),
            swap_masuk: self.laju("swap", masuk * 4096.0 / 1048576.0, kini),
            io_tunggu: (self.laju("io", io / 1e6, kini) * 100.0).min(100.0),
            nvme_c: self.pelan.nvme_c, disk,
            lan: Lan { aktif: teks(self.lan.join("operstate")).trim() == "up", suhu: self.pelan.lan_c, turun: self.laju("rx", rx * 8e-6, kini), naik: self.laju("tx", tx * 8e-6, kini) },
            ..Default::default()
        }
    }
}

fn sisa_gb(titik: &str) -> Option<f64> {
    let s = rustix::fs::statvfs(titik).ok()?;
    Some((s.f_bavail as f64 * s.f_frsize as f64 / 1e9).round())
}

/// Ikuti pesan kernel selama game jalan.
pub struct LogKernel {
    proses: Option<Child>,
    masuk: Receiver<String>,
}

impl Default for LogKernel {
    fn default() -> Self {
        let (kirim, masuk) = channel();
        let mut proses = Command::new("journalctl").args(["-kf", "-n0", "-o", "short", "--no-pager"]).env("LC_ALL", "C")
            .stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| eprintln!("log kernel tidak terbaca: {e}")).ok();
        if let Some(out) = proses.as_mut().and_then(|p| p.stdout.take()) {
            thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).try_for_each(|l| kirim.send(l)));
        }
        Self { proses, masuk }
    }
}

impl LogKernel {
    pub fn baru(&self) -> impl Iterator<Item = String> + '_ {
        self.masuk.try_iter()
    }
}

impl Drop for LogKernel {
    fn drop(&mut self) {
        if let Some(p) = &mut self.proses {
            let _ = p.kill();
            let _ = p.wait();
        }
    }
}
