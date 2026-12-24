//! Ikuti log PengVIn yang sedang ditulis.

use crate::dasar::{JEDA_TIDUR, angka, detik, jeda_terlama, polos, waktu_log};
use jiff::civil::DateTime;
use std::{collections::VecDeque, fs::{self, File}, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

#[derive(Default)]
pub struct LogLive {
    berkas: PathBuf,
    posisi: u64,
    sisa: Vec<u8>,
    pub menu: bool,
    tepi: Option<DateTime>,
    fps: Option<(DateTime, f64)>,
    layar: Option<(DateTime, f64)>,
    jeda: Option<(DateTime, f64)>,
    jendela: VecDeque<(DateTime, f64)>,
}

/// 5 menit, satu jendela tiap 5 detik.
const JENDELA: usize = 60;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Angka {
    pub fps: Option<f64>,
    pub layar: Option<f64>,
    pub jeda: Option<f64>,
    pub menu: bool,
}

impl LogLive {
    /// Baca tambahan log sejak terakhir. Angka yang lebih tua dari 12 detik dianggap basi.
    pub fn ikuti(&mut self, runs: &Path, kini: DateTime) -> Angka {
        if self.tambah(runs).is_none() {
            return Angka::default();
        }
        let segar = |x: Option<(DateTime, f64)>| x.filter(|(t, _)| !self.menu && detik(kini, *t) <= 12.0).map(|x| x.1);
        Angka { fps: segar(self.fps), layar: segar(self.layar), jeda: segar(self.jeda), menu: self.menu }
    }

    fn tambah(&mut self, runs: &Path) -> Option<()> {
        let f = fs::canonicalize(runs.join("last.log")).ok()?;
        let mut b = File::open(&f).ok()?;
        if f != self.berkas || b.metadata().ok()?.len() < self.posisi {
            *self = Self { berkas: f, ..Self::default() };
        }
        b.seek(SeekFrom::Start(self.posisi)).ok()?;
        self.posisi += b.read_to_end(&mut self.sisa).ok()? as u64;
        let utuh = self.sisa.iter().rposition(|c| *c == b'\n').map_or(0, |i| i + 1);
        let baru: Vec<u8> = self.sisa.drain(..utuh).collect();
        for l in String::from_utf8_lossy(&baru).lines() {
            self.baris(l);
        }
        Some(())
    }

    pub fn baris(&mut self, l: &str) {
        let (menu, gpu, layar) = (l.contains("frontend_menu"), l.contains("title frame GPU work"), l.contains("last 5 s of paced presents"));
        if !(menu || gpu || layar) {
            return;
        }
        let l = polos(l);
        let Some(t) = waktu_log(&l) else { return };
        if menu {
            self.menu = l.contains("in_menu=true");
            self.tepi = Some(t);
            (self.fps, self.layar, self.jeda) = (None, None, None);
        } else if self.tepi.is_some_and(|x| detik(t, x) < 5.0) {
            // Jendela 5 detik ini masih bercampur dengan menu.
        } else if gpu {
            self.fps = angka(&l, "frames").map(|n| (t, n / 5.0));
        } else {
            self.layar = angka(&l, "presents").map(|n| (t, n / 5.0));
            self.jeda = jeda_terlama(&l).filter(|j| *j > 0.0 && *j < JEDA_TIDUR).map(|j| (t, j));
            // Log yang dibaca dari awal bisa mulai saat menu masih terbuka.
            if let Some(j) = self.jeda.filter(|_| !self.menu) {
                self.jendela.push_back(j);
                if self.jendela.len() > JENDELA {
                    self.jendela.pop_front();
                }
            }
        }
    }

    /// Jeda terlama tiap jendela dalam 5 menit terakhir.
    pub fn jendela(&self, kini: DateTime) -> Vec<f64> {
        self.jendela.iter().filter(|x| detik(kini, x.0) <= 5.0 * JENDELA as f64 + 10.0).map(|x| x.1).collect()
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use jiff::ToSpan;

    #[test]
    fn jendela_sekali_per_baris_dan_menu_tidak_ikut() {
        let mut l = LogLive::default();
        let awal: DateTime = "2026-12-23T12:00:00".parse().unwrap();
        let waktu = |d: i64| (awal + d.seconds()).strftime("%Y-%m-%dT%H:%M:%SZ").to_string();
        let gambar = |d: i64, ms: f64| format!(r#"{} INFO last 5 s of paced presents on_screen_gaps_ms="16.7 [12.1, {ms}]" presents=299"#, waktu(d));
        for i in 0..70 {
            l.baris(&gambar(i * 5, if i == 69 { 118.0 } else { 40.0 }));
        }
        let kini = waktu_log(&waktu(350)).unwrap();
        let v = l.jendela(kini);
        assert_eq!((v.len(), v[59], v[58]), (60, 118.0, 40.0));
        l.baris(&format!(r#"{} INFO event="frontend_menu" in_menu=true"#, waktu(351)));
        l.baris(&gambar(360, 900.0));
        assert_eq!(l.jendela(kini).last(), Some(&118.0));
        // Setelah lama di menu, jendela lama tidak lagi termasuk 5 menit terakhir.
        assert!(l.jendela(kini + 10.minutes()).is_empty());
    }
}
