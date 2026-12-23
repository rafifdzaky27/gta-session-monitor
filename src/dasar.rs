//! Lokasi berkas dan fungsi kecil yang dipakai semua bagian.

use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use std::{env, fs, io, path::{Path, PathBuf}};

/// Di atas ini game dijeda atau layar terkunci, bukan patah.
pub const JEDA_TIDUR: f64 = 5000.0;

pub struct Lokasi {
    pub data: PathBuf,
    pub live: PathBuf,
    pub runs: PathBuf,
    pub saves: PathBuf,
    /// Folder yang berisi folder pemakai Windows, untuk log Vodka.
    pub windows: PathBuf,
}

impl Lokasi {
    pub fn baku() -> Self {
        let rumah = PathBuf::from(env::var_os("HOME").unwrap_or_default());
        let runtime = env::var_os("XDG_RUNTIME_DIR").map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
        let ganti = |nama: &str, baku: PathBuf| env::var_os(nama).map_or(baku, PathBuf::from);
        Self {
            data: ganti("CATATAN_GTA_DATA", rumah.join(".local/share/catatan-gta")),
            live: ganti("CATATAN_GTA_LIVE", runtime.join("catatan-gta")),
            runs: ganti("CATATAN_GTA_RUNS", rumah.join(".local/state/PengVIn/runs")),
            saves: rumah.join(".local/share/PengVIn/saves"),
            windows: PathBuf::from("/mnt/windows-c/Users"),
        }
    }
    pub fn sesi(&self) -> PathBuf {
        self.data.join("sesi")
    }
    pub fn sensor(&self) -> PathBuf {
        self.data.join("sensor")
    }
    pub fn siapkan(&self) -> io::Result<()> {
        [self.sesi(), self.sensor(), self.live.clone()].iter().try_for_each(fs::create_dir_all)
    }
}

/// Tulis lewat berkas sementara, supaya pembaca tidak pernah melihat isi setengah jadi.
pub fn tulis(path: &Path, isi: &str) -> io::Result<()> {
    let mut nama = path.file_name().unwrap_or_default().to_owned();
    nama.push(".tmp");
    let tmp = path.with_file_name(nama);
    fs::write(&tmp, isi)?;
    fs::rename(tmp, path)
}

/// Isi folder, terurut nama. Folder yang tidak ada dianggap kosong.
pub fn isi_folder(path: &Path) -> Vec<PathBuf> {
    let mut v: Vec<_> = fs::read_dir(path).into_iter().flatten().flatten().map(|e| e.path()).collect();
    v.sort();
    v
}

pub fn nama(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or_default()
}

pub fn urut(v: &[f64]) -> Vec<f64> {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v
}

pub fn median(v: &[f64]) -> Option<f64> {
    let v = urut(v);
    let n = v.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(v[n / 2]),
        _ => Some((v[n / 2 - 1] + v[n / 2]) / 2.0),
    }
}

pub fn persentil(v: &[f64], p: f64) -> Option<f64> {
    let v = urut(v);
    v.get(((v.len() as f64 * p) as usize).min(v.len().saturating_sub(1))).copied()
}

pub fn maks(v: impl IntoIterator<Item = f64>) -> Option<f64> {
    v.into_iter().max_by(f64::total_cmp)
}

pub fn bulat(x: f64, desimal: usize) -> f64 {
    format!("{x:.desimal$}").parse().unwrap_or(x)
}

pub fn sekarang() -> DateTime {
    jiff::ZonedDateTime::now().datetime()
}

pub fn detik(a: DateTime, b: DateTime) -> f64 {
    a.duration_since(b).as_secs_f64()
}

pub fn lokal(ts: Timestamp) -> DateTime {
    ts.to_zoned_datetime(TimeZone::system()).datetime()
}

pub fn jam(t: DateTime) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

/// Waktu UTC di awal baris log jadi waktu lokal, sampai ketelitian detik.
pub fn waktu_log(baris: &str) -> Option<DateTime> {
    let t: DateTime = baris.get(..19)?.parse().ok()?;
    Some(lokal(t.to_zoned_datetime(TimeZone::UTC).ok()?.timestamp()))
}

/// Buang kode warna terminal.
pub fn polos(l: &str) -> String {
    let (mut hasil, mut sisa) = (String::with_capacity(l.len()), l);
    while let Some(i) = sisa.find("\x1b[") {
        hasil.push_str(&sisa[..i]);
        let ekor = &sisa[i + 2..];
        match ekor.find(|c: char| !(c.is_ascii_digit() || c == ';')) {
            Some(j) if ekor[j..].starts_with('m') => sisa = &ekor[j + 1..],
            _ => {
                hasil.push_str("\x1b[");
                sisa = ekor;
            }
        }
    }
    hasil.push_str(sisa);
    hasil
}

/// Teks setelah `kunci=` di baris log.
pub fn medan<'a>(l: &'a str, kunci: &str) -> Option<&'a str> {
    let mut dari = 0;
    while let Some(i) = l[dari..].find(kunci).map(|i| i + dari) {
        let akhir = i + kunci.len();
        let batas = l[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if batas && l[akhir..].starts_with('=') {
            return Some(&l[akhir + 1..]);
        }
        dari = akhir;
    }
    None
}

/// Angka di awal teks.
pub fn angka_awal(s: &str) -> Option<f64> {
    let n = s.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(s.len());
    s[..n].parse().ok()
}

pub fn angka(l: &str, kunci: &str) -> Option<f64> {
    angka_awal(medan(l, kunci)?)
}

/// Jeda terlama dari `on_screen_gaps_ms="rata [min, maks]"`.
pub fn jeda_terlama(l: &str) -> Option<f64> {
    angka_awal(medan(l, "on_screen_gaps_ms")?.split_once(", ")?.1)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn baca_baris_log() {
        let l = polos("2026-12-22T14:53:49.1Z \x1b[32m INFO\x1b[0m title frame GPU work frames=150 gpu_busy_per_frame_ms=31.5");
        assert_eq!(angka(&l, "frames"), Some(150.0));
        assert_eq!(angka(&l, "gpu_busy_per_frame_ms"), Some(31.5));
        assert_eq!(angka(&l, "busy_per_frame_ms"), None);
        assert!(!l.contains('\x1b'));
        assert_eq!(jeda_terlama(r#"on_screen_gaps_ms="16.71 [12.12, 48.18]" presents=299"#), Some(48.18));
    }

    #[test]
    fn statistik() {
        assert_eq!(median(&[3.0, 1.0, 2.0, 4.0]), Some(2.5));
        assert_eq!(median(&[]), None);
        assert_eq!(persentil(&[5.0, 1.0, 3.0], 0.05), Some(1.0));
        assert_eq!(bulat(29.25, 1), 29.2);
    }
}
