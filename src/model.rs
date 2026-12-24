//! Bentuk data yang disimpan dan yang dikirim ke tampilan.

use jiff::civil::DateTime;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tingkat {
    Kuning,
    Merah,
}

/// Jendela 5 detik gameplay.
#[derive(Clone, Debug)]
pub struct Potong {
    pub t: DateTime,
    pub fps: f64,
    pub jeda: Option<f64>,
    pub layar: Option<f64>,
}

/// Satu baris catatan sensor.
#[derive(Clone, Debug)]
pub struct Sampel {
    pub t: DateTime,
    pub ram_game_mb: f64,
    pub swap_mb: f64,
    pub vram_mb: f64,
    pub gpu_persen: f64,
    /// Suhu edge. Tidak ada di catatan sensor yang lama.
    pub gpu_c: Option<f64>,
    pub hotspot_c: f64,
    pub gpu_w: f64,
    pub cpu_c: f64,
    pub cpu_mhz: f64,
    pub kipas: f64,
    pub cpu_persen: f64,
    pub nvme_c: f64,
    pub io_tunggu: f64,
    pub swap_masuk: f64,
}

/// `[menit, fps, jeda terlama ms, fps di layar]`
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Titik(pub f64, pub f64, pub Option<f64>, pub Option<f64>);

/// `[menit, cpu °C, hotspot °C, gpu %, ram game MB, vram MB, kipas RPM, cpu %, cpu MHz, gpu W]`
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TitikSensor(pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64, pub f64);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ringkas {
    pub menit: f64,
    pub fps: Option<f64>,
    pub fps_rata: Option<f64>,
    pub fps_rendah: Option<f64>,
    pub layar: Option<f64>,
    /// Persen waktu main dengan jeda di atas 50 ms.
    pub patah: Option<f64>,
    pub patah_parah: Option<f64>,
    pub jeda_maks: Option<f64>,
    pub cpu: Option<f64>,
    pub cpu_maks: Option<f64>,
    pub hotspot_maks: Option<f64>,
    pub edge_maks: Option<f64>,
    pub vram_maks: Option<f64>,
    pub ram_maks: Option<f64>,
    pub kipas: Option<f64>,
    pub swap_maks: Option<f64>,
    pub nvme_maks: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kejadian {
    pub id: String,
    pub tingkat: Tingkat,
    pub teks: String,
    /// Jam atau keterangan pendek, ditulis di bawah `teks`.
    #[serde(default)]
    pub rinci: String,
}

/// Sekumpulan jeda yang berdekatan, dan apa yang terukur pada saat yang sama.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Momen {
    pub mulai: f64,
    pub selesai: f64,
    pub jam: String,
    pub jeda: f64,
    pub kali: u32,
    pub fps: f64,
    pub tanda: Vec<String>,
    pub sensor: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sesi {
    pub id: String,
    pub port: String,
    pub versi: Option<String>,
    pub mulai: DateTime,
    pub selesai: DateTime,
    pub pemain: Option<String>,
    pub setting: Map<String, Value>,
    #[serde(default)]
    pub diubah: Vec<String>,
    pub ringkas: Ringkas,
    pub kejadian: Vec<Kejadian>,
    pub momen: Vec<Momen>,
    pub potongan: Vec<Titik>,
    pub sensor: Vec<TitikSensor>,
}

// ---------- saat main ----------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Disk {
    pub nama: String,
    pub isi: String,
    pub sisa_gb: Option<f64>,
    pub baca: f64,
    pub tulis: f64,
    pub suhu: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Lan {
    pub aktif: bool,
    pub suhu: f64,
    pub turun: f64,
    pub naik: f64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ukuran {
    pub fps: Option<f64>,
    pub layar: Option<f64>,
    pub jeda: Option<f64>,
    pub menu: bool,
    pub cpu_c: f64,
    pub cpu_persen: Option<f64>,
    pub core: Vec<f64>,
    pub cpu_mhz: f64,
    pub kipas: f64,
    pub gpu_persen: f64,
    pub gpu_c: f64,
    pub hotspot_c: f64,
    pub gpu_mem_c: f64,
    pub gpu_mhz: f64,
    pub gpu_w: f64,
    pub gpu_kipas: f64,
    pub vram_mb: f64,
    pub vram_total_mb: f64,
    pub ram_game_mb: f64,
    pub ram_bebas_mb: f64,
    pub ram_total_mb: f64,
    pub ram_c: Vec<f64>,
    pub swap_mb: f64,
    pub swap_masuk: f64,
    pub io_tunggu: f64,
    pub nvme_c: f64,
    pub disk: Vec<Disk>,
    pub lan: Lan,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Masalah {
    pub id: String,
    pub tingkat: Tingkat,
    pub teks: String,
    /// Versi yang muat di satu baris strip.
    #[serde(default)]
    pub pendek: String,
    pub rinci: String,
    pub mulai: DateTime,
    pub akhir: DateTime,
    pub kali: u32,
    pub aktif: bool,
}

/// `[fps, fps di layar, cpu °C, hotspot °C, cpu %, gpu %]` tiap 2 detik.
pub type Jejak = [Option<f64>; 6];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Live {
    /// Detik Unix saat ditulis.
    pub t: i64,
    pub main: bool,
    pub mulai: Option<i64>,
    pub kini: Ukuran,
    pub jejak: Vec<Jejak>,
    /// Jeda terlama (ms) tiap 5 detik main, terlama di depan, paling banyak 5 menit. Menu tidak ikut.
    #[serde(default)]
    pub jendela: Vec<f64>,
    pub masalah: Vec<Masalah>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keadaan {
    #[default]
    Menunggu,
    Mencatat,
    Mengolah,
    Selesai,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub keadaan: Keadaan,
    /// Sesi yang baru selesai.
    pub hasil: Option<String>,
    pub gagal: Option<String>,
}

// ---------- pilihan pemakai ----------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Penuh,
    Ringkas,
}

/// Gambar PC yang dipakai di semua jendela.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PilihanPc {
    #[default]
    Ai,
    Mb530p,
}

/// Bagian gambar yang diberi warna suhu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Panas {
    /// Hanya CPU atau GPU yang sedang panas.
    #[default]
    Auto,
    Mati,
    Pc,
    Semua,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Catatan {
    pub rasa: Vec<String>,
    pub teks: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pengguna {
    pub layar_otomatis: bool,
    pub mode: Mode,
    pub patokan: Option<String>,
    pub pc: PilihanPc,
    pub panas: Panas,
    pub catatan: BTreeMap<String, Catatan>,
}

impl Default for Pengguna {
    fn default() -> Self {
        Self { layar_otomatis: true, mode: Mode::Penuh, patokan: None, pc: PilihanPc::Ai, panas: Panas::Auto, catatan: BTreeMap::new() }
    }
}
