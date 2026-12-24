//! Monitor kedua: "penuh" menutupi seluruh layar, "ringkas" jadi strip di pinggir dan jendela
//! lain (misalnya chat) menyesuaikan di sebelahnya.

use crate::{foto, gaya::*, hasil::{self, Bentuk}, monitor::{Aksi, Monitor}, papan::*, strip::{LEBAR, Strip, TINGGI}};
use catatan_gta::{banding::pembanding, dasar::{Lokasi, jam}, heat::Pc, keadaan::{self, Tampil}, model::*, pantau::TANDA_DILIHAT, simpanan::{muat, pengguna, semua_sesi, ubah_pengguna}};
use gtk::{Application, ApplicationWindow, Box as Kotak, Button, gdk, glib, prelude::*};
use std::{cell::RefCell, fs, rc::Rc, time::Duration};

enum Isi {
    Penuh(Monitor),
    Strip(Strip),
}

/// Yang terakhir digambar: keadaannya dan isi berkasnya, untuk tahu apa yang berubah.
type Gambaran = (Tampil, [Option<Vec<u8>>; 3]);

struct Layar {
    diri: std::rc::Weak<Layar>,
    app: Application,
    lok: Rc<Lokasi>,
    mode: Mode,
    monitor: gdk::Monitor,
    jendela: ApplicationWindow,
    akar: Papan,
    /// Isi layar, di bawah jam dan tombol.
    wadah: Kotak,
    jam: Tulisan,
    tombol: Kotak,
    kembali: Button,
    panas: Button,
    isi: RefCell<Option<(Pc, Isi)>>,
    /// Hasil yang sedang tampil, dan gambar PC yang dipakainya.
    hasil: RefCell<Option<(String, Pc)>>,
    /// Sesi yang dibuka sendiri dari monitor, dan hasil yang sudah ditutup.
    buka: RefCell<Option<String>>,
    tutup: RefCell<Option<String>>,
    terakhir: RefCell<Option<Sesi>>,
    lalu: RefCell<Option<Gambaran>>,
}

/// Layar yang bukan layar game: yang paling kecil kalau ada lebih dari satu.
fn layar_kedua() -> Option<gdk::Monitor> {
    let v: Vec<gdk::Monitor> = gdk::Display::default()?.monitors().iter::<gdk::Monitor>().filter_map(Result::ok).collect();
    // Untuk memeriksa tampilan, satu monitor sudah cukup.
    if v.len() < 2 && !cfg!(feature = "foto") {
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
        eprintln!("There is only one monitor, so the second monitor was not opened.");
        return;
    };
    jendela(app, lok, &m, pengguna(lok).mode);
}

fn jendela(app: &Application, lok: &Rc<Lokasi>, m: &gdk::Monitor, mode: Mode) {
    let w = ApplicationWindow::builder().application(app).title("Catatan GTA, second monitor").build();
    let ringkas = mode == Mode::Ringkas;
    let akar = if ringkas { Papan::baru(LEBAR, TINGGI, false) } else { Papan::baru(1920., 1080., true) };
    let wadah = Kotak::builder().build();
    akar.taruh(&wadah, if ringkas { kotak(0., 0., LEBAR, TINGGI) } else { kotak(0., 0., 1920., 1080.) });
    let jam = akar.tulis(di(1596., 25.5), if ringkas { biasa(17., REDUP) } else { tebal(26., TERANG) }, "");

    let l = Rc::new_cyclic(|lemah: &std::rc::Weak<Layar>| {
        let aksi = |f: fn(&Rc<Layar>)| { let l = lemah.clone(); move || if let Some(l) = l.upgrade() { f(&l) } };
        let ukuran = if ringkas { 22 } else { 24 };
        let tombol = Kotak::builder().spacing(4).build();
        let kembali = tombol_ikon("monitor", "Back to monitor", ukuran, aksi(Layar::ke_monitor));
        let panas = tombol_ikon("thermostat", "Heat view", ukuran, aksi(|l| {
            let menyala = matches!(pengguna(&l.lok).panas, Panas::Pc | Panas::Semua);
            l.pilih_panas(if menyala { Panas::Auto } else { Panas::Semua });
        }));
        let (ikon, ket) = if ringkas { ("full-screen", "Full screen") } else { ("strip-view", "Strip view") };
        for b in [&kembali, &panas, &tombol_ikon(ikon, ket, ukuran, aksi(Layar::ganti_mode)), &tombol_ikon("minimise", "Minimise", ukuran, aksi(Layar::kecilkan)), &tombol_ikon("close", "Close", ukuran, aksi(|l| l.app.quit()))] {
            tombol.append(b);
        }
        akar.taruh(&tombol, di(0., 0.));
        Layar {
            diri: lemah.clone(), app: app.clone(), lok: lok.clone(), mode, monitor: m.clone(), jendela: w.clone(), akar, wadah, jam, tombol, kembali, panas,
            isi: RefCell::default(), hasil: RefCell::default(), buka: RefCell::default(), tutup: RefCell::default(), terakhir: RefCell::default(), lalu: RefCell::default(),
        }
    });
    if ringkas {
        w.set_child(Some(&gtk::ScrolledWindow::builder().child(&l.akar.akar).hscrollbar_policy(gtk::PolicyType::Never).build()));
    } else {
        w.set_child(Some(&l.akar.akar));
    }
    l.perbarui();
    let l2 = l.clone();
    glib::timeout_add_local(Duration::from_secs(1), move || {
        if l2.jendela.application().is_none() {
            return glib::ControlFlow::Break;
        }
        let tadi = l2.hasil.borrow().clone();
        l2.perbarui();
        let baru = l2.hasil.borrow().is_some() && l2.hasil.borrow().as_ref().map(|h| &h.0) != tadi.as_ref().map(|h| &h.0);
        if baru && !l2.jendela.is_visible() {
            // Strip dikecilkan dengan disembunyikan.
            l2.jendela.set_visible(true);
        } else if baru && l2.jendela.is_suspended() {
            // Jendela Wayland tidak bisa membuka diri setelah dikecilkan, jadi diganti yang baru.
            l2.ganti_jendela(l2.mode);
            return glib::ControlFlow::Break;
        }
        glib::ControlFlow::Continue
    });

    if ringkas {
        w.set_default_size(LEBAR as i32, TINGGI as i32);
        #[cfg(feature = "panel")]
        jadi_panel(&w, m);
    } else {
        w.fullscreen_on_monitor(m);
    }
    w.present();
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
    w.set_exclusive_zone(LEBAR as i32);
}

impl Layar {
    fn ganti_jendela(&self, mode: Mode) {
        jendela(&self.app, &self.lok, &self.monitor, mode);
        self.jendela.destroy();
    }

    fn ganti_mode(self: &Rc<Self>) {
        let baru = if self.mode == Mode::Ringkas { Mode::Penuh } else { Mode::Ringkas };
        ubah_pengguna(&self.lok, |p| p.mode = baru);
        self.ganti_jendela(baru);
    }

    fn kecilkan(self: &Rc<Self>) {
        // Panel layer-shell tidak bisa dikecilkan seperti jendela biasa.
        if self.mode == Mode::Ringkas { self.jendela.set_visible(false) } else { self.jendela.minimize() }
    }

    fn ke_monitor(self: &Rc<Self>) {
        self.buka.replace(None);
        let s: Status = muat(&self.lok.live.join("status.json")).unwrap_or_default();
        self.tutup.replace(s.hasil);
        self.segera();
    }

    fn pilih_panas(&self, panas: Panas) {
        if pengguna(&self.lok).panas != panas {
            ubah_pengguna(&self.lok, |p| p.panas = panas);
            self.segera();
        }
    }

    /// Perbarui sekarang, walau data dari pencatat belum berubah.
    fn segera(&self) {
        self.lalu.replace(None);
        self.perbarui();
    }

    fn perbarui(&self) {
        if self.jendela.is_visible() || self.lalu.borrow().is_none() {
            // Beri tahu pencatat bahwa ada yang melihat, supaya data live diisi walau game tidak jalan.
            let _ = fs::write(self.lok.live.join(TANDA_DILIHAT), "");
        }
        self.jam.isi(&jiff::ZonedDateTime::now().strftime("%H:%M").to_string());
        let berkas = [self.lok.live.join("live.json"), self.lok.live.join("status.json"), self.lok.data.join("pengguna.json")].map(|f| fs::read(f).ok());
        let live: Option<Live> = berkas[0].as_ref().and_then(|b| serde_json::from_slice(b).ok());
        let s: Status = berkas[1].as_ref().and_then(|b| serde_json::from_slice(b).ok()).unwrap_or_default();
        let tampil = keadaan::tampil(live.as_ref(), &s, jiff::Timestamp::now().as_second());
        let baru = Some((tampil, berkas));
        if *self.lalu.borrow() == baru {
            return;
        }
        let tadi = self.lalu.replace(baru).map(|l| l.0);
        if s.keadaan == Keadaan::Mencatat {
            // Main lagi: yang tadi dibuka atau ditutup sudah tidak berlaku.
            self.tutup.replace(None);
            self.buka.replace(None);
        }
        let selesai = s.keadaan == Keadaan::Selesai;
        let otomatis = s.hasil.clone().filter(|h| selesai && Some(h) != self.tutup.borrow().as_ref());
        let p = pengguna(&self.lok);
        let mau = self.buka.borrow().clone().or(otomatis);
        if let Some(id) = mau && self.buka_hasil(&id, foto::pc(&self.lok, &p)) {
            return;
        }
        if tampil == Tampil::TidakJalan && tadi != Some(tampil) {
            self.terakhir.replace(semua_sesi(&self.lok).into_iter().next());
        }
        self.buka_monitor(foto::pc(&self.lok, &p), p.panas);
        let gagal = s.gagal.filter(|_| selesai);
        let tutup = fs::metadata(self.lok.live.join("status.json")).and_then(|m| m.modified()).ok().and_then(|t| jiff::Timestamp::try_from(t).ok())
            .map_or(String::new(), |t| jam(jiff::tz::TimeZone::system().to_datetime(t)));
        let (terakhir, isi) = (self.terakhir.borrow(), self.isi.borrow());
        match isi.as_ref().map(|i| &i.1) {
            Some(Isi::Penuh(m)) => m.perbarui(tampil, live.as_ref(), p.panas, terakhir.as_ref(), &tutup, gagal.as_deref()),
            Some(Isi::Strip(m)) => m.perbarui(tampil, live.as_ref(), p.panas, terakhir.as_ref(), &tutup, gagal.as_deref()),
            None => {}
        }
    }

    fn ganti_isi(&self, w: &impl IsA<gtk::Widget>) {
        while let Some(lama) = self.wadah.first_child() {
            self.wadah.remove(&lama);
        }
        self.wadah.append(w);
    }

    /// Jam dan tombol, yang tempatnya sedikit berbeda di halaman hasil.
    fn kepala(&self, hasil: bool, panas: bool) {
        let ringkas = self.mode == Mode::Ringkas;
        self.jam.label.set_visible(!hasil);
        self.kembali.set_visible(hasil);
        self.panas.set_visible(ringkas && !hasil);
        if panas { self.panas.add_css_class("utama") } else { self.panas.remove_css_class("utama") }
        let kanan = |x, y| Letak { jangkar: 1., ..di(x, y) };
        self.akar.pindah(&self.tombol, if ringkas { kanan(416., 2.) } else if hasil { kanan(1880., 24.) } else { kanan(1884., 20.) });
        if ringkas {
            self.akar.pindah(&self.jam.label, di(168., 13.));
        }
    }

    fn buka_monitor(&self, pc: Pc, panas: Panas) {
        self.kepala(false, matches!(panas, Panas::Pc | Panas::Semua));
        let ada = self.isi.borrow().as_ref().is_some_and(|i| i.0 == pc);
        if ada && self.hasil.borrow().is_none() {
            return;
        }
        if !ada {
            let aksi = self.aksi();
            let isi = if self.mode == Mode::Ringkas { Isi::Strip(Strip::baru(&self.lok, pc, &aksi)) } else { Isi::Penuh(Monitor::baru(&self.lok, pc, &aksi)) };
            self.isi.replace(Some((pc, isi)));
        }
        self.hasil.replace(None);
        if self.mode == Mode::Ringkas {
            self.tinggi(TINGGI);
        }
        match self.isi.borrow().as_ref().map(|i| &i.1) {
            Some(Isi::Penuh(m)) => self.ganti_isi(&m.papan.akar),
            Some(Isi::Strip(m)) => self.ganti_isi(&m.papan.akar),
            None => {}
        }
    }

    /// `false` kalau sesinya tidak ada.
    fn buka_hasil(&self, id: &str, pc: Pc) -> bool {
        let kunci = Some((id.to_string(), pc));
        if *self.hasil.borrow() == kunci {
            return true;
        }
        let semua = semua_sesi(&self.lok);
        let Some(s) = semua.iter().find(|s| s.id == id) else { return false };
        self.kepala(true, false);
        let bentuk = if self.mode == Mode::Penuh { Bentuk::Penuh } else { Bentuk::Ringkas };
        let w = hasil::halaman(&self.lok, pc, s, pembanding(&semua, s), bentuk);
        self.ganti_isi(&w);
        if bentuk == Bentuk::Ringkas {
            self.tinggi(f64::from(w.measure(gtk::Orientation::Vertical, LEBAR as i32).1).max(TINGGI));
        }
        self.hasil.replace(kunci);
        true
    }

    /// Hasil di strip bisa lebih panjang dari layarnya, jadi digulir.
    fn tinggi(&self, h: f64) {
        self.akar.tinggi(h);
        self.akar.pindah(&self.wadah, kotak(0., 0., LEBAR, h));
    }

    fn aksi(&self) -> Aksi {
        let (a, b) = (self.diri.clone(), self.diri.clone());
        Aksi {
            panas: Rc::new(move |p| if let Some(l) = a.upgrade() { l.pilih_panas(p) }),
            lihat_terakhir: Rc::new(move || if let Some(l) = b.upgrade() {
                let id = l.terakhir.borrow().as_ref().map(|s| s.id.clone());
                l.buka.replace(id);
                l.segera();
            }),
        }
    }
}
