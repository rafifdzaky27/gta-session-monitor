//! Aplikasi utama: daftar sesi di kiri, dan kabelnya ke PC atau ke settingnya di kanan.

use crate::{daftar::{Baris, Peran}, foto::{self, Foto, ada_foto_sendiri, kaca, potongan}, garis, gaya::*, isi::{self, kolom}, papan::*, sesi::{self, Kasus}};
use catatan_gta::{banding::*, dasar::Lokasi, heat::{Look, Pc, Temps}, model::*, simpanan::{pengguna, semua_sesi, ubah_pengguna}};
use gtk::{Align, Application, ApplicationWindow, Box as Kotak, Button, CenterBox, CheckButton, DrawingArea, DropDown, GestureClick, GestureDrag, ListBox, Overlay, PolicyType, Revealer, ScrolledWindow, Stack, ToggleButton, Widget, WindowHandle, cairo::{Context, Error}, glib, graphene::Point, prelude::*};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, process::Command, rc::Rc, time::{Duration, SystemTime}};

type Saring = (&'static str, fn(&Sesi) -> String);
const SARINGAN: [Saring; 3] = [
    ("All players", |s| s.pemain.clone().unwrap_or_else(|| "Unknown".into())),
    ("All ports", |s| s.port.clone()),
    ("All presets", |s| nilai("Preset", s.setting.get("Preset").unwrap_or(&serde_json::Value::Null))),
];
/// Lebar daftar sesi.
const DAFTAR: f64 = 404.;

/// Colokan yang sedang ditarik, dan tempat penunjuknya.
#[derive(Clone)]
struct Tarik {
    id: String,
    x: f64,
    y: f64,
    /// Sesinya cukup lama untuk dibandingkan.
    boleh: bool,
}

/// Satu setting di "By setting": barisnya dan sesi yang memakainya.
type Simpul = (Kotak, Vec<String>);

struct Utama {
    lok: Rc<Lokasi>,
    sesi: RefCell<Vec<Sesi>>,
    baris: RefCell<Vec<Baris>>,
    daftar: ListBox,
    kosong: Kotak,
    tak_cocok: Kotak,
    saringan: Vec<DropDown>,
    tab: [ToggleButton; 2],
    tumpuk: Stack,
    gulung: ScrolledWindow,
    isi: Kotak,
    atas: Kotak,
    bawah: Kotak,
    kecil: Revealer,
    kasus: RefCell<Option<(Pc, Rc<Kasus>)>>,
    kelompok: Kotak,
    simpul: RefCell<Vec<Simpul>>,
    /// Kabel digambar di atas daftar dan halamannya.
    kabel: DrawingArea,
    petunjuk: Tulisan,
    pilih: RefCell<Option<String>>,
    /// Pembanding yang dipilih sendiri.
    lawan: RefCell<Option<String>>,
    /// Pembanding yang sedang dipakai.
    banding: RefCell<Option<String>>,
    tarik: RefCell<Option<Tarik>>,
    versi: Cell<Option<SystemTime>>,
    sibuk: Cell<bool>,
}

fn gulung(isi: &impl IsA<Widget>) -> ScrolledWindow {
    ScrolledWindow::builder().child(isi).hscrollbar_policy(PolicyType::Never).vexpand(true).build()
}

fn kosongkan(k: &Kotak) {
    while let Some(w) = k.first_child() {
        k.remove(&w);
    }
}

fn tepi(w: &impl IsA<Widget>, atas: i32, kanan: i32, bawah: i32, kiri: i32) {
    w.set_margin_top(atas);
    w.set_margin_end(kanan);
    w.set_margin_bottom(bawah);
    w.set_margin_start(kiri);
}

fn kepala_jendela(w: &ApplicationWindow) -> WindowHandle {
    let tombol = Kotak::builder().valign(Align::Center).margin_end(16).build();
    let aksi = |nama: &str, ket: &str, f: fn(&ApplicationWindow)| {
        let w = w.downgrade();
        tombol.append(&tombol_ikon(nama, ket, 18, move || if let Some(w) = w.upgrade() { f(&w) }));
    };
    aksi("minimise", "Minimise", |w| w.minimize());
    aksi("maximise", "Maximise", |w| w.set_maximized(!w.is_maximized()));
    aksi("close", "Close", |w| w.close());
    let isi = CenterBox::builder().center_widget(&Tulisan::baru(biasa(15., TERANG), "Catatan GTA").label).end_widget(&tombol).height_request(40).build();
    WindowHandle::builder().child(&isi).css_classes(["kepala-jendela"]).build()
}

pub fn buka(app: &Application, lok: &Rc<Lokasi>) {
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    let w = ApplicationWindow::builder().application(app).title("Catatan GTA").default_width(1240).default_height(860).css_classes(["utama"]).build();
    w.set_titlebar(Some(&kepala_jendela(&w)));

    let tab = ["Sessions", "By setting"].map(|t| pilihan(t, 17.));
    tab.iter().for_each(|t| t.add_css_class("tab"));
    tab[1].set_group(Some(&tab[0]));
    let isi_sesi = kolom(0);
    let u = Rc::new(Utama {
        lok: lok.clone(), sesi: RefCell::default(), baris: RefCell::default(),
        daftar: ListBox::new(), kosong: kolom(8), tak_cocok: kolom(14), saringan: SARINGAN.iter().map(|_| turun(15.)).collect(),
        tab, tumpuk: Stack::builder().vexpand(true).hexpand(true).build(), gulung: gulung(&isi_sesi), isi: isi_sesi, atas: kolom(12), bawah: kolom(0),
        kecil: Revealer::builder().transition_type(gtk::RevealerTransitionType::Crossfade).transition_duration(120).valign(Align::Start).can_target(false).build(),
        kasus: RefCell::default(), kelompok: kolom(8), simpul: RefCell::default(),
        kabel: DrawingArea::builder().can_target(false).accessible_role(gtk::AccessibleRole::Presentation).build(),
        petunjuk: Tulisan::baru(biasa(15., GELAP), ""),
        pilih: RefCell::default(), lawan: RefCell::default(), banding: RefCell::default(), tarik: RefCell::default(), versi: Cell::default(), sibuk: Cell::new(false),
    });

    let badan = Kotak::builder().build();
    badan.append(&u.samping());
    badan.append(&u.kanan());
    let lapis = Overlay::builder().child(&badan).build();
    u.petunjuk.label.set_css_classes(&["petunjuk-tarik"]);
    u.petunjuk.label.set_halign(Align::Start);
    u.petunjuk.label.set_valign(Align::Start);
    u.petunjuk.label.set_can_target(false);
    u.petunjuk.label.set_visible(false);
    lapis.add_overlay(&u.kabel);
    lapis.add_overlay(&u.petunjuk.label);
    let u2 = u.clone();
    u.kabel.set_draw_func(move |_, cr, w, h| { let _ = u2.gambar_kabel(cr, f64::from(w), f64::from(h)); });
    w.set_child(Some(&lapis));

    u.tab[0].set_active(true);
    u.muat();
    u.daftar.grab_focus();
    w.set_focus_visible(false);
    #[cfg(feature = "foto")]
    u.uji();
    let lemah = w.downgrade();
    glib::timeout_add_local(Duration::from_secs(3), move || {
        if lemah.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        if u.waktu_berubah() != u.versi.get() {
            u.muat();
        }
        glib::ControlFlow::Continue
    });
    w.present();
}

impl Utama {
    fn samping(self: &Rc<Self>) -> Kotak {
        let k = kolom(0);
        k.set_width_request(DAFTAR as i32);
        k.set_hexpand(false);
        k.add_css_class("samping");
        let saring = Kotak::builder().spacing(8).homogeneous(true).build();
        tepi(&saring, 10, 14, 14, 14);
        for (d, (nama, _)) in self.saringan.iter().zip(SARINGAN) {
            d.set_size_request(120, 44);
            d.update_property(&[gtk::accessible::Property::Label(nama)]);
            saring.append(d);
            let u = self.clone();
            d.connect_selected_notify(move |_| u.saring_ulang());
        }
        k.append(&saring);

        tepi(&self.kosong, 12, 16, 0, 16);
        self.kosong.append(&Tulisan::baru(tebal(17., TERANG), "No sessions yet").label);
        self.kosong.append(&Tulisan::baru(biasa(15., REDUP).baris(1.35), "Every session gets its own row with a plug that connects to the PC on the right.").lipat().label);
        k.append(&self.kosong);
        tepi(&self.tak_cocok, 12, 16, 0, 16);
        self.tak_cocok.append(&Tulisan::baru(tebal(17., TERANG), "No sessions match these filters").lipat().label);
        let u = self.clone();
        let hapus = tombol_teks("Clear filters", 15., move || u.saringan.iter().for_each(|d| d.set_selected(0)));
        hapus.add_css_class("tepi-16");
        hapus.set_halign(Align::Start);
        self.tak_cocok.append(&hapus);
        k.append(&self.tak_cocok);

        // Panah untuk pindah sesi, Tab untuk keluar dari daftarnya.
        self.daftar.set_tab_behavior(gtk::ListTabBehavior::Item);
        let g = gulung(&self.daftar);
        let kabel = self.kabel.clone();
        g.vadjustment().connect_value_changed(move |_| kabel.queue_draw());
        k.append(&g);
        let u = self.clone();
        self.daftar.connect_row_selected(move |_, r| {
            let Some(i) = r.map(|r| r.index() as usize).filter(|_| !u.sibuk.get()) else { return };
            let id = u.baris.borrow().get(i).map(|b| b.id.clone());
            if id.is_some() && *u.pilih.borrow() != id {
                u.pilih.replace(id);
                u.lawan.replace(None);
                u.gambar();
                u.gulung.vadjustment().set_value(0.);
            }
        });
        // Memilih sesi waktu memilih PC berarti kembali ke halaman sesi.
        let u = self.clone();
        self.daftar.connect_row_activated(move |_, _| if u.halaman() == "pc" { u.tab[0].set_active(true) });
        k
    }

    fn kanan(self: &Rc<Self>) -> Kotak {
        let kepala = Kotak::builder().spacing(6).build();
        tepi(&kepala, 10, 20, 10, 24);
        for (t, nama) in self.tab.iter().zip(["sesi", "setting"]) {
            kepala.append(t);
            let u = self.clone();
            t.connect_toggled(move |t| if t.is_active() { u.ke(if nama == "sesi" && u.sesi.borrow().is_empty() { "kosong" } else { nama }) });
        }
        let otomatis = centang("Open second monitor with GTA", pengguna(&self.lok).layar_otomatis);
        otomatis.set_hexpand(true);
        otomatis.set_halign(Align::End);
        otomatis.set_margin_end(12);
        let l = self.lok.clone();
        otomatis.connect_toggled(move |c| { ubah_pengguna(&l, |p| p.layar_otomatis = c.is_active()); });
        kepala.append(&otomatis);
        let buka = tombol_teks("Open now", 15., || {
            if let Ok(p) = std::env::current_exe() && let Err(e) = Command::new(p).arg("layar").spawn() {
                eprintln!("monitor kedua tidak terbuka: {e}");
            }
        });
        buka.add_css_class("tepi-16");
        kepala.append(&buka);

        tepi(&self.atas, 12, 20, 0, 24);
        self.atas.set_height_request(334);
        tepi(&self.bawah, 14, 20, 24, 24);
        self.bawah.set_height_request(594);
        self.isi.append(&self.atas);
        self.isi.append(&self.bawah);
        let u = self.clone();
        self.gulung.vadjustment().connect_value_changed(move |a| {
            // Kepala pendek muncul begitu putusannya tertutup.
            u.kecil.set_reveal_child(a.value() > sesi::TINGGI - sesi::TINGGI_KECIL + 60.);
            u.kabel.queue_draw();
        });
        let sesi = Overlay::builder().child(&self.gulung).build();
        sesi.add_overlay(&self.kecil);
        tepi(&self.kelompok, 8, 20, 24, 156);
        let g = gulung(&self.kelompok);
        let kabel = self.kabel.clone();
        g.vadjustment().connect_value_changed(move |_| kabel.queue_draw());
        self.tumpuk.add_named(&sesi, Some("sesi"));
        self.tumpuk.add_named(&g, Some("setting"));
        let k = kolom(0);
        k.append(&kepala);
        k.append(&self.tumpuk);
        k
    }

    fn halaman(&self) -> glib::GString {
        self.tumpuk.visible_child_name().unwrap_or_default()
    }

    /// Halaman PC dan halaman kosong dibuat waktu dibuka, supaya fotonya tidak dimuat percuma.
    fn ke(self: &Rc<Self>, nama: &str) {
        for lama in ["pc", "kosong"] {
            if lama != nama && let Some(w) = self.tumpuk.child_by_name(lama) {
                self.tumpuk.remove(&w);
            }
        }
        if self.tumpuk.child_by_name(nama).is_none() {
            let w = if nama == "pc" { gulung(&self.pilih_pc()) } else { gulung(&self.belum_ada()) };
            self.tumpuk.add_named(&w, Some(nama));
        }
        self.tumpuk.set_visible_child_name(nama);
        self.tandai();
    }

    fn waktu_berubah(&self) -> Option<SystemTime> {
        self.lok.sesi().metadata().and_then(|m| m.modified()).ok()
    }

    fn muat(self: &Rc<Self>) {
        self.versi.set(self.waktu_berubah());
        let terbaru_lama = self.sesi.borrow().first().map(|s| s.id.clone());
        self.sesi.replace(semua_sesi(&self.lok));
        // Ikut ke sesi terbaru, kecuali pemakai sedang membuka sesi lain.
        if *self.pilih.borrow() == terbaru_lama {
            self.pilih.replace(self.sesi.borrow().first().map(|s| s.id.clone()));
        }
        self.sibuk.set(true);
        for (d, (semua, f)) in self.saringan.iter().zip(SARINGAN) {
            let lama = d.selected_item().and_downcast::<gtk::StringObject>().map(|s| s.string().to_string());
            let mut v = vec![semua.to_string()];
            for x in self.sesi.borrow().iter().map(f) {
                if !v.contains(&x) {
                    v.push(x);
                }
            }
            d.set_model(Some(&gtk::StringList::new(&v.iter().map(String::as_str).collect::<Vec<_>>())));
            d.set_selected(lama.and_then(|l| v.iter().position(|x| *x == l)).unwrap_or(0) as u32);
        }
        self.sibuk.set(false);
        self.saring_ulang();
        self.gambar();
        let halaman = self.halaman();
        if self.sesi.borrow().is_empty() {
            self.ke("kosong");
            self.tab[0].set_active(true);
        } else if halaman == "kosong" {
            self.ke("sesi");
        }
    }

    fn saring_ulang(self: &Rc<Self>) {
        if self.sibuk.replace(true) {
            return;
        }
        let sesi = self.sesi.borrow();
        let cocok = |s: &Sesi| self.saringan.iter().zip(SARINGAN).all(|(d, (_, f))| d.selected() == 0 || d.selected_item().and_downcast::<gtk::StringObject>().is_none_or(|x| x.string() == f(s)));
        let p = pengguna(&self.lok);
        self.daftar.remove_all();
        let baris: Vec<Baris> = sesi.iter().filter(|s| cocok(s)).map(|s| Baris::baru(s, &p)).collect();
        for b in &baris {
            self.daftar.append(&b.baris);
            self.bisa_ditarik(b);
            if Some(&b.id) == self.pilih.borrow().as_ref() {
                self.daftar.select_row(Some(&b.baris));
            }
        }
        self.kosong.set_visible(sesi.is_empty());
        self.tak_cocok.set_visible(!sesi.is_empty() && baris.is_empty());
        self.gambar_kelompok(sesi.iter().filter(|s| cocok(s)));
        self.baris.replace(baris);
        self.sibuk.set(false);
        self.tandai();
    }

    /// Warna baris dan colokannya mengikuti halaman yang terbuka.
    fn tandai(&self) {
        let (halaman, pilih, banding) = (self.halaman(), self.pilih.borrow(), self.banding.borrow());
        let tarik = self.tarik.borrow();
        let simpul = self.simpul.borrow();
        for b in self.baris.borrow().iter() {
            let id = Some(&b.id);
            b.atur(match halaman.as_str() {
                "sesi" if id == pilih.as_ref() => Peran::Ini,
                "sesi" if tarik.is_some() => if tarik.as_ref().map(|t| &t.id) == id { Peran::Ditarik } else { Peran::Biasa },
                "sesi" if id == banding.as_ref() => Peran::Lawan,
                "setting" => match simpul.iter().find(|s| s.1.contains(&b.id)) {
                    Some(s) if pilih.as_ref().is_some_and(|p| s.1.contains(p)) => Peran::Sama,
                    Some(_) => Peran::Ikut,
                    None => Peran::Biasa,
                },
                _ => Peran::Biasa,
            });
        }
        self.kabel.queue_draw();
    }

    fn pembanding<'a>(&self, semua: &'a [Sesi], s: &Sesi, p: &Pengguna) -> Option<&'a Sesi> {
        let cari = |id: Option<&String>| id.and_then(|id| semua.iter().find(|x| x.id == *id && x.id != s.id && x.ringkas.menit >= MIN_MENIT));
        if s.ringkas.menit < MIN_MENIT {
            return None;
        }
        cari(self.lawan.borrow().as_ref()).or_else(|| cari(p.patokan.as_ref())).or_else(|| pembanding(semua, s))
    }

    fn gambar(self: &Rc<Self>) {
        self.gambar_atas();
        self.gambar_bawah();
    }

    fn kasus(self: &Rc<Self>, pc: Pc) -> Rc<Kasus> {
        if let Some((lama, k)) = &*self.kasus.borrow() {
            if *lama == pc {
                return k.clone();
            }
            self.isi.remove(&k.papan.akar);
        }
        let k = Rc::new(Kasus::baru(&self.lok, pc));
        self.isi.prepend(&k.papan.akar);
        self.kecil.set_child(Some(&k.kecil.akar));
        k.ganti.set_visible(ada_foto_sendiri(&self.lok));
        let u = self.clone();
        k.ganti.connect_clicked(move |_| {
            u.tab.iter().for_each(|t| t.set_active(false));
            u.ke("pc");
        });
        self.kasus.replace(Some((pc, k.clone())));
        k
    }

    /// Gambar PC, putusan, dan jumlah frame. Ikut berubah selama colokan ditarik.
    fn gambar_atas(self: &Rc<Self>) {
        kosongkan(&self.atas);
        let (sesi, p) = (self.sesi.borrow(), pengguna(&self.lok));
        let Some(s) = sesi.iter().find(|s| Some(&s.id) == self.pilih.borrow().as_ref()) else { return };
        let ditarik = self.tarik.borrow().as_ref().and_then(|t| sesi.iter().find(|s| s.id == t.id));
        let b = self.pembanding(&sesi, s, &p);
        self.banding.replace(b.map(|b| b.id.clone()));
        self.kasus(foto::pc(&self.lok, &p)).perbarui(s, b, ditarik.is_some());
        self.atas.append(&sesi::kepala_putusan(s, b, ditarik, ditarik.is_some_and(|d| p.patokan.as_ref() == Some(&d.id))));

        let b = ditarik.or(b);
        let lain: Vec<&Sesi> = sesi.iter().filter(|x| x.id != s.id && x.ringkas.menit >= MIN_MENIT).collect();
        if s.ringkas.menit >= MIN_MENIT && !lain.is_empty() {
            let nama: Vec<String> = lain.iter().map(|x| {
                let setting = ringkas_setting(x);
                format!("{}, {}, {}", tanggal(x.mulai), x.port, setting.rsplit_once(", ").map_or(setting.as_str(), |x| x.0))
            }).collect();
            let d = turun(15.);
            d.set_model(Some(&gtk::StringList::new(&nama.iter().map(String::as_str).collect::<Vec<_>>())));
            d.set_selected(b.and_then(|b| lain.iter().position(|x| x.id == b.id)).map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
            d.set_hexpand(true);
            let (u, id): (_, Vec<String>) = (self.clone(), lain.iter().map(|x| x.id.clone()).collect());
            d.connect_selected_notify(move |d| {
                if let Some(i) = id.get(d.selected() as usize) {
                    u.lawan.replace(Some(i.clone()));
                    // Pilihannya ikut diganti, jadi tunggu sampai ia selesai menutup.
                    let u = u.clone();
                    glib::idle_add_local_once(move || {
                        u.gambar();
                        if let Some(d) = u.atas.observe_children().item(1).and_downcast::<Kotak>().and_then(|k| k.last_child()) {
                            d.grab_focus();
                        }
                    });
                }
            });
            let k = Kotak::builder().spacing(12).build();
            let t = Tulisan::baru(biasa(15., TERANG), "Compare with").label;
            d.update_relation(&[gtk::accessible::Relation::LabelledBy(&[t.upcast_ref()])]);
            k.append(&t);
            k.append(&d);
            self.atas.append(&k);
        }
        self.atas.append(&sesi::frame_sedetik(s, b).akar);
        self.tandai();
    }

    fn gambar_bawah(self: &Rc<Self>) {
        kosongkan(&self.bawah);
        let (sesi, p) = (self.sesi.borrow(), pengguna(&self.lok));
        let Some(s) = sesi.iter().find(|s| Some(&s.id) == self.pilih.borrow().as_ref()) else { return };
        let (u, u2, id) = (self.clone(), self.clone(), s.id.clone());
        let rasa = move || u.perbarui_ket();
        let patokan = move |aktif: bool| {
            ubah_pengguna(&u2.lok, |p| p.patokan = aktif.then(|| id.clone()));
            u2.perbarui_ket();
            let u = u2.clone();
            glib::idle_add_local_once(move || {
                // Isinya dibuat ulang, jadi fokus dan gulirannya dikembalikan.
                let geser = u.gulung.vadjustment();
                let tadi = geser.value();
                u.gambar();
                if let Some(c) = u.centang_patokan() {
                    c.grab_focus();
                }
                glib::timeout_add_local_once(Duration::from_millis(30), move || geser.set_value(tadi));
            });
        };
        let (k, c) = sesi::rincian(&self.lok, &p, s, self.pembanding(&sesi, s, &p), rasa, patokan);
        c.set_widget_name("patokan");
        self.bawah.append(&k);
    }

    fn centang_patokan(&self) -> Option<Widget> {
        self.bawah.first_child()?.last_child()?.last_child().filter(|w| w.widget_name() == "patokan")
    }

    fn perbarui_ket(&self) {
        let (sesi, p) = (self.sesi.borrow(), pengguna(&self.lok));
        for b in self.baris.borrow().iter() {
            if let Some(s) = sesi.iter().find(|s| s.id == b.id) {
                b.perbarui_ket(s, &p);
            }
        }
    }

    fn bisa_ditarik(self: &Rc<Self>, b: &Baris) {
        let g = GestureDrag::new();
        let (u, id, pegangan) = (self.clone(), b.id.clone(), b.pegangan.downgrade());
        g.connect_drag_update(move |g, dx, dy| {
            if u.halaman() != "sesi" || Some(&id) == u.pilih.borrow().as_ref() || (u.tarik.borrow().is_none() && dx.hypot(dy) < 6.) {
                return;
            }
            let (Some((x, y)), Some(w)) = (g.start_point(), pegangan.upgrade()) else { return };
            g.set_state(gtk::EventSequenceState::Claimed);
            if let Some(p) = w.compute_point(&u.kabel, &Point::new((x + dx) as f32, (y + dy) as f32)) {
                u.tarik_ke(&id, f64::from(p.x()), f64::from(p.y()));
            }
        });
        let u = self.clone();
        g.connect_drag_end(move |_, _, _| u.lepas(true));
        let u = self.clone();
        g.connect_cancel(move |_, _| u.lepas(false));
        b.pegangan.add_controller(g);
    }

    fn tarik_ke(self: &Rc<Self>, id: &str, x: f64, y: f64) {
        let baru = self.tarik.borrow().is_none();
        if baru {
            let sesi = self.sesi.borrow();
            let Some(t) = sesi.iter().find(|s| s.id == id) else { return };
            let ini_cukup = sesi.iter().any(|s| Some(&s.id) == self.pilih.borrow().as_ref() && s.ringkas.menit >= MIN_MENIT);
            let boleh = ini_cukup && t.ringkas.menit >= MIN_MENIT;
            self.petunjuk.isi(&if boleh { format!("Drop on the lower port to compare with {}", tanggal(t.mulai)) } else { format!("Both sessions need at least {MIN_MENIT} minutes to compare") });
            self.tarik.replace(Some(Tarik { id: id.into(), x, y, boleh }));
            self.gulung.vadjustment().set_value(0.);
        } else if let Some(t) = self.tarik.borrow_mut().as_mut() {
            (t.x, t.y) = (x, y);
        }
        if baru {
            self.gambar_atas();
        }
        let l = &self.petunjuk.label;
        let (lebar, tinggi) = (f64::from(l.measure(gtk::Orientation::Horizontal, -1).1), 36.);
        l.set_margin_start((x + 34.).min(f64::from(self.kabel.width()) - lebar - 12.).max(0.) as i32);
        l.set_margin_top((y + 4.).min(f64::from(self.kabel.height()) - tinggi - 12.).max(0.) as i32);
        l.set_visible(true);
        self.kabel.queue_draw();
    }

    /// Kabel dilepas di gambar PC berarti jadi pembanding. Di tempat lain, batal.
    fn lepas(self: &Rc<Self>, boleh: bool) {
        let Some(t) = self.tarik.take() else { return };
        self.petunjuk.label.set_visible(false);
        let di_pc = self.kasus.borrow().as_ref().and_then(|(_, k)| k.papan.akar.compute_bounds(&self.kabel)).is_some_and(|b| b.contains_point(&Point::new(t.x as f32, t.y as f32)));
        if boleh && t.boleh && di_pc {
            self.lawan.replace(Some(t.id));
            self.gambar();
        } else {
            self.gambar_atas();
        }
    }

    fn gambar_kabel(&self, cr: &Context, w: f64, h: f64) -> Result<(), Error> {
        let titik = |a: &Widget, x: f64, y: f64| a.compute_point(&self.kabel, &Point::new(x as f32, y as f32)).map(|p| (f64::from(p.x()), f64::from(p.y())));
        let Some((_, atas)) = titik(self.tumpuk.upcast_ref(), 0., 0.) else { return Ok(()) };
        cr.rectangle(DAFTAR, atas, w - DAFTAR, h - atas);
        cr.clip();
        let baris = self.baris.borrow();
        // Colokan yang tergulir keluar tetap punya kabel dari tepi daftarnya.
        let colokan = |id: &String| baris.iter().find(|b| b.id == *id).and_then(|b| titik(b.colokan.upcast_ref(), 8., 8.)).map(|p| (DAFTAR, p.1.clamp(atas, h)));
        let pilih = self.pilih.borrow();
        match self.halaman().as_str() {
            "sesi" if !self.kecil.reveals_child() => {
                let kasus = self.kasus.borrow();
                let Some((_, k)) = &*kasus else { return Ok(()) };
                let akar: &Widget = k.papan.akar.upcast_ref();
                let batas = titik(akar, 0., sesi::TINGGI).map_or(h, |p| p.1);
                let lubang = k.lubang.map(|(x, y)| titik(akar, x, y));
                if let (Some(a), Some(b)) = (pilih.as_ref().and_then(colokan), lubang[0]) {
                    garis::kabel_sesi(cr, TERANG, || jalur(cr, a, b, a.1 > batas))?;
                }
                if let Some(t) = &*self.tarik.borrow() {
                    if let Some(a) = colokan(&t.id) {
                        garis::kabel_sesi(cr, LAMA, || jalur(cr, a, (t.x - 8., t.y), true))?;
                    }
                } else if let (Some(a), Some(b)) = (self.banding.borrow().as_ref().and_then(colokan), lubang[1]) {
                    garis::kabel_sesi(cr, LAMA, || jalur(cr, a, b, a.1 > batas))?;
                }
            }
            "setting" => for (k, id) in self.simpul.borrow().iter() {
                let warna = if pilih.as_ref().is_some_and(|p| id.contains(p)) { TERANG } else { 0x9FB0AE };
                let Some(b) = titik(k.upcast_ref(), -12., 52.) else { continue };
                for a in id.iter().filter_map(colokan) {
                    garis::kabel_sesi(cr, warna, || jalur(cr, a, b, false))?;
                }
            },
            _ => {}
        }
        Ok(())
    }

    /// Rata-rata per kombinasi setting, berbobot lama main.
    fn gambar_kelompok<'a>(&self, sesi: impl Iterator<Item = &'a Sesi>) {
        kosongkan(&self.kelompok);
        let kepala = kolom(2);
        kepala.set_height_request(64);
        kepala.append(&Tulisan::baru(tebal(24., TERANG), "Average frames in one second, by setting").label);
        kepala.append(&Tulisan::baru(biasa(15., REDUP), &format!("Light marks are the median and teal marks the lowest 5%, from sessions of at least {MIN_MENIT} minutes.")).lipat().label);
        self.kelompok.append(&kepala);
        let mut k: BTreeMap<String, Vec<&Sesi>> = BTreeMap::new();
        for s in sesi.filter(|s| s.ringkas.menit >= MIN_MENIT) {
            k.entry(format!("{}, {}", s.port, ringkas_setting(s))).or_default().push(s);
        }
        let rata = |v: &[&Sesi], f: fn(&Ringkas) -> Option<f64>| {
            let (jumlah, bobot) = v.iter().filter_map(|s| Some((f(&s.ringkas)?, s.ringkas.menit))).fold((0., 0.), |a, x| (a.0 + x.0 * x.1, a.1 + x.1));
            (bobot > 0.).then(|| jumlah / bobot)
        };
        let mut v: Vec<_> = k.into_iter().map(|(nama, v)| (nama, rata(&v, |r| r.fps), v)).collect();
        v.sort_by(|a, b| b.1.unwrap_or(0.).total_cmp(&a.1.unwrap_or(0.)));
        if v.is_empty() {
            self.kelompok.append(&Tulisan::baru(biasa(17., TERANG), "No sessions are long enough yet.").label);
        }
        let mut simpul = vec![];
        for (nama, fps, v) in v {
            let p = Papan::lentur(660., 102.);
            p.akar.add_css_class("garis-atas");
            let menit = v.iter().map(|s| s.ringkas.menit).sum();
            let patah = rata(&v, |r| r.patah).map_or("frame gaps not recorded".into(), |p| format!("hitching {}", persen(p)));
            p.taruh(&Tulisan::baru(tebal(17., TERANG), &nama).muat(560.).label, di(0., 8.));
            p.tulis(di(0., 30.), biasa(15., REDUP), &format!("{} session{}, {} min, {patah}", v.len(), if v.len() == 1 { "" } else { "s" }, angka(menit, 0)));
            for (x, y, warna, huruf, tulis) in [(fps, 58., TERANG, angka_besar(24., 0.), 46.), (rata(&v, |r| r.fps_rendah), 78., LAMA_ISI, biasa(17., LAMA).baris(1.), 77.)] {
                let Some(x) = x else { continue };
                p.taruh(&isi::frame(560, 13, x, warna, 6.), sampai(0., y, 100., 13.));
                p.tulis(di(-70., tulis), huruf, &angka(x, 1));
            }
            self.kelompok.append(&p.akar);
            simpul.push((p.akar, v.iter().map(|s| s.id.clone()).collect()));
        }
        self.simpul.replace(simpul);
    }

    fn pilih_pc(self: &Rc<Self>) -> Kotak {
        let k = kolom(0);
        tepi(&k, 16, 20, 24, 24);
        k.append(&Tulisan::baru(tebal(26., TERANG), "Which PC do you want to see?").label);
        let t = Tulisan::baru(biasa(17., REDUP), "The second monitor, the strip and this window all switch to the PC you pick.").lipat();
        t.label.set_margin_top(6);
        k.append(&t.label);
        let kini = foto::pc(&self.lok, &pengguna(&self.lok));
        let pilihan = Kotak::builder().spacing(20).margin_top(19).build();
        let mut pertama: Option<CheckButton> = None;
        for (pc, simpan, nama, ket) in [
            (Pc::Ai, PilihanPc::Ai, "AI-made PC", "Comes with the app"),
            (Pc::Mb530p, PilihanPc::Mb530p, "Your PC, MB530P", "Rebuilt from your photos, kept only on this computer"),
        ] {
            let (gambar, f, tutup) = contoh_pc(&self.lok, pc);
            let teks = kolom(4);
            teks.append(&Tulisan::baru(tebal(20., TERANG), nama).label);
            teks.append(&Tulisan::baru(biasa(15., REDUP).baris(1.35), ket).lipat().label);
            let c = CheckButton::builder().child(&teks).css_classes(["pilih-pc"]).build();
            if let Some(r) = c.first_child() {
                r.set_valign(Align::Start);
            }
            c.set_group(pertama.as_ref());
            pertama.get_or_insert(c.clone());
            tepi(&c, 15, 17, 0, 17);
            let kartu = kolom(0);
            kartu.set_size_request(386, 492);
            kartu.append(&gambar);
            kartu.append(&c);
            let klik = GestureClick::new();
            let c2 = c.clone();
            klik.connect_released(move |_, _, _, _| c2.set_active(true));
            kartu.add_controller(klik);
            let kartu2 = kartu.clone();
            let tampil = move |aktif: bool| {
                kartu2.set_css_classes(if aktif { &["kartu-pc", "dipilih"] } else { &["kartu-pc"] });
                tutup.set_visible(!aktif);
                f.atur(if aktif { Temps { cpu: 95., gpu_hotspot: 97., gpu_edge: 79., ram: [47., 45.], ssd: 41., lan: 50. } } else { DINGIN }, Look::All);
            };
            c.set_active(pc == kini);
            tampil(pc == kini);
            let u = self.clone();
            c.connect_toggled(move |c| {
                tampil(c.is_active());
                if c.is_active() {
                    ubah_pengguna(&u.lok, |p| p.pc = simpan);
                    u.gambar_atas();
                }
            });
            pilihan.append(&kartu);
        }
        k.append(&pilihan);
        let u = self.clone();
        let selesai: Button = tombol_utama("Done", 18., move || u.tab[0].set_active(true));
        selesai.add_css_class("selesai");
        selesai.set_halign(Align::Start);
        selesai.set_margin_top(24);
        k.append(&selesai);
        k
    }

    /// Gambar PC yang belum tersambung ke sesi apa pun.
    fn belum_ada(&self) -> Kotak {
        let pc = foto::pc(&self.lok, &pengguna(&self.lok));
        let p = Papan::lentur(836., 756.);
        let (x, y, w, h, lebar) = if pc == Pc::Ai { (-72., 43.2, 1036.8, 583.2, 964.) } else { (-140.6, 0., 1065.6, 599.4, 925.) };
        let f = Foto::baru(&self.lok, pc, potongan([x, y, w, h], [0., y, lebar, h]), lebar as usize, h as usize);
        f.atur(DINGIN, Look::All);
        p.taruh(&f.gambar, kotak(0., y, lebar, h));
        p.taruh(&Kotak::builder().css_classes(["tutup-kiri"]).build(), kotak(0., 0., if pc == Pc::Ai { 98. } else { 81. }, 756.));
        p.taruh(&Kotak::builder().css_classes(["tutup-kanan"]).build(), kotak(lebar - 90., 0., 90., 756.));
        if pc == Pc::Mb530p {
            p.taruh(&kaca(&self.lok, 565, 540, 0.4, &[("liverpool-photo", [22.2, 27.8, 65.6, 87.1]), ("captain-photo", [461.4, 27.8, 77., 87.7]), ("ferrari-photo", [22.2, 427.7, 65.5, 77.9])]), kotak(112., 18., 565., 540.));
        }
        for (x, y) in if pc == Pc::Ai { [(80., 270.4), (80., 403.6)] } else { [(74., 210.), (74., 300.)] } {
            p.taruh(&garis::colokan(28, REDUP, 2., [5., 5.]), di(x, y));
        }
        p.taruh(&Kotak::builder().css_classes(["dasar"]).build(), sampai(0., 586., 0., 170.));
        p.tulis(di(24., 608.), angka_besar(40., 0.), "Your first session will show up here");
        let t = Tulisan::baru(biasa(17., TERANG).baris(1.35), "Start GTA VI with PengVIn and play as usual. The session is recorded in the background and appears after you close the game. Vodka logs from the Windows partition are read too.").lipat();
        p.taruh(&t.label, sampai(24., 658., 24., 0.));
        p.akar
    }

    /// Keadaan yang butuh tetikus, untuk difoto: `gulir`, atau `tarik=<id sesi>`.
    #[cfg(feature = "foto")]
    fn uji(self: &Rc<Self>) {
        let (u, mau) = (self.clone(), std::env::var("CATATAN_GTA_UJI").unwrap_or_default());
        glib::timeout_add_local_once(Duration::from_millis(900), move || {
            if mau == "gulir" {
                let a = u.gulung.vadjustment();
                a.set_value(a.upper());
            } else if let Some(id) = mau.strip_prefix("tarik=") {
                u.tarik_ke(id, 536., 422.);
            } else if let Some(id) = mau.strip_prefix("lepas=") {
                u.tarik_ke(id, 536., 422.);
                u.lepas(true);
            } else if let Some(v) = mau.strip_prefix("saring=") {
                for (d, i) in u.saringan.iter().zip(v.split(',')) {
                    d.set_selected(i.parse().unwrap_or(0));
                }
            } else if mau == "patokan" {
                let a = u.gulung.vadjustment();
                a.set_value(a.upper());
                if let Some(c) = u.centang_patokan() {
                    c.activate();
                }
            } else if mau == "turun" {
                if let Some(d) = u.atas.observe_children().item(1).and_downcast::<Kotak>().and_then(|k| k.last_child()).and_then(|d| d.first_child()) {
                    d.activate();
                }
            } else if mau == "fokus" {
                // Urutan Tab, untuk memastikan semuanya terjangkau dengan keyboard.
                let Some(w) = u.daftar.root().and_downcast::<gtk::Window>() else { return };
                let sisa = Cell::new(40);
                glib::timeout_add_local(Duration::from_millis(50), move || {
                    w.child_focus(gtk::DirectionType::TabForward);
                    if let Some(f) = gtk::prelude::GtkWindowExt::focus(&w) {
                        let mut teks = f.tooltip_text().map(String::from).unwrap_or_default();
                        let mut antre = vec![f.clone()];
                        while let (true, Some(a)) = (teks.is_empty(), antre.pop()) {
                            teks = a.downcast_ref::<gtk::Label>().map(|l| l.text().to_string()).unwrap_or_default();
                            antre.extend(a.last_child().into_iter().chain(a.prev_sibling().filter(|_| a != f)));
                        }
                        eprintln!("fokus: {} {teks:?}", f.css_name());
                    }
                    sisa.set(sisa.get() - 1);
                    if sisa.get() == 0 { glib::ControlFlow::Break } else { glib::ControlFlow::Continue }
                });
            } else if let Some(i) = mau.strip_prefix("baris=").and_then(|t| t.parse::<i32>().ok()) {
                u.daftar.select_row(u.daftar.row_at_index(i).as_ref());
            }
        });
    }
}

const DINGIN: Temps = Temps { cpu: 44., gpu_hotspot: 41., gpu_edge: 38., ram: [39., 38.], ssd: 38., lan: 48. };

/// Contoh gambar satu PC di halaman pemilih, dan kaca yang menutupnya kalau tidak dipilih.
fn contoh_pc(lok: &Lokasi, pc: Pc) -> (Kotak, Foto, gtk::Picture) {
    let p = Papan::baru(380., 392., false);
    p.akar.add_css_class("dasar");
    let (utuh, bingkai) = if pc == Pc::Ai { ([-107.7, 38.6, 555.8, 312.7], [0., 38.6, 380., 312.7]) } else { ([-144.3, 14.1, 633.6, 356.4], [0., 14.1, 380., 356.4]) };
    let f = Foto::baru(lok, pc, potongan(utuh, bingkai), 380, bingkai[3] as usize);
    p.taruh(&f.gambar, kotak(0., bingkai[1], 380., bingkai[3]));
    let tutup = if pc == Pc::Ai { kaca(lok, 345, 313, 0.3, &[]) } else { kaca(lok, 336, 321, 0.3, &[("liverpool-photo", [13.2, 16.5, 39., 51.8]), ("captain-photo", [274.3, 16.5, 45.8, 52.1]), ("ferrari-photo", [13.2, 254.4, 39., 46.3])]) };
    p.taruh(&tutup, if pc == Pc::Ai { kotak(1.5, 38.6, 345., 313.) } else { kotak(6.2, 24.6, 336., 321.) });
    (p.akar, f, tutup)
}

/// Lengkung dari colokan ke lubangnya. Kalau `menyusur`, kabelnya naik di tepi daftar dulu supaya tidak menutupi tulisan.
fn jalur(cr: &Context, (x0, y0): (f64, f64), (x1, y1): (f64, f64), menyusur: bool) {
    cr.move_to(x0, y0);
    if !menyusur {
        let t = (x1 - x0) / 2.;
        cr.curve_to(x0 + t, y0, x0 + t, y1, x1, y1);
        return;
    }
    let (d, arah) = ((y1 - y0).abs(), (y1 - y0).signum());
    let (a, b) = ((d * 0.543).min(88.) * arah, (d * 0.457).min(74.) * arah);
    let x = x0 + 12.;
    cr.curve_to(x0 + 20., y0, x, y0 + a * 0.66, x, y0 + a);
    cr.line_to(x, y1 - b);
    cr.curve_to(x, y1 - b * 0.324, x0 + 42., y1, x1, y1);
}
