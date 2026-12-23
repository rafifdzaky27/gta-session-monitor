//! Monitor kedua: "penuh" menutupi seluruh layar, "ringkas" jadi strip di pinggir dan jendela
//! lain (misalnya chat) menyesuaikan di sebelahnya.

use crate::{hasil::{self, Bentuk}, monitor::Monitor, widget::*};
use catatan_gta::{banding::{angka, pembanding, tanggal}, dasar::Lokasi, model::*, pantau::TANDA_DILIHAT, simpanan::{muat, pengguna, semua_sesi, ubah_pengguna}};
use gtk::{Application, ApplicationWindow, Box as Kotak, Label, gdk, glib, prelude::*};
use std::{cell::RefCell, fs, rc::Rc, time::Duration};

const LEBAR_RINGKAS: i32 = 420;

#[derive(Clone, PartialEq)]
enum Tampil {
    Belum,
    Monitor,
    Pesan(String),
    Hasil(String),
}

struct Layar {
    lok: Rc<Lokasi>,
    mode: Mode,
    judul: Label,
    ket: Label,
    jam: Label,
    isi: Kotak,
    ganti: gtk::Button,
    monitor: Monitor,
    tampil: RefCell<Tampil>,
    /// Pemakai memilih melihat monitor walau hasil sesi tersedia.
    pilih_monitor: RefCell<bool>,
}

/// Layar yang bukan layar game: yang paling kecil kalau ada lebih dari satu.
fn layar_kedua() -> Option<gdk::Monitor> {
    let v: Vec<gdk::Monitor> = gdk::Display::default()?.monitors().iter::<gdk::Monitor>().filter_map(Result::ok).collect();
    if v.len() < 2 {
        return None;
    }
    v.into_iter().min_by_key(|m| m.geometry().width() * m.geometry().height())
}

pub fn buka(app: &Application, lok: &Rc<Lokasi>) {
    if let Some(w) = app.active_window().or_else(|| app.windows().into_iter().next()) {
        w.set_visible(true);
        return;
    }
    let Some(m) = layar_kedua() else {
        eprintln!("Hanya ada satu monitor, layar kedua tidak dibuka.");
        return;
    };
    jendela(app, lok, &m, pengguna(lok).mode);
}

fn jendela(app: &Application, lok: &Rc<Lokasi>, m: &gdk::Monitor, mode: Mode) {
    let w = ApplicationWindow::builder().application(app).title("Catatan GTA, layar kedua").build();
    let ringkas = mode == Mode::Ringkas;
    let kepala = baris(if ringkas { 6 } else { 10 });
    let (judul, ket, jam) = (teks("", &["judul"]), teks("", &["redup"]), teks("", &["redup"]));
    ket.set_hexpand(true);
    ket.set_ellipsize(gtk::pango::EllipsizeMode::End);
    for l in [&judul, &ket, &jam] {
        kepala.append(l);
    }
    jam.set_margin_end(if ringkas { 4 } else { 14 });
    let ganti = tombol("", || {});
    ganti.set_visible(false);
    let ukuran = if ringkas { 16 } else { 24 };
    let perbesar = {
        let (app, lok, m, w) = (app.clone(), lok.clone(), m.clone(), w.clone());
        let (ikon, ket) = if ringkas { ("view-fullscreen-symbolic", "Layar penuh") } else { ("window-restore-symbolic", "Ringkas") };
        tombol_ikon(ikon, ket, ukuran, move || {
            let baru = if ringkas { Mode::Penuh } else { Mode::Ringkas };
            ubah_pengguna(&lok, |p| p.mode = baru);
            jendela(&app, &lok, &m, baru);
            w.destroy();
        })
    };
    if !ringkas {
        kepala.append(&ganti);
    }
    kepala.append(&perbesar);
    if !ringkas {
        let w = w.clone();
        kepala.append(&tombol_ikon("window-minimize-symbolic", "Kecilkan", ukuran, move || w.minimize()));
    }
    let app2 = app.clone();
    kepala.append(&tombol_ikon("window-close-symbolic", "Tutup", ukuran, move || app2.quit()));

    let isi = kolom(0);
    isi.set_vexpand(true);
    let akar = kolom(if ringkas { 10 } else { 16 });
    akar.add_css_class(if ringkas { "ringkas" } else { "penuh" });
    tepi(&akar, if ringkas { 12 } else { 20 }, if ringkas { 16 } else { 28 });
    akar.append(&kepala);
    if ringkas {
        akar.append(&ganti);
    }
    akar.append(&gtk::ScrolledWindow::builder().child(&isi).hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).build());
    w.set_child(Some(&akar));

    let l = Rc::new(Layar { lok: lok.clone(), mode, judul, ket, jam, isi, ganti, monitor: Monitor::baru(mode), tampil: RefCell::new(Tampil::Belum), pilih_monitor: RefCell::new(false) });
    let l2 = l.clone();
    l.ganti.connect_clicked(move |_| {
        l2.pilih_monitor.replace_with(|x| !*x);
        l2.perbarui();
    });
    l.perbarui();
    let (lemah, app, lok, layar) = (w.downgrade(), app.clone(), lok.clone(), m.clone());
    glib::timeout_add_local(Duration::from_secs(1), move || {
        let Some(w) = lemah.upgrade().filter(|w| w.application().is_some()) else { return glib::ControlFlow::Break };
        let tadi = l.hasil_tampil();
        l.perbarui();
        // Jendela Wayland tidak bisa membuka diri setelah dikecilkan, jadi diganti yang baru saat hasil keluar.
        if w.is_suspended() && l.hasil_tampil().is_some_and(|h| Some(h) != tadi) {
            jendela(&app, &lok, &layar, mode);
            w.destroy();
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });

    if ringkas {
        w.set_default_size(LEBAR_RINGKAS, 900);
        #[cfg(feature = "panel")]
        jadi_panel(&w, m);
        w.present();
    } else {
        w.fullscreen_on_monitor(m);
        w.present();
    }
}

/// Tempel di pinggir kiri seperti panel, dan tidak pernah menerima keyboard.
#[cfg(feature = "panel")]
fn jadi_panel(w: &ApplicationWindow, m: &gdk::Monitor) {
    use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
    if !gtk4_layer_shell::is_supported() {
        return;
    }
    w.init_layer_shell();
    w.set_namespace(Some("catatan-gta"));
    w.set_monitor(Some(m));
    w.set_layer(Layer::Top);
    w.set_keyboard_mode(KeyboardMode::None);
    for e in [Edge::Left, Edge::Top, Edge::Bottom] {
        w.set_anchor(e, true);
    }
    w.set_exclusive_zone(LEBAR_RINGKAS);
}

impl Layar {
    fn kepala(&self, judul: &str, ket: &str) {
        atur(&self.judul, judul);
        atur(&self.ket, ket);
    }

    fn hasil_tampil(&self) -> Option<String> {
        if let Tampil::Hasil(id) = &*self.tampil.borrow() { Some(id.clone()) } else { None }
    }

    fn perbarui(&self) {
        // Beri tahu pencatat bahwa ada yang melihat, supaya data live diisi walau game tidak jalan.
        let _ = fs::write(self.lok.live.join(TANDA_DILIHAT), "");
        self.jam.set_text(&jiff::ZonedDateTime::now().strftime("%H:%M").to_string());
        let s: Status = muat(&self.lok.live.join("status.json")).unwrap_or_default();
        if s.keadaan != Keadaan::Selesai {
            self.pilih_monitor.replace(false);
        }
        let ada_hasil = s.keadaan == Keadaan::Selesai && (s.hasil.is_some() || s.gagal.is_some());
        self.ganti.set_visible(ada_hasil);
        self.ganti.set_label(if *self.pilih_monitor.borrow() { "Lihat hasil" } else { "Lihat monitor" });
        let mau = match s {
            Status { keadaan: Keadaan::Mengolah, .. } => Tampil::Pesan("Menghitung hasil sesi tadi.".into()),
            _ if !ada_hasil || *self.pilih_monitor.borrow() => Tampil::Monitor,
            Status { hasil: Some(id), .. } => Tampil::Hasil(id),
            Status { gagal, .. } => Tampil::Pesan(format!("Sesi tadi nggak bisa dibaca.\n{}", gagal.unwrap_or_default())),
        };
        if mau == Tampil::Monitor {
            self.isi_monitor();
        }
        if *self.tampil.borrow() == mau {
            return;
        }
        kosongkan(&self.isi);
        match &mau {
            Tampil::Belum => {}
            Tampil::Monitor => self.isi.append(&self.monitor.akar),
            Tampil::Pesan(p) => {
                self.kepala("Catatan GTA", "");
                self.isi.append(&paragraf(p, &["redup"]));
            }
            Tampil::Hasil(id) => {
                let semua = semua_sesi(&self.lok);
                let Some(s) = semua.iter().find(|s| s.id == *id) else { return };
                self.kepala("Hasil main", &format!("{}, {} menit{}", tanggal(s.mulai), angka(s.ringkas.menit, 0), s.pemain.as_ref().map_or(String::new(), |p| format!(", save {p}"))));
                let bentuk = if self.mode == Mode::Penuh { Bentuk::Penuh } else { Bentuk::Ringkas };
                self.isi.append(&hasil::halaman(&self.lok, s, pembanding(&semua, s), bentuk));
            }
        }
        self.tampil.replace(mau);
    }

    fn isi_monitor(&self) {
        let Some(l) = muat::<Live>(&self.lok.live.join("live.json")) else {
            self.kepala("Catatan GTA", "menunggu data dari pencatat");
            return;
        };
        let umur = jiff::Timestamp::now().as_second() - l.t;
        match l.mulai {
            _ if umur > 15 => self.kepala("Data berhenti", "pencatat mungkin mati"),
            Some(m) => {
                let menit = (l.t - m) / 60;
                let lama = if menit < 60 { format!("{menit} menit") } else { format!("{} jam {} menit", menit / 60, menit % 60) };
                self.kepala("GTA VI", &lama);
            }
            None => self.kepala("GTA VI", "nggak jalan"),
        }
        self.monitor.perbarui(&l);
    }
}
