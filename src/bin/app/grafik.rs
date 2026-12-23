//! Grafik garis, batang, dan perbandingan. Digambar dengan cairo, tanpa GPU.

use catatan_gta::banding::angka;
use gtk::{DrawingArea, cairo::{Context, Error, FontSlant, FontWeight}, prelude::*};
use std::{cell::RefCell, f64::consts::PI, rc::Rc};

pub type Warna = (f64, f64, f64);
const fn hex(w: u32) -> Warna {
    ((w >> 16) as f64 / 255.0, (w >> 8 & 255) as f64 / 255.0, (w & 255) as f64 / 255.0)
}
pub const FPS: Warna = hex(0x3ddc84);
pub const CPU: Warna = hex(0x4da3ff);
pub const GPU: Warna = hex(0xff6b57);
pub const RAM: Warna = hex(0xb18cff);
pub const VRAM: Warna = hex(0xff7ac0);
pub const LAMA: Warna = hex(0x8a939e);
const ALUR: Warna = hex(0x2b3038);
const TULISAN: Warna = hex(0xa3abb5);

#[derive(Clone)]
pub struct Garis {
    pub nama: &'static str,
    pub warna: Warna,
    pub tebal: f64,
    /// Kepekatan garis dan daerah di bawahnya.
    pub pekat: (f64, f64),
    pub titik: Vec<(f64, f64)>,
}

#[derive(Clone, Default)]
pub struct Isi {
    pub garis: Vec<Garis>,
    pub x: f64,
    pub y: (f64, f64),
    pub log: bool,
    /// Bagian atas kartu yang disisakan untuk tulisan, 0 sampai 1.
    pub mulai: f64,
    pub tanda: Vec<f64>,
    pub batas: Option<f64>,
    pub sumbu_x: Vec<(f64, String)>,
    pub satuan: &'static str,
    pub huruf: f64,
}

#[derive(Clone)]
pub struct Grafik {
    pub area: DrawingArea,
    data: Rc<RefCell<Isi>>,
}

impl Grafik {
    pub fn baru(lebar: i32, tinggi: i32) -> Self {
        let area = DrawingArea::builder().content_width(lebar).content_height(tinggi).build();
        let data = Rc::new(RefCell::new(Isi::default()));
        let tunjuk = Rc::new(RefCell::new(None::<f64>));
        let (d, t) = (data.clone(), tunjuk.clone());
        area.set_draw_func(move |_, cr, w, h| {
            let _ = gambar(cr, w as f64, h as f64, &d.borrow(), *t.borrow());
        });
        let gerak = gtk::EventControllerMotion::new();
        let (a, t) = (area.clone(), tunjuk.clone());
        gerak.connect_motion(move |_, x, _| {
            *t.borrow_mut() = Some(x);
            a.queue_draw();
        });
        let a = area.clone();
        gerak.connect_leave(move |_| {
            *tunjuk.borrow_mut() = None;
            a.queue_draw();
        });
        area.add_controller(gerak);
        Self { area, data }
    }

    pub fn isi(&self, isi: Isi) {
        *self.data.borrow_mut() = isi;
        self.area.queue_draw();
    }
}

fn warna(cr: &Context, w: Warna, pekat: f64) {
    cr.set_source_rgba(w.0, w.1, w.2, pekat);
}

fn huruf(cr: &Context, besar: f64, tebal: bool) {
    cr.select_font_face("Adwaita Sans", FontSlant::Normal, if tebal { FontWeight::Bold } else { FontWeight::Normal });
    cr.set_font_size(besar);
}

fn lebar(cr: &Context, s: &str) -> f64 {
    cr.text_extents(s).map_or(0.0, |e| e.x_advance())
}

fn kotak(cr: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    cr.new_sub_path();
    cr.arc(x + w - r, y + r, r, -PI / 2.0, 0.0);
    cr.arc(x + w - r, y + h - r, r, 0.0, PI / 2.0);
    cr.arc(x + r, y + h - r, r, PI / 2.0, PI);
    cr.arc(x + r, y + r, r, PI, PI * 1.5);
    cr.close_path();
}

fn gambar(cr: &Context, w: f64, h: f64, d: &Isi, tunjuk: Option<f64>) -> Result<(), Error> {
    if d.garis.is_empty() {
        return Ok(());
    }
    let hrf = if d.huruf > 0.0 { d.huruf } else { 13.0 };
    huruf(cr, hrf, false);
    let atas = h * d.mulai + 3.0;
    let dasar = if d.sumbu_x.is_empty() { h } else { h - hrf * 2.0 };
    let skala = |y: f64| if d.log { y.max(1.0).log10() } else { y };
    let (lo, hi) = (skala(d.y.0), skala(d.y.1));
    let px = |x: f64| x / d.x.max(1e-9) * w;
    let py = |y: f64| atas + (1.0 - ((skala(y) - lo) / (hi - lo)).clamp(0.0, 1.0)) * (dasar - atas);

    cr.set_line_width(1.0);
    for t in &d.tanda {
        warna(cr, ALUR, 1.0);
        let y = py(*t).round() + 0.5;
        cr.move_to(0.0, y);
        cr.line_to(w, y);
        cr.stroke()?;
    }
    cr.set_line_join(gtk::cairo::LineJoin::Round);
    for g in &d.garis {
        // Celah lebih dari 3 langkah berarti menu atau loading, jangan disambung.
        for p in g.titik.chunk_by(|a, b| b.0 - a.0 <= 3.0) {
            let jalur = || for (x, y) in p { cr.line_to(px(*x), py(*y)) };
            if g.pekat.1 > 0.0 {
                cr.new_path();
                jalur();
                cr.line_to(px(p[p.len() - 1].0), dasar);
                cr.line_to(px(p[0].0), dasar);
                warna(cr, g.warna, g.pekat.1);
                cr.fill()?;
            }
            cr.new_path();
            jalur();
            cr.set_line_width(g.tebal);
            warna(cr, g.warna, g.pekat.0);
            cr.stroke()?;
        }
    }
    if let Some(b) = d.batas {
        cr.set_line_width(1.0);
        warna(cr, TULISAN, 0.7);
        cr.set_dash(&[5.0, 5.0], 0.0);
        let y = py(b).round() + 0.5;
        cr.move_to(0.0, y);
        cr.line_to(w, y);
        cr.stroke()?;
        cr.set_dash(&[], 0.0);
    }
    warna(cr, TULISAN, 1.0);
    for t in d.tanda.iter().filter(|t| **t > d.y.0) {
        let s = angka(*t, 0);
        cr.move_to(w - lebar(cr, &s) - 10.0, py(*t) - hrf * 0.35);
        cr.show_text(&s)?;
    }
    for (x, s) in &d.sumbu_x {
        let l = lebar(cr, s);
        cr.move_to((px(*x) - l / 2.0).clamp(14.0, (w - l - 14.0).max(14.0)), h - hrf * 0.7);
        cr.show_text(s)?;
    }
    let Some(t) = tunjuk.map(|t| (t / w * d.x).round()).filter(|_| !d.satuan.is_empty()) else { return Ok(()) };
    let nilai: Vec<String> = d.garis.iter().rev().filter_map(|g| g.titik.iter().find(|p| (p.0 - t).abs() < 0.5).map(|p| format!("{} {} {}", g.nama, angka(p.1, 1), d.satuan))).collect();
    if nilai.is_empty() {
        return Ok(());
    }
    warna(cr, TULISAN, 0.8);
    cr.set_line_width(1.0);
    cr.move_to(px(t).round() + 0.5, atas);
    cr.line_to(px(t).round() + 0.5, dasar);
    cr.stroke()?;
    let s = nilai.join("   ");
    let (l, t_kotak) = (lebar(cr, &s) + hrf * 1.6, hrf * 2.1);
    let x = (px(t) - l / 2.0).clamp(6.0, (w - l - 6.0).max(6.0));
    warna(cr, hex(0x0f1115), 0.95);
    kotak(cr, x, atas, l, t_kotak, 8.0);
    cr.fill()?;
    warna(cr, hex(0xffffff), 1.0);
    cr.move_to(x + hrf * 0.8, atas + hrf * 1.4);
    cr.show_text(&s)
}

/// Batang kecil: tegak untuk beban tiap core, atau satu batang mendatar untuk isi memori.
#[derive(Clone)]
pub struct Batang {
    pub area: DrawingArea,
    nilai: Rc<RefCell<Vec<f64>>>,
}

impl Batang {
    pub fn baru(l: i32, t: i32, w: Warna, tegak: bool) -> Self {
        let area = DrawingArea::builder().content_width(l).content_height(t).hexpand(!tegak).build();
        let nilai = Rc::new(RefCell::new(Vec::<f64>::new()));
        let n = nilai.clone();
        area.set_draw_func(move |_, cr, l, t| {
            let (l, t, v) = (l as f64, t as f64, n.borrow());
            let sel = if tegak { (l + 4.0) / v.len().max(1) as f64 } else { l };
            for (i, x) in v.iter().enumerate() {
                let (x, kiri) = ((x / 100.0).clamp(0.0, 1.0), i as f64 * sel);
                let lebar = if tegak { sel - 4.0 } else { l };
                let r = if tegak { 3.0 } else { t / 2.0 };
                warna(cr, ALUR, 1.0);
                kotak(cr, kiri, 0.0, lebar, t, r);
                let _ = cr.fill();
                warna(cr, w, 1.0);
                if tegak { kotak(cr, kiri, t * (1.0 - x), lebar, t * x, r) } else { kotak(cr, 0.0, 0.0, l * x, t, r) }
                let _ = cr.fill();
            }
        });
        Self { area, nilai }
    }

    /// Persen, 0 sampai 100.
    pub fn isi(&self, v: &[f64]) {
        if *self.nilai.borrow() != v {
            *self.nilai.borrow_mut() = v.to_vec();
            self.area.queue_draw();
        }
    }
}

/// Batang mendatar berkelompok: satu nama, lalu satu batang untuk tiap nilai.
pub fn banding(data: Vec<(String, Vec<(f64, Warna)>)>, hrf: f64, tebal: f64) -> DrawingArea {
    let satu = move |n: usize| hrf * 1.7 + n as f64 * (tebal + 5.0) + hrf * 1.1;
    let tinggi: f64 = data.iter().map(|(_, v)| satu(v.len())).sum::<f64>() - hrf * 1.1;
    let area = DrawingArea::builder().content_width(200).content_height(tinggi.max(0.0) as i32).hexpand(true).build();
    area.set_draw_func(move |_, cr, l, _| {
        let puncak = data.iter().flat_map(|(_, v)| v.iter().map(|x| x.0)).fold(1.0, f64::max);
        let ruang = l as f64 - hrf * 3.4;
        let mut y = 0.0;
        for (nama, v) in &data {
            huruf(cr, hrf, false);
            warna(cr, TULISAN, 1.0);
            cr.move_to(0.0, y + hrf);
            let _ = cr.show_text(nama);
            let mut by = y + hrf * 1.7;
            for (x, w) in v {
                let p = x / puncak * ruang;
                warna(cr, *w, 1.0);
                kotak(cr, 0.0, by, p, tebal, 5.0);
                let _ = cr.fill();
                huruf(cr, hrf * 1.05, true);
                warna(cr, hex(0xffffff), 1.0);
                cr.move_to(p + hrf * 0.6, by + tebal / 2.0 + hrf * 0.38);
                let _ = cr.show_text(&angka(*x, 1));
                by += tebal + 5.0;
            }
            y += satu(v.len());
        }
    });
    area
}
