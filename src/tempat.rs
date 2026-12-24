//! Masalah diringkas satu per jenis, lalu ditempelkan ke komponennya.

use crate::{dasar::jam, model::{Masalah, Tingkat}, terjemah::kali};
use jiff::civil::DateTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tempat {
    Cpu,
    Gpu,
    Vram,
    Ram,
    Ssd,
    DiskLain,
    Lan,
    Fps,
    /// Port USB, atau di bawah nama game untuk masalah yang tidak punya tempat lain.
    Atas,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Soal {
    pub tempat: Tempat,
    pub usb: bool,
    pub tingkat: Tingkat,
    pub aktif: bool,
    teks: String,
    pendek: String,
    rinci: String,
    kali: u32,
    mulai: DateTime,
    akhir: DateTime,
}

fn tempat(id: &str) -> Tempat {
    match id {
        "cpu" => Tempat::Cpu,
        "hotspot" | "berat" | "kernel-gpu" => Tempat::Gpu,
        "vram" => Tempat::Vram,
        "ram" | "ram_habis" | "swap" | "kernel-memori" => Tempat::Ram,
        "io" | "nvme" | "kernel-disk" => Tempat::Ssd,
        "ruang" | "kernel-sata" => Tempat::DiskLain,
        "kernel-lan" => Tempat::Lan,
        "patah" | "log" => Tempat::Fps,
        _ => Tempat::Atas,
    }
}

impl Soal {
    /// "now", "19:40", atau "19:24–19:32" dengan `sambung` di tengahnya.
    pub fn kapan(&self, sambung: &str) -> String {
        let (a, b) = (jam(self.mulai), jam(self.akhir));
        if self.aktif { "now".into() } else if a == b { b } else { format!("{a}{sambung}{b}") }
    }

    /// Satu baris: lengkap selama terjadi, pendek dan dengan jamnya sesudahnya.
    pub fn judul(&self, pendek: bool) -> String {
        if self.aktif && !pendek {
            return self.teks.clone();
        }
        let nama = self.pendek.clone() + &kali(self.kali as usize);
        if self.aktif { nama } else { format!("{nama}, {}", self.kapan("–")) }
    }

    /// Nama saja, untuk daftar yang menulis jamnya di kolom sendiri.
    pub fn nama(&self) -> String {
        self.pendek.clone() + &kali(self.kali as usize)
    }

    /// Untuk port LAN, yang namanya sudah tertulis di situ: "Hung 54 times".
    pub fn tanpa_lan(&self) -> String {
        let s = self.nama();
        s.strip_prefix("LAN ").map_or(s.clone(), |x| x[..1].to_uppercase() + &x[1..])
    }

    /// "19:40, back on its own"
    pub fn keterangan(&self) -> String {
        [self.kapan("–"), self.rinci.clone()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
    }
}

/// Satu baris per jenis, yang paling perlu dilihat di depan: sedang terjadi, lalu merah, lalu terbaru.
pub fn susun(masalah: &[Masalah]) -> Vec<Soal> {
    let mut v: Vec<Soal> = vec![];
    for m in masalah {
        // Suhu yang naik turun di sekitar batas bukan sekian kejadian, jadi hanya pesan kernel yang dihitung.
        let kernel = m.id.starts_with("kernel");
        let baru = Soal {
            tempat: tempat(&m.id), usb: m.id == "kernel-usb", tingkat: m.tingkat, aktif: m.aktif, teks: m.teks.clone(),
            pendek: if m.pendek.is_empty() { m.teks.split(',').next().unwrap_or_default().into() } else { m.pendek.clone() }, rinci: m.rinci.clone(),
            kali: if kernel { m.kali } else { 1 }, mulai: m.mulai, akhir: m.akhir,
        };
        match v.iter_mut().find(|s| s.teks == baru.teks) {
            Some(s) => {
                let (a, b) = if baru.akhir > s.akhir { (&baru, &*s) } else { (&*s, &baru) };
                *s = Soal { aktif: a.aktif || b.aktif, tingkat: a.tingkat.max(b.tingkat), kali: if kernel { a.kali + b.kali } else { 1 }, mulai: a.mulai.min(b.mulai), ..a.clone() };
            }
            None => v.push(baru),
        }
    }
    v.sort_by_key(|s| std::cmp::Reverse((s.aktif, s.tingkat, s.akhir)));
    v
}

#[cfg(test)]
mod uji {
    use super::*;

    fn m(id: &str, teks: &str, tingkat: Tingkat, menit: [i8; 2], kali: u32, aktif: bool) -> Masalah {
        let t = |m| jiff::civil::date(2026, 12, 23).at(19, m, 0, 0);
        Masalah { id: id.into(), tingkat, teks: teks.into(), pendek: String::new(), rinci: String::new(), mulai: t(menit[0]), akhir: t(menit[1]), kali, aktif }
    }

    #[test]
    fn yang_terjadi_sekarang_lalu_yang_merah() {
        let v = susun(&[
            m("kernel-usb", "DualSense disconnected", Tingkat::Kuning, [40, 40], 1, false),
            m("kernel-lan", "LAN hung", Tingkat::Merah, [30, 32], 20, false),
            m("cpu", "CPU is running hot", Tingkat::Kuning, [50, 51], 1, true),
            m("kernel-lan", "LAN hung", Tingkat::Merah, [24, 26], 34, false),
        ]);
        assert_eq!(v.iter().map(|s| s.tempat).collect::<Vec<_>>(), [Tempat::Cpu, Tempat::Lan, Tempat::Atas]);
        assert_eq!((v[0].judul(false).as_str(), v[1].tanpa_lan().as_str(), v[1].kapan(" to ").as_str()), ("CPU is running hot", "Hung 54 times", "19:24 to 19:32"));
        assert_eq!((v[2].usb, v[2].keterangan().as_str()), (true, "19:40"));
    }

    #[test]
    fn yang_sudah_lewat_diberi_jam() {
        assert_eq!(susun(&[m("cpu", "CPU is hot", Tingkat::Kuning, [10, 12], 3, false)])[0].judul(false), "CPU is hot, 19:10–19:12");
    }
}
