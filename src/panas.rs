//! Bagian PC mana yang diberi warna panas, dan suhu yang dipakai untuk mewarnainya.

use crate::{heat::{AIR, Look, Temps}, model::{Panas, Ringkas, Ukuran}};

/// Mulai berwarna di `MULAI`, kembali jadi foto di bawah `SELESAI`, supaya tidak berkedip.
pub const MULAI: f64 = 85.0;
const SELESAI: f64 = 82.0;

/// CPU dan GPU yang sedang tampil panas di pilihan Auto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Termal {
    pub cpu: bool,
    pub gpu: bool,
}

/// Kelipatan 2 °C: bedanya tidak terlihat, dan gambarnya jauh lebih jarang dihitung ulang.
fn bulat(c: f64) -> f32 {
    if c > 0.0 { ((c / 2.0).round() * 2.0) as f32 } else { AIR }
}

/// Suhu semua bagian. Sensor yang tidak ada dianggap dingin.
fn suhu(k: &Ukuran) -> Temps {
    let ram = |i: usize| bulat(k.ram_c.get(i).copied().unwrap_or(0.0));
    Temps { cpu: bulat(k.cpu_c), gpu_hotspot: bulat(k.hotspot_c), gpu_edge: bulat(k.gpu_c), ram: [ram(0), ram(1)], ssd: bulat(k.nvme_c), lan: bulat(k.lan.suhu) }
}

/// Suhu tertinggi satu sesi. Edge tidak tercatat di sesi lama, jadi hotspot yang dipakai.
pub fn puncak(r: &Ringkas) -> Temps {
    let c = |x: Option<f64>| x.map_or(AIR, |x| x.round() as f32);
    Temps { cpu: c(r.cpu_maks), gpu_hotspot: c(r.hotspot_maks), gpu_edge: c(r.edge_maks.or(r.hotspot_maks)), ssd: c(r.nvme_maks), ..Temps::COLD }
}

impl Termal {
    pub fn perbarui(&mut self, k: &Ukuran, pilih: Panas) -> (Temps, Look) {
        let panas = |tadi: bool, c: f64| c >= if tadi { SELESAI } else { MULAI };
        *self = Self { cpu: panas(self.cpu, k.cpu_c), gpu: panas(self.gpu, k.hotspot_c) };
        let t = suhu(k);
        match pilih {
            Panas::Mati => (Temps::COLD, Look::Off),
            Panas::Pc => (t, Look::Pc),
            Panas::Semua => (t, Look::All),
            Panas::Auto => {
                // Yang tidak tampil disamakan, supaya perubahannya tidak memicu gambar ulang.
                let batas = MULAI as f32;
                let cpu = if self.cpu { t.cpu.max(batas) } else { AIR };
                let (gpu_hotspot, gpu_edge) = if self.gpu { (t.gpu_hotspot.max(batas), t.gpu_edge) } else { (AIR, AIR) };
                (Temps { cpu, gpu_hotspot, gpu_edge, ..Temps::COLD }, Look::HotParts(batas))
            }
        }
    }

    /// Ada warna panas di layar.
    pub fn berwarna(&self, pilih: Panas) -> bool {
        match pilih {
            Panas::Mati => false,
            Panas::Auto => self.cpu || self.gpu,
            _ => true,
        }
    }

    /// Angka CPU menimpa pendinginnya: gelap di atas warna panas yang terang, selain itu terang.
    pub fn cpu_gelap(&self, pilih: Panas, cpu_c: f64, batas: f64) -> bool {
        cpu_c >= batas && match pilih {
            Panas::Mati => false,
            Panas::Auto => self.cpu,
            _ => true,
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    fn k(cpu_c: f64, hotspot_c: f64) -> Ukuran {
        Ukuran { cpu_c, hotspot_c, gpu_c: 70.0, ..Ukuran::default() }
    }

    #[test]
    fn auto_tidak_berkedip_di_sekitar_batas() {
        let mut t = Termal::default();
        let cpu: Vec<bool> = [84.9, 85.0, 83.0, 82.0, 81.9, 84.0].iter().map(|c| { t.perbarui(&k(*c, 60.0), Panas::Auto); t.cpu }).collect();
        assert_eq!(cpu, [false, true, true, true, false, false]);
    }

    #[test]
    fn auto_hanya_mewarnai_yang_panas() {
        let mut t = Termal::default();
        t.perbarui(&k(90.0, 60.0), Panas::Auto);
        let (s, l) = t.perbarui(&k(83.0, 60.0), Panas::Auto);
        // Masih tampil panas di 83 °C, jadi suhunya tidak boleh di bawah batas gambar.
        assert_eq!((s.cpu, s.gpu_hotspot, l), (85.0, AIR, Look::HotParts(85.0)));
        assert!(t.berwarna(Panas::Auto) && !t.berwarna(Panas::Mati));
        assert!(t.cpu_gelap(Panas::Auto, 83.0, 75.0) && !t.cpu_gelap(Panas::Auto, 83.0, 90.0) && !t.cpu_gelap(Panas::Mati, 95.0, 75.0));
    }

    #[test]
    fn sensor_yang_tidak_ada_dianggap_dingin() {
        assert_eq!(Termal::default().perbarui(&Ukuran::default(), Panas::Semua), (Temps::COLD, Look::All));
    }
}
