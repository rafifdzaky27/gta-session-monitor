//! Potongan kecil yang dipakai berulang di semua halaman.

use crate::grafik::Grafik;
use catatan_gta::model::Tingkat;
use gtk::{Align, Box as Kotak, Label, Orientation, Overlay, Widget, prelude::*};

pub fn teks(isi: &str, kelas: &[&str]) -> Label {
    Label::builder().label(isi).xalign(0.0).css_classes(kelas.iter().map(|s| s.to_string()).collect::<Vec<_>>()).build()
}

pub fn kanan(isi: &str, kelas: &[&str]) -> Label {
    let l = teks(isi, kelas);
    l.set_xalign(1.0);
    l.set_halign(Align::End);
    l
}

/// Teks panjang yang boleh turun baris.
pub fn paragraf(isi: &str, kelas: &[&str]) -> Label {
    let l = teks(isi, kelas);
    l.set_wrap(true);
    l.set_natural_wrap_mode(gtk::NaturalWrapMode::None);
    l
}

pub fn kolom(jarak: i32) -> Kotak {
    Kotak::new(Orientation::Vertical, jarak)
}

pub fn baris(jarak: i32) -> Kotak {
    Kotak::new(Orientation::Horizontal, jarak)
}

pub fn renggang() -> Kotak {
    Kotak::builder().hexpand(true).build()
}

pub fn tepi(w: &impl IsA<Widget>, tegak: i32, datar: i32) {
    w.set_margin_top(tegak);
    w.set_margin_bottom(tegak);
    w.set_margin_start(datar);
    w.set_margin_end(datar);
}

pub fn kosongkan(k: &Kotak) {
    while let Some(w) = k.first_child() {
        k.remove(&w);
    }
}

pub fn tombol(isi: &str, aksi: impl Fn() + 'static) -> gtk::Button {
    let b = gtk::Button::builder().label(isi).css_classes(["datar"]).valign(Align::Center).build();
    b.connect_clicked(move |_| aksi());
    b
}

pub fn tombol_ikon(ikon: &str, ket: &str, ukuran: i32, aksi: impl Fn() + 'static) -> gtk::Button {
    let i = gtk::Image::builder().icon_name(ikon).pixel_size(ukuran).build();
    let b = gtk::Button::builder().child(&i).tooltip_text(ket).css_classes(["ikon"]).valign(Align::Center).build();
    b.update_property(&[gtk::accessible::Property::Label(ket)]);
    b.connect_clicked(move |_| aksi());
    b
}

/// Kartu dengan grafik sampai ke tepinya, dan isi di atasnya.
pub fn kartu(isi: &Kotak, grafik: Option<&Grafik>, tegak: i32, datar: i32) -> Overlay {
    let o = Overlay::builder().overflow(gtk::Overflow::Hidden).css_classes(["kartu"]).build();
    tepi(isi, tegak, datar);
    match grafik {
        Some(g) => {
            g.area.set_hexpand(true);
            g.area.set_vexpand(true);
            o.set_child(Some(&g.area));
            isi.set_can_target(false);
            isi.set_valign(Align::Start);
            o.add_overlay(isi);
            o.set_measure_overlay(isi, true);
        }
        None => o.set_child(Some(isi)),
    }
    o
}

pub fn atur(l: &Label, s: &str) {
    if l.text() != s {
        l.set_text(s);
    }
}

fn kelas(w: &impl IsA<Widget>, nama: [&str; 2], tingkat: Option<Tingkat>) {
    for (k, t) in nama.into_iter().zip([Tingkat::Kuning, Tingkat::Merah]) {
        if tingkat == Some(t) { w.add_css_class(k) } else { w.remove_css_class(k) }
    }
}

/// Latar kartu ikut berubah saat ada yang lewat batas.
pub fn tandai(w: &impl IsA<Widget>, tingkat: Option<Tingkat>) {
    kelas(w, ["awas", "bahaya"], tingkat);
}

/// Tulis nilai dengan warna tingkatnya. Teks biasa diberi tanda juga, supaya tidak bergantung pada
/// warna saja. Angka besar tidak, karena tandanya terbaca seperti koma.
pub fn isi(l: &Label, nilai: &str, tingkat: Option<Tingkat>) {
    let tanda = match tingkat {
        Some(_) if l.has_css_class("nilai") || l.has_css_class("sedang") => "",
        Some(Tingkat::Merah) => "▲ ",
        Some(Tingkat::Kuning) => "● ",
        None => "",
    };
    atur(l, &format!("{tanda}{nilai}"));
    kelas(l, ["kuning", "merah"], tingkat);
}
