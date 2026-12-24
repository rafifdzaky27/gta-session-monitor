//! Gambar PC: foto casing yang diwarnai suhu, dan kaca samping dengan stikernya.

use catatan_gta::{dasar::Lokasi, heat::{FULL, HeatMap, Look, Pc, Temps, View}, model::{Pengguna, PilihanPc}};
use gtk::{Picture, gdk, gio, glib, prelude::*};
use std::{cell::{Cell, RefCell}, fs, path::{Path, PathBuf}, rc::Rc, sync::{Arc, Mutex, Weak}};

static FOTO_AI: &[u8] = include_bytes!("../../../aset/pc/case.jpg");

fn folder(lok: &Lokasi) -> PathBuf {
    lok.data.join("pc")
}

/// Foto PC pemilik hanya ada di komputernya sendiri.
pub fn ada_foto_sendiri(lok: &Lokasi) -> bool {
    folder(lok).join("case.jpg").is_file()
}

pub fn pc(lok: &Lokasi, p: &Pengguna) -> Pc {
    if p.pc == PilihanPc::Mb530p && ada_foto_sendiri(lok) { Pc::Mb530p } else { Pc::Ai }
}

struct Piksel {
    w: usize,
    h: usize,
    isi: Vec<u8>,
}

fn baca(isi: &[u8], format: gdk::MemoryFormat, kanal: usize) -> Option<Piksel> {
    let t = gdk::Texture::from_bytes(&glib::Bytes::from(isi)).ok()?;
    let mut d = gdk::TextureDownloader::new(&t);
    d.set_format(format);
    let (b, langkah) = d.download_bytes();
    let (w, h) = (t.width() as usize, t.height() as usize);
    Some(Piksel { w, h, isi: b.chunks(langkah).take(h).flat_map(|r| &r[..w * kanal]).copied().collect() })
}

/// Potong `[x, y, w, h]` dari gambar lalu ubah ukurannya dengan filter segitiga: halus saat dikecilkan maupun dibesarkan.
fn skala(p: &Piksel, kanal: usize, [x, y, w, h]: [f64; 4], lebar: usize, tinggi: usize) -> Vec<u8> {
    let bobot = |awal: f64, panjang: f64, n: usize, batas: usize| -> Vec<(usize, Vec<f32>)> {
        let (langkah, jangkau) = (panjang / n as f64, (panjang / n as f64).max(1.0));
        (0..n).map(|i| {
            let pusat = awal + (i as f64 + 0.5) * langkah - 0.5;
            let a = (pusat - jangkau).ceil().clamp(0.0, batas as f64 - 1.0) as usize;
            let b = (pusat + jangkau).floor().clamp(a as f64, batas as f64 - 1.0) as usize;
            let v: Vec<f32> = (a..=b).map(|j| (1.0 - (j as f64 - pusat).abs() / jangkau).max(1e-4) as f32).collect();
            let s: f32 = v.iter().sum();
            (a, v.iter().map(|x| x / s).collect())
        }).collect()
    };
    let (bx, by) = (bobot(x, w, lebar, p.w), bobot(y, h, tinggi, p.h));
    let (a, b) = (by[0].0, by.iter().map(|(a, v)| a + v.len()).max().unwrap_or(0));
    // Mendatar dulu, hanya baris yang terpakai.
    let mut antara = vec![0f32; (b - a) * lebar * kanal];
    for (baris, hasil) in p.isi[a * p.w * kanal..].chunks(p.w * kanal).zip(antara.chunks_mut(lebar * kanal)) {
        for ((mulai, v), px) in bx.iter().zip(hasil.chunks_mut(kanal)) {
            for (j, k) in v.iter().enumerate() {
                for (c, o) in px.iter_mut().enumerate() {
                    *o += k * f32::from(baris[(mulai + j) * kanal + c]);
                }
            }
        }
    }
    let mut hasil = Vec::with_capacity(lebar * tinggi * kanal);
    let mut baris = vec![0f32; lebar * kanal];
    for (mulai, v) in &by {
        baris.fill(0.5);
        for (j, k) in v.iter().enumerate() {
            for (o, x) in baris.iter_mut().zip(&antara[(mulai - a + j) * lebar * kanal..]) {
                *o += k * x;
            }
        }
        hasil.extend(baris.iter().map(|x| *x as u8));
    }
    hasil
}

/// Beberapa potongan foto biasanya dimuat bersamaan, jadi hasil bacanya dipakai bersama selama masih ada yang memegang.
fn foto_asli(pc: Pc, folder: &Path) -> Option<Arc<Piksel>> {
    static TERAKHIR: Mutex<Option<(Pc, Weak<Piksel>)>> = Mutex::new(None);
    let mut simpan = TERAKHIR.lock().ok()?;
    if let Some(p) = simpan.as_ref().filter(|s| s.0 == pc).and_then(|s| s.1.upgrade()) {
        return Some(p);
    }
    let sendiri = if pc == Pc::Mb530p { fs::read(folder.join("case.jpg")).ok() } else { None };
    let p = Arc::new(baca(sendiri.as_deref().unwrap_or(FOTO_AI), gdk::MemoryFormat::R8g8b8, 3)?);
    *simpan = Some((pc, Arc::downgrade(&p)));
    Some(p)
}

type Peta = Rc<RefCell<Option<HeatMap>>>;

/// Satu potongan foto PC. Dihitung ulang hanya kalau suhu atau tampilannya berubah.
#[derive(Clone)]
pub struct Foto {
    pub gambar: Picture,
    peta: Peta,
    mau: Rc<Cell<(Temps, Look)>>,
    sudah: Rc<Cell<Option<(Temps, Look)>>>,
}

/// `utuh` adalah tempat gambar utuhnya, dan `bingkai` bagian yang kelihatan, seperti di desain.
pub fn potongan(utuh: [f64; 4], bingkai: [f64; 4]) -> View {
    let (kx, ky) = (f64::from(FULL.w) / utuh[2], f64::from(FULL.h) / utuh[3]);
    View { x: ((bingkai[0] - utuh[0]) * kx) as f32, y: ((bingkai[1] - utuh[1]) * ky) as f32, w: (bingkai[2] * kx) as f32, h: (bingkai[3] * ky) as f32 }
}

impl Foto {
    pub fn baru(lok: &Lokasi, pc: Pc, view: View, w: usize, h: usize) -> Self {
        let [f] = Self::beberapa(lok, pc, view, w, h);
        f
    }

    /// Potongan yang sama dengan suhu berbeda-beda, dari satu peta.
    pub fn beberapa<const N: usize>(lok: &Lokasi, pc: Pc, view: View, w: usize, h: usize) -> [Self; N] {
        let peta = Peta::default();
        let foto = [(); N].map(|()| Self {
            gambar: Picture::builder().content_fit(gtk::ContentFit::Fill).can_shrink(true).accessible_role(gtk::AccessibleRole::Presentation).build(),
            peta: peta.clone(), mau: Rc::new(Cell::new((Temps::COLD, Look::Off))), sudah: Rc::default(),
        });
        let (folder, semua) = (folder(lok), foto.clone());
        glib::spawn_future_local(async move {
            let kerja = gio::spawn_blocking(move || {
                let p = foto_asli(pc, &folder)?;
                let k = p.w as f64 / f64::from(FULL.w);
                let rgb = skala(&p, 3, [view.x, view.y, view.w, view.h].map(|v| f64::from(v) * k), w, h);
                Some(HeatMap::new(pc, view, w, h, &rgb))
            });
            if let Ok(Some(m)) = kerja.await {
                *peta.borrow_mut() = Some(m);
                semua.iter().for_each(Self::gambar_ulang);
            }
        });
        foto
    }

    pub fn atur(&self, suhu: Temps, tampil: Look) {
        self.mau.set((suhu, tampil));
        self.gambar_ulang();
    }

    fn gambar_ulang(&self) {
        let mau = self.mau.get();
        if self.sudah.get() == Some(mau) {
            return;
        }
        let mut peta = self.peta.borrow_mut();
        let Some(m) = peta.as_mut() else { return };
        let mut isi = vec![];
        m.render(&mau.0, mau.1, FULL.w, &mut isi);
        let (w, h) = m.size();
        self.gambar.set_paintable(Some(&gdk::MemoryTexture::new(w as i32, h as i32, gdk::MemoryFormat::R8g8b8a8, &glib::Bytes::from_owned(isi), w * 4)));
        self.sudah.set(Some(mau));
    }
}

/// Nama stiker dan tempatnya di kaca.
pub type Stiker = (&'static str, [f64; 4]);
/// Kaca layar penuh, 1017x972.
pub const STIKER: &[Stiker] = &[
    ("liverpool-photo", [40.0, 50.0, 118.3, 157.0]),
    ("captain-photo", [831.3, 50.0, 138.7, 158.0]),
    ("ferrari-photo", [40.0, 770.6, 118.0, 140.4]),
    ("moza-white", [792.0, 812.0, 184.0, 45.0]),
    ("moza-dark", [792.0, 857.0, 184.0, 45.0]),
];

/// Kaca samping MB530P, digambar sekali. Stiker dikecilkan sekali ke ukuran tampilnya.
/// Baut hanya digambar di kaca ukuran penuh.
pub fn kaca(lok: &Lokasi, w: usize, h: usize, gelap: f32, stiker: &'static [Stiker]) -> Picture {
    let gambar = Picture::builder().content_fit(gtk::ContentFit::Fill).can_shrink(true).can_target(false).accessible_role(gtk::AccessibleRole::Presentation).build();
    let (folder, g) = (folder(lok), gambar.clone());
    glib::spawn_future_local(async move {
        let kerja = gio::spawn_blocking(move || gambar_kaca(&folder, w, h, gelap, stiker));
        if let Ok(isi) = kerja.await {
            g.set_paintable(Some(&gdk::MemoryTexture::new(w as i32, h as i32, gdk::MemoryFormat::R8g8b8a8Premultiplied, &glib::Bytes::from_owned(isi), w * 4)));
        }
    });
    gambar
}

fn langkah(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn gambar_kaca(folder: &Path, w: usize, h: usize, gelap: f32, stiker: &[Stiker]) -> Vec<u8> {
    let mut isi = Vec::with_capacity(w * h * 4);
    for j in 0..h {
        for i in 0..w {
            // Sama dengan side-glass.glsl, yang sumbu y-nya mulai dari bawah.
            let (px, py) = (i as f32 + 0.5, (h - j) as f32 - 0.5);
            let (x, y) = (px / w as f32, py / h as f32);
            let tepi = px.min(py).min(w as f32 - px).min(h as f32 - py);
            let d = x * 0.72 - y * 0.55;
            let kilap = langkah(0.02, 0.05, d) * langkah(0.20, 0.17, d) * 0.55 + langkah(0.225, 0.235, d) * langkah(0.29, 0.28, d) * 0.3;
            let acak = ((px * 12.9 + py * 78.2).sin() * 43758.547).rem_euclid(1.0);
            let cahaya = (kilap * (0.25 + 0.75 * y) + langkah(0.55, 1.0, y) * 0.35) * 0.15 + langkah(3.0, 0.0, tepi) * 0.45 + (acak - 0.5) * 0.012;
            let a = (gelap + cahaya * 0.4).clamp(0.0, 1.0);
            let c = [(0.0157, 0.62), (0.0353, 0.80), (0.0431, 0.82)].map(|(dasar, terang)| ((dasar * gelap + terang * cahaya).clamp(0.0, a) * 255.0) as u8);
            isi.extend([c[0], c[1], c[2], (a * 255.0) as u8]);
        }
    }
    let mut timpa = |x: usize, y: usize, c: [u8; 4]| {
        if x < w && y < h {
            for (lama, baru) in isi[(y * w + x) * 4..][..4].iter_mut().zip(c) {
                *lama = baru.saturating_add((u32::from(*lama) * (255 - u32::from(c[3])) / 255) as u8);
            }
        }
    };
    for (nama, [x, y, sw, sh]) in stiker {
        let Some(p) = fs::read(folder.join(format!("sticker-{nama}.png"))).ok().and_then(|b| baca(&b, gdk::MemoryFormat::R8g8b8a8Premultiplied, 4)) else { continue };
        let (lebar, tinggi) = (sw.round() as usize, sh.round() as usize);
        let kecil = skala(&p, 4, [0.0, 0.0, p.w as f64, p.h as f64], lebar, tinggi);
        let (x, y) = (x.round() as usize, y.round() as usize);
        for (n, c) in kecil.chunks_exact(4).enumerate() {
            timpa(x + n % lebar, y + n / lebar, [c[0], c[1], c[2], c[3]]);
        }
    }
    if w == 1017 {
        for (cx, cy) in [(24.0, 24.0), (992.0, 24.0), (24.0, 948.0), (992.0, 948.0)] {
            for (y, x) in (0..26 * 26).map(|n| (n / 26, n % 26)) {
                let (x, y) = (cx as usize - 13 + x, cy as usize - 13 + y);
                let jarak = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy);
                let (a, garis) = (langkah(12.5, 11.5, jarak), langkah(9.5, 10.5, jarak));
                let c = [(11.0, 60.0), (17.0, 76.0), (19.0, 78.0)].map(|(isi, tepi): (f32, f32)| ((isi + (tepi - isi) * garis) * a) as u8);
                timpa(x, y, [c[0], c[1], c[2], (a * 255.0) as u8]);
            }
        }
    }
    isi
}
