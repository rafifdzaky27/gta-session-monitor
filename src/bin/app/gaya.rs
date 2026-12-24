//! Warna, huruf, ikon, dan tombol yang sama di semua layar.

use gtk::{Align, DrawingArea, Label, cairo::Context, gdk, gsk, pango, prelude::*};
use std::cell::Cell;

pub type Warna = u32;
pub const TERANG: Warna = 0xF4EEE3;
pub const REDUP: Warna = 0xBFCCCA;
pub const MERAH: Warna = 0xFF9268;
pub const KUNING: Warna = 0xFFD079;
/// Tulisan di atas komponen yang tampil panas.
pub const GELAP: Warna = 0x1B0A04;
/// Sesi pembanding.
pub const LAMA: Warna = 0x8FD3D6;
pub const LAMA_ISI: Warna = 0x5FB0B4;

pub fn warna_masalah(t: catatan_gta::model::Tingkat) -> Warna {
    if t == catatan_gta::model::Tingkat::Merah { MERAH } else { KUNING }
}

pub fn sumber(cr: &Context, w: Warna, pekat: f64) {
    let c = |g: u32| f64::from(w >> g & 255) / 255.0;
    cr.set_source_rgba(c(16), c(8), c(0), pekat);
}

/// Ukuran dalam piksel, sama dengan desain.
#[derive(Clone, Copy, PartialEq)]
pub struct Gaya {
    pub besar: f64,
    pub tebal: bool,
    pub spasi: f64,
    /// Tinggi baris dibagi ukuran huruf. 0 berarti tinggi bawaan hurufnya.
    pub baris: f64,
    pub warna: Warna,
}

pub const fn biasa(besar: f64, warna: Warna) -> Gaya {
    Gaya { besar, tebal: false, spasi: 0.0, baris: 0.0, warna }
}

pub const fn tebal(besar: f64, warna: Warna) -> Gaya {
    Gaya { besar, tebal: true, spasi: 0.0, baris: 0.0, warna }
}

/// Angka besar.
pub const fn angka_besar(besar: f64, spasi: f64) -> Gaya {
    Gaya { besar, tebal: true, spasi, baris: 1.0, warna: TERANG }
}

impl Gaya {
    pub const fn baris(self, baris: f64) -> Self {
        Self { baris, ..self }
    }

    fn atribut(self) -> pango::AttrList {
        let a = pango::AttrList::new();
        let p = |x: f64| (x * f64::from(pango::SCALE)).round() as i32;
        a.insert(pango::AttrString::new_family("Overpass"));
        a.insert(pango::AttrFontFeatures::new("tnum"));
        a.insert(pango::AttrSize::new_size_absolute(p(self.besar)));
        a.insert(pango::AttrInt::new_weight(if self.tebal { pango::Weight::Semibold } else { pango::Weight::Normal }));
        a.insert(pango::AttrInt::new_letter_spacing(p(self.spasi)));
        if self.baris > 0.0 {
            a.insert(pango::AttrInt::new_line_height_absolute(p(self.besar * self.baris)));
        }
        let c = |g: u32| (self.warna >> g & 255) as u16 * 257;
        a.insert(pango::AttrColor::new_foreground(c(16), c(8), c(0)));
        a
    }
}

/// Teks dengan gaya tetap. Warnanya bisa berganti, dan ukurannya mengecil kalau tidak muat.
#[derive(Clone)]
pub struct Tulisan {
    pub label: Label,
    gaya: std::rc::Rc<Cell<Gaya>>,
    maks: std::rc::Rc<Cell<f64>>,
}

impl Tulisan {
    pub fn baru(g: Gaya, isi: &str) -> Self {
        let label = Label::builder().label(isi).xalign(0.0).attributes(&g.atribut()).build();
        Self { label, gaya: std::rc::Rc::new(Cell::new(g)), maks: Default::default() }
    }

    /// Kecilkan hurufnya kalau lebih lebar dari ini.
    pub fn muat(self, maks: f64) -> Self {
        self.maks.set(maks);
        self.sesuaikan();
        self
    }

    /// Turun baris di lebar yang diberikan papan.
    pub fn lipat(self) -> Self {
        self.label.set_wrap(true);
        self.label.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
        self
    }

    pub fn kanan(self) -> Self {
        self.label.set_xalign(1.0);
        self.label.set_justify(gtk::Justification::Right);
        self
    }

    pub fn isi(&self, s: &str) {
        if self.label.text() != s {
            self.label.set_text(s);
            self.sesuaikan();
        }
    }

    pub fn warna(&self, warna: Warna) {
        let g = self.gaya.get();
        if g.warna != warna {
            self.gaya.set(Gaya { warna, ..g });
            self.sesuaikan();
        }
    }

    pub fn besar(&self, besar: f64) {
        let g = self.gaya.get();
        if g.besar != besar {
            self.gaya.set(Gaya { besar, ..g });
            self.sesuaikan();
        }
    }

    pub fn tulis(&self, s: &str, warna: Warna) {
        self.isi(s);
        self.warna(warna);
    }

    fn sesuaikan(&self) {
        let (g, maks) = (self.gaya.get(), self.maks.get());
        let mut a = g.atribut();
        if maks > 0.0 {
            let l = self.label.create_pango_layout(Some(&self.label.text()));
            l.set_attributes(Some(&a));
            let lebar = f64::from(l.pixel_size().0);
            if lebar > maks {
                let k = maks / lebar;
                a = Gaya { besar: g.besar * k, spasi: g.spasi * k, baris: g.baris / k, ..g }.atribut();
            }
        }
        self.label.set_attributes(Some(&a));
    }
}

/// Gambar dari satu `path` atau `rect` di berkas SVG 22x22, dengan warna teks di tempatnya.
pub fn ikon(nama: &str, ukuran: i32) -> DrawingArea {
    let svg = match nama {
        "check" => include_str!("../../../aset/ikon/check.svg"),
        "chevron-down" => include_str!("../../../aset/ikon/chevron-down.svg"),
        "chevron-right" => include_str!("../../../aset/ikon/chevron-right.svg"),
        "close" => include_str!("../../../aset/ikon/close.svg"),
        "full-screen" => include_str!("../../../aset/ikon/full-screen.svg"),
        "maximise" => include_str!("../../../aset/ikon/maximise.svg"),
        "monitor" => include_str!("../../../aset/ikon/monitor.svg"),
        "strip-view" => include_str!("../../../aset/ikon/strip-view.svg"),
        "thermostat" => include_str!("../../../aset/ikon/thermostat.svg"),
        _ => include_str!("../../../aset/ikon/minimise.svg"),
    };
    // Ikon minimise berupa persegi, bukan path.
    let d = svg.split_once(" d=\"").and_then(|(_, s)| s.split_once('"')).map_or("M5.5 17.418h11v1.832h-11z", |x| x.0);
    let path = gsk::Path::parse(d).ok();
    let a = DrawingArea::builder().content_width(ukuran).content_height(ukuran).halign(Align::Center).valign(Align::Center).accessible_role(gtk::AccessibleRole::Presentation).build();
    a.set_draw_func(move |a, cr, l, _| {
        let (c, k) = (a.color(), f64::from(l) / 22.0);
        cr.scale(k, k);
        cr.set_source_rgba(c.red().into(), c.green().into(), c.blue().into(), c.alpha().into());
        if let Some(p) = &path {
            p.to_cairo(cr);
            let _ = cr.fill();
        }
    });
    a
}

fn tombol_isi(isi: &impl IsA<gtk::Widget>, kelas: &str, aksi: impl Fn() + 'static) -> gtk::Button {
    isi.set_halign(Align::Center);
    let b = gtk::Button::builder().child(isi).css_classes(["tombol", kelas]).build();
    b.connect_clicked(move |_| aksi());
    b
}

pub fn tombol_ikon(nama: &str, ket: &str, ukuran: i32, aksi: impl Fn() + 'static) -> gtk::Button {
    let b = tombol_isi(&ikon(nama, ukuran), "ikon", aksi);
    b.set_tooltip_text(Some(ket));
    b.update_property(&[gtk::accessible::Property::Label(ket)]);
    b
}

/// Tombol terang untuk hal utama di layar itu.
pub fn tombol_utama(teks: &str, besar: f64, aksi: impl Fn() + 'static) -> gtk::Button {
    tombol_isi(&Tulisan::baru(tebal(besar, 0x050B0D), teks).label, "utama", aksi)
}

pub fn tombol_teks(teks: &str, besar: f64, aksi: impl Fn() + 'static) -> gtk::Button {
    tombol_isi(&Tulisan::baru(biasa(besar, TERANG), teks).label, "biasa", aksi)
}

/// Pilihan yang bisa menyala: tulisannya ikut tebal dan gelap saat terpilih.
pub fn pilihan(teks: &str, besar: f64) -> gtk::ToggleButton {
    let t = Tulisan::baru(biasa(besar, TERANG), teks);
    t.label.set_halign(Align::Center);
    let b = gtk::ToggleButton::builder().child(&t.label).css_classes(["tombol", "pilihan"]).build();
    b.connect_toggled(move |b| {
        t.gaya.set(if b.is_active() { tebal(besar, 0x050B0D) } else { biasa(besar, TERANG) });
        t.sesuaikan();
    });
    b
}

/// Pilihan yang diberi centang saat terpilih.
pub fn pilihan_centang(teks: &str, besar: f64, aktif: bool) -> gtk::ToggleButton {
    let gaya = move |aktif| if aktif { tebal(besar, 0x050B0D) } else { biasa(besar, TERANG) };
    let (t, centang) = (Tulisan::baru(gaya(aktif), teks), ikon("check", (besar + 2.0).round() as i32));
    centang.set_visible(aktif);
    let isi = gtk::Box::builder().spacing(6).halign(Align::Center).build();
    isi.append(&centang);
    isi.append(&t.label);
    let b = gtk::ToggleButton::builder().child(&isi).active(aktif).css_classes(["tombol", "pilihan", "rasa"]).build();
    b.connect_toggled(move |b| {
        centang.set_visible(b.is_active());
        t.gaya.set(gaya(b.is_active()));
        t.sesuaikan();
    });
    b
}

/// Kotak centang dengan tulisan di sampingnya.
pub fn centang(teks: &str, aktif: bool) -> gtk::CheckButton {
    gtk::CheckButton::builder().child(&Tulisan::baru(biasa(15.0, TERANG), teks).lipat().label).active(aktif).css_classes(["centang"]).build()
}

/// Pilihan yang terbuka ke bawah, dengan centang di yang sedang dipakai.
pub fn turun(besar: f64) -> gtk::DropDown {
    let d = gtk::DropDown::builder().css_classes(["turun"]).build();
    let pabrik = |di_tombol: bool| {
        let f = gtk::SignalListItemFactory::new();
        let lemah = d.downgrade();
        f.connect_setup(move |_, i| {
            let Some(i) = i.downcast_ref::<gtk::ListItem>() else { return };
            let t = Tulisan::baru(biasa(besar, TERANG), "").label;
            t.set_hexpand(true);
            t.set_ellipsize(pango::EllipsizeMode::End);
            let k = gtk::Box::builder().spacing(8).build();
            let g = ikon(if di_tombol { "chevron-down" } else { "check" }, (besar * 1.4).round() as i32);
            k.append(&t);
            k.append(&g);
            i.set_child(Some(&k));
            if !di_tombol && let Some(d) = lemah.upgrade() {
                let i = i.downgrade();
                d.connect_selected_notify(move |d| tandai_dipilih(i.upgrade().as_ref(), d));
            }
        });
        let lemah = d.downgrade();
        f.connect_bind(move |_, i| {
            let Some(i) = i.downcast_ref::<gtk::ListItem>() else { return };
            let teks = i.item().and_downcast::<gtk::StringObject>().map(|s| s.string()).unwrap_or_default();
            if let Some(t) = i.child().and_then(|k| k.first_child()).and_downcast::<Label>() {
                t.set_text(&teks);
            }
            if !di_tombol && let Some(d) = lemah.upgrade() {
                tandai_dipilih(Some(i), &d);
            }
        });
        f
    };
    d.set_factory(Some(&pabrik(true)));
    d.set_list_factory(Some(&pabrik(false)));
    d
}

fn tandai_dipilih(i: Option<&gtk::ListItem>, d: &gtk::DropDown) {
    if let Some(i) = i && let Some(g) = i.child().and_then(|k| k.last_child()) {
        g.set_opacity(if i.position() == d.selected() { 1.0 } else { 0.0 });
    }
}

pub fn pasang_css(layar: &gdk::Display) {
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("gaya.css"));
    gtk::style_context_add_provider_for_display(layar, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
}
