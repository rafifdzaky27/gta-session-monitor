//! Garis-garis: riwayat 5 menit, penunjuk ke komponen, kabel layar, dan skala suhu.

use crate::gaya::*;
use gtk::{DrawingArea, cairo::{Context, Error, LineJoin, LinearGradient}, prelude::*};
use std::{cell::RefCell, rc::Rc};

type Titik = (f64, f64);

/// Area gambar yang isinya diganti lewat `isi`, dan hanya digambar ulang kalau isinya berubah.
#[derive(Clone)]
pub struct Lukisan<T> {
    pub area: DrawingArea,
    data: Rc<RefCell<T>>,
}

impl<T: PartialEq + 'static> Lukisan<T> {
    pub fn baru(w: i32, h: i32, awal: T, gambar: impl Fn(&Context, f64, f64, &T) -> Result<(), Error> + 'static) -> Self {
        let area = DrawingArea::builder().content_width(w).content_height(h).can_target(false).accessible_role(gtk::AccessibleRole::Presentation).build();
        let data = Rc::new(RefCell::new(awal));
        let d = data.clone();
        area.set_draw_func(move |_, cr, w, h| {
            let _ = gambar(cr, f64::from(w), f64::from(h), &d.borrow());
        });
        Self { area, data }
    }

    pub fn isi(&self, baru: T) {
        if *self.data.borrow() != baru {
            *self.data.borrow_mut() = baru;
            self.area.queue_draw();
        }
    }
}

/// 5 menit, tiap 2 detik.
const TITIK: usize = 150;

#[derive(Clone, PartialEq, Default)]
pub struct Riwayat {
    pub nilai: Vec<Option<f64>>,
    pub rentang: (f64, f64),
    pub batas: Option<f64>,
}

/// Garis riwayat, dengan daerah tipis di bawahnya kalau `isian`.
pub fn riwayat(w: i32, h: i32, tebal: f64, isian: bool) -> Lukisan<Riwayat> {
    Lukisan::baru(w, h, Riwayat::default(), move |cr, w, h, d| {
        let (lo, hi) = d.rentang;
        let y = |v: f64| h - ((v - lo) / (hi - lo)).clamp(0.0, 1.0) * (h - tebal) - tebal / 2.0;
        let x = |i: usize| (i + TITIK - d.nilai.len().min(TITIK)) as f64 / (TITIK - 1) as f64 * w;
        cr.set_line_join(LineJoin::Round);
        if let Some(b) = d.batas {
            sumber(cr, MERAH, 1.0);
            cr.set_line_width(1.5);
            cr.set_dash(&[2.0, 7.0], 0.0);
            cr.move_to(0.0, y(b));
            cr.line_to(w, y(b));
            cr.stroke()?;
            cr.set_dash(&[], 0.0);
        }
        let titik: Vec<(usize, f64)> = d.nilai.iter().enumerate().filter_map(|(i, v)| Some((i, (*v)?))).collect();
        // Celah lebih dari 3 langkah berarti menu atau loading, jangan disambung.
        for p in titik.chunk_by(|a, b| b.0 - a.0 <= 3) {
            let jalur = || p.iter().for_each(|(i, v)| cr.line_to(x(*i), y(*v)));
            if isian {
                cr.new_path();
                jalur();
                cr.line_to(x(p[p.len() - 1].0), h);
                cr.line_to(x(p[0].0), h);
                sumber(cr, TERANG, 0.14);
                cr.fill()?;
            }
            cr.new_path();
            jalur();
            sumber(cr, TERANG, 1.0);
            cr.set_line_width(tebal);
            cr.stroke()?;
        }
        Ok(())
    })
}

/// Garis tipis dari teks ke komponennya. Titiknya dalam koordinat papan.
pub fn penunjuk(titik: &'static [Titik], warna: Warna) -> (DrawingArea, crate::papan::Letak) {
    let (x0, y0, x1, y1) = kotak_titik(titik, 2.0);
    let l = Lukisan::baru((x1 - x0) as i32, (y1 - y0) as i32, (), move |cr, _, _, ()| {
        cr.translate(-x0, -y0);
        titik.iter().for_each(|p| cr.line_to(p.0, p.1));
        sumber(cr, warna, 1.0);
        cr.set_line_width(1.5);
        cr.stroke()
    });
    (l.area, crate::papan::kotak(x0, y0, x1 - x0, y1 - y0))
}

fn kotak_titik(t: &[Titik], tepi: f64) -> (f64, f64, f64, f64) {
    let (mut a, mut b) = (t[0], t[0]);
    for p in t {
        a = (a.0.min(p.0), a.1.min(p.1));
        b = (b.0.max(p.0), b.1.max(p.1));
    }
    ((a.0 - tepi).floor(), (a.1 - tepi).floor(), (b.0 + tepi).ceil(), (b.1 + tepi).ceil())
}

/// Tanda di kabel layar, dari colokan ke ujungnya.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tanda {
    Lancar,
    Patah,
    /// Belum ada datanya.
    Kosong,
}

/// Haluskan lalu potong jalur jadi titik-titik berjarak kurang lebih 2 piksel.
fn haluskan(t: &[Titik]) -> Vec<Titik> {
    let ambil = |i: isize| t[i.clamp(0, t.len() as isize - 1) as usize];
    let mut v = vec![];
    for i in 0..t.len() as isize - 1 {
        let (a, b, c, d) = (ambil(i - 1), ambil(i), ambil(i + 1), ambil(i + 2));
        let n = ((c.0 - b.0).hypot(c.1 - b.1) / 2.0).ceil().max(1.0) as usize;
        for j in 0..n {
            let s = j as f64 / n as f64;
            let f = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2.0 * b + (c - a) * s + (2.0 * a - 5.0 * b + 4.0 * c - d) * s * s + (3.0 * b - a - 3.0 * c + d) * s * s * s);
            v.push((f(a.0, b.0, c.0, d.0), f(a.1, b.1, c.1, d.1)));
        }
    }
    v.push(t[t.len() - 1]);
    v
}

/// Gambar potongan jalur dari jarak `dari` sampai `ke`.
fn ruas(cr: &Context, t: &[Titik], dari: f64, ke: f64) -> Result<(), Error> {
    let mut jarak = 0.0;
    cr.new_path();
    for p in t.windows(2) {
        let l = (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
        let di = |s: f64| { let k = ((s - jarak) / l.max(1e-9)).clamp(0.0, 1.0); (p[0].0 + (p[1].0 - p[0].0) * k, p[0].1 + (p[1].1 - p[0].1) * k) };
        if jarak + l >= dari && jarak <= ke {
            let (a, b) = (di(dari), di(ke));
            cr.line_to(a.0, a.1);
            cr.line_to(b.0, b.1);
        }
        jarak += l;
    }
    cr.stroke()
}

fn panjang(t: &[Titik]) -> f64 {
    t.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum()
}

/// Tanda-tanda di sepanjang kabel. Tiap tanda mengisi 55% bagiannya, dan yang patah dibiarkan kosong.
/// Tanpa tanda, kabelnya polos.
pub fn kabel(titik: &[Titik], tebal: f64) -> (Lukisan<Vec<Tanda>>, crate::papan::Letak) {
    let (x0, y0, x1, y1) = kotak_titik(titik, tebal);
    let jalur = haluskan(titik);
    let l = Lukisan::baru((x1 - x0) as i32, (y1 - y0) as i32, vec![], move |cr, _, _, d: &Vec<Tanda>| {
        cr.translate(-x0, -y0);
        cr.set_line_width(tebal);
        let s = panjang(&jalur) / d.len().max(1) as f64;
        for (i, t) in d.iter().enumerate().filter(|(_, t)| **t != Tanda::Patah) {
            sumber(cr, TERANG, if *t == Tanda::Lancar { 1.0 } else { 0.22 });
            ruas(cr, &jalur, i as f64 * s, (i as f64 + 0.55) * s)?;
        }
        Ok(())
    });
    (l, crate::papan::kotak(x0, y0, x1 - x0, y1 - y0))
}

/// Jeda di atas ini terasa patah.
pub const PATAH: f64 = 50.0;

pub fn hitch(kali: usize) -> String {
    match kali {
        0 => "no hitches".into(),
        1 => "1 hitch".into(),
        n => format!("{n} hitches"),
    }
}

/// 60 tanda untuk 5 menit terakhir, yang terbaru di depan.
pub fn tanda_live(jendela: &[f64]) -> Vec<Tanda> {
    let mut v: Vec<Tanda> = jendela.iter().rev().take(60).map(|j| if *j > PATAH { Tanda::Patah } else { Tanda::Lancar }).collect();
    v.resize(60, Tanda::Kosong);
    v
}

/// Kabel satu sesi, dibagi `bagian`: yang seperempat jendelanya atau lebih patah dibiarkan kosong.
/// Tidak ada tanda sama sekali kalau jedanya tidak tercatat.
pub fn tanda_sesi(s: &catatan_gta::model::Sesi, bagian: usize) -> Vec<Tanda> {
    let jeda: Vec<f64> = s.potongan.iter().filter_map(|p| p.2).collect();
    if jeda.is_empty() {
        return vec![];
    }
    let bagian = bagian.min(jeda.len());
    (0..bagian).map(|i| {
        let v = &jeda[i * jeda.len() / bagian..(i + 1) * jeda.len() / bagian];
        if v.iter().filter(|j| **j > PATAH).count() * 4 >= v.len() { Tanda::Patah } else { Tanda::Lancar }
    }).collect()
}

/// Kabel dari colokan sesi ke PC: selubung, isi, lalu garis-garis frame. Jalurnya dibuat oleh `jalur`.
pub fn kabel_sesi(cr: &Context, warna: Warna, jalur: impl Fn()) -> Result<(), Error> {
    for (w, tebal, putus) in [(0x050B0D, 15.0, &[][..]), (0x1E444A, 11.0, &[]), (warna, 5.0, &[6.0, 7.0])] {
        cr.new_path();
        jalur();
        sumber(cr, w, 1.0);
        cr.set_line_width(tebal);
        cr.set_dash(putus, 0.0);
        cr.stroke()?;
    }
    cr.set_dash(&[], 0.0);
    Ok(())
}

/// Lingkaran putus-putus: tempat colokan yang masih kosong.
pub fn colokan(besar: i32, warna: Warna, tebal: f64, putus: [f64; 2]) -> DrawingArea {
    Lukisan::baru(besar, besar, (), move |cr, w, _, ()| {
        cr.arc(w / 2.0, w / 2.0, (w - tebal) / 2.0, 0.0, std::f64::consts::TAU);
        sumber(cr, warna, 1.0);
        cr.set_line_width(tebal);
        cr.set_dash(&putus, 0.0);
        cr.stroke()
    }).area
}

/// Batang warna suhu: `(tempat, warna)`.
pub fn skala(w: i32, h: i32, warna: &'static [(f64, Warna)]) -> DrawingArea {
    Lukisan::baru(w, h, (), move |cr, w, _, ()| {
        let g = LinearGradient::new(0.0, 0.0, w, 0.0);
        for (t, c) in warna {
            let k = |s: u32| f64::from(c >> s & 255) / 255.0;
            g.add_color_stop_rgb(*t, k(16), k(8), k(0));
        }
        cr.set_source(&g)?;
        cr.paint()
    }).area
}
