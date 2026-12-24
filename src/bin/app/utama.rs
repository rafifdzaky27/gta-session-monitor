//! Aplikasi utama: daftar sesi di kiri, isi sesi dan perbandingannya di kanan.

use crate::{hasil_lama::{self as hasil, Bentuk}, widget::*};
use catatan_gta::{banding::*, dasar::Lokasi, model::*, simpanan::{pengguna, semua_sesi, ubah_pengguna}};
use gtk::{Align, Application, ApplicationWindow, Box as Kotak, CheckButton, DropDown, Entry, Grid, ListBox, PolicyType, ScrolledWindow, Stack, glib, prelude::*};
use std::{cell::RefCell, collections::BTreeMap, process::Command, rc::Rc, time::{Duration, SystemTime}};

type Saring = (&'static str, fn(&Sesi) -> String);
const SARINGAN: [Saring; 3] = [
    ("Semua pemain", |s| s.pemain.clone().unwrap_or_else(|| "Nggak diketahui".into())),
    ("Semua port", |s| s.port.clone()),
    ("Semua preset", |s| nilai("Preset", s.setting.get("Preset").unwrap_or(&serde_json::Value::Null))),
];

struct Utama {
    lok: Rc<Lokasi>,
    sesi: RefCell<Vec<Sesi>>,
    tampil: RefCell<Vec<usize>>,
    daftar: ListBox,
    saringan: Vec<DropDown>,
    detail: Kotak,
    kelompok: Kotak,
    pilih: RefCell<Option<String>>,
    lawan: RefCell<Option<String>>,
    versi: RefCell<Option<SystemTime>>,
    sibuk: RefCell<bool>,
}

fn gulung(isi: &impl IsA<gtk::Widget>) -> ScrolledWindow {
    ScrolledWindow::builder().child(isi).hscrollbar_policy(PolicyType::Never).vexpand(true).build()
}

pub fn buka(app: &Application, lok: &Rc<Lokasi>) {
    if let Some(w) = app.active_window() {
        w.present();
        return;
    }
    let w = ApplicationWindow::builder().application(app).title("Catatan GTA").default_width(1240).default_height(860).build();
    let daftar = ListBox::new();
    let saringan: Vec<_> = SARINGAN.iter().map(|_| DropDown::from_strings(&[])).collect();
    let u = Rc::new(Utama { lok: lok.clone(), sesi: RefCell::default(), tampil: RefCell::default(), daftar, saringan, detail: kolom(14), kelompok: kolom(14), pilih: RefCell::default(), lawan: RefCell::default(), versi: RefCell::default(), sibuk: RefCell::new(false) });

    let kiri = kolom(0);
    kiri.set_width_request(350);
    kiri.set_css_classes(&["samping", "utama"]);
    let saring = kolom(8);
    tepi(&saring, 16, 16);
    for d in &u.saringan {
        saring.append(d);
        let u = u.clone();
        d.connect_selected_notify(move |_| u.saring_ulang());
    }
    kiri.append(&saring);
    kiri.append(&gulung(&u.daftar));

    let tumpuk = Stack::new();
    for (nama, isi) in [("sesi", &u.detail), ("setting", &u.kelompok)] {
        isi.add_css_class("utama");
        tepi(isi, 6, 24);
        isi.set_margin_bottom(24);
        tumpuk.add_named(&gulung(isi), Some(nama));
    }
    let tab_sesi = gtk::ToggleButton::builder().label("Sesi").css_classes(["datar"]).active(true).build();
    let tab_setting = gtk::ToggleButton::builder().label("Per setting").css_classes(["datar"]).group(&tab_sesi).build();
    let t = tumpuk.clone();
    tab_setting.connect_toggled(move |b| t.set_visible_child_name(if b.is_active() { "setting" } else { "sesi" }));
    let otomatis = CheckButton::builder().label("Buka monitor kedua waktu GTA jalan").active(pengguna(lok).layar_otomatis).hexpand(true).halign(Align::End).build();
    let l = lok.clone();
    otomatis.connect_toggled(move |c| { ubah_pengguna(&l, |p| p.layar_otomatis = c.is_active()); });
    let kepala = baris(8);
    tepi(&kepala, 14, 24);
    kepala.append(&tab_sesi);
    kepala.append(&tab_setting);
    kepala.append(&otomatis);
    kepala.append(&tombol("Buka monitor kedua", || {
        if let Ok(p) = std::env::current_exe() && let Err(e) = Command::new(p).arg("layar").spawn() {
            eprintln!("monitor kedua tidak terbuka: {e}");
        }
    }));
    let kanan = kolom(0);
    kanan.set_hexpand(true);
    kanan.append(&kepala);
    tumpuk.set_vexpand(true);
    kanan.append(&tumpuk);
    let akar = baris(0);
    akar.append(&kiri);
    akar.append(&kanan);
    w.set_child(Some(&akar));

    let u2 = u.clone();
    u.daftar.connect_row_selected(move |_, r| {
        if *u2.sibuk.borrow() {
            return;
        }
        let id = r.and_then(|r| u2.tampil.borrow().get(r.index() as usize).copied()).map(|i| u2.sesi.borrow()[i].id.clone());
        if id.is_some() && *u2.pilih.borrow() != id {
            u2.pilih.replace(id);
            u2.lawan.replace(None);
            u2.gambar_detail();
        }
    });
    u.muat();
    let lemah = w.downgrade();
    glib::timeout_add_local(Duration::from_secs(3), move || {
        if lemah.upgrade().is_none() {
            return glib::ControlFlow::Break;
        }
        if u.lok.sesi().metadata().and_then(|m| m.modified()).ok() != *u.versi.borrow() {
            u.muat();
        }
        glib::ControlFlow::Continue
    });
    w.present();
}

impl Utama {
    fn muat(self: &Rc<Self>) {
        self.versi.replace(self.lok.sesi().metadata().and_then(|m| m.modified()).ok());
        let terbaru_lama = self.sesi.borrow().first().map(|s| s.id.clone());
        self.sesi.replace(semua_sesi(&self.lok));
        // Ikut ke sesi terbaru, kecuali pemakai sedang membuka sesi lain.
        if *self.pilih.borrow() == terbaru_lama {
            self.pilih.replace(self.sesi.borrow().first().map(|s| s.id.clone()));
        }
        self.sibuk.replace(true);
        for (d, (semua, f)) in self.saringan.iter().zip(SARINGAN) {
            let lama = d.selected_item().and_downcast::<gtk::StringObject>().map(|s| s.string().to_string());
            let mut v = vec![semua.to_string()];
            for s in self.sesi.borrow().iter() {
                let x = f(s);
                if !v.contains(&x) {
                    v.push(x);
                }
            }
            d.set_model(Some(&gtk::StringList::new(&v.iter().map(String::as_str).collect::<Vec<_>>())));
            d.set_selected(lama.and_then(|l| v.iter().position(|x| *x == l)).unwrap_or(0) as u32);
        }
        self.sibuk.replace(false);
        self.saring_ulang();
        self.gambar_detail();
    }

    fn saring_ulang(self: &Rc<Self>) {
        if self.sibuk.replace(true) {
            return;
        }
        let sesi = self.sesi.borrow();
        let cocok = |s: &Sesi| self.saringan.iter().zip(SARINGAN).all(|(d, (_, f))| d.selected() == 0 || d.selected_item().and_downcast::<gtk::StringObject>().is_none_or(|x| x.string() == f(s)));
        let pilih: Vec<usize> = (0..sesi.len()).filter(|i| cocok(&sesi[*i])).collect();
        self.daftar.remove_all();
        let p = pengguna(&self.lok);
        for (n, i) in pilih.iter().enumerate() {
            let s = &sesi[*i];
            let k = kolom(3);
            let atas = baris(8);
            let t = teks(&tanggal(s.mulai), &["judul"]);
            t.set_hexpand(true);
            atas.append(&t);
            atas.append(&teks(&format!("{} fps", angka(s.ringkas.fps.unwrap_or(0.0), 1)), &["judul", "w-fps"]));
            k.append(&atas);
            k.append(&paragraf(&format!("{}, {}", s.port, ringkas_setting(s)), &["redup", "rinci"]));
            let mut ket = vec![format!("{} menit", angka(s.ringkas.menit, 0))];
            ket.extend(s.ringkas.patah.map(|x| format!("patah {}", persen(x))));
            ket.extend(s.pemain.clone());
            if let Some(c) = p.catatan.get(&s.id) {
                ket.extend(c.rasa.iter().cloned());
            }
            if p.patokan.as_ref() == Some(&s.id) {
                ket.push("patokan".into());
            }
            k.append(&paragraf(&ket.join(", "), &["redup", "rinci"]));
            self.daftar.append(&k);
            if Some(&s.id) == self.pilih.borrow().as_ref() {
                self.daftar.select_row(self.daftar.row_at_index(n as i32).as_ref());
            }
        }
        self.gambar_kelompok(pilih.iter().map(|i| &sesi[*i]));
        self.tampil.replace(pilih);
        self.sibuk.replace(false);
    }

    fn gambar_detail(self: &Rc<Self>) {
        kosongkan(&self.detail);
        let sesi = self.sesi.borrow();
        let Some(s) = sesi.iter().find(|s| Some(&s.id) == self.pilih.borrow().as_ref()) else {
            self.detail.append(&paragraf("Belum ada sesi. Main saja, nanti tercatat sendiri.", &["redup"]));
            return;
        };
        let p = pengguna(&self.lok);
        let cari = |id: Option<&String>| id.and_then(|id| sesi.iter().find(|x| x.id == *id && x.id != s.id));
        let b = cari(self.lawan.borrow().as_ref()).or_else(|| cari(p.patokan.as_ref())).or_else(|| pembanding(&sesi, s));

        let lain: Vec<&Sesi> = sesi.iter().filter(|x| x.id != s.id).collect();
        let nama: Vec<String> = lain.iter().map(|x| format!("{}, {}, {}, {} fps", tanggal(x.mulai), x.port, ringkas_setting(x), angka(x.ringkas.fps.unwrap_or(0.0), 1))).collect();
        let pilih = DropDown::from_strings(&nama.iter().map(String::as_str).collect::<Vec<_>>());
        pilih.set_selected(b.and_then(|b| lain.iter().position(|x| x.id == b.id)).map_or(gtk::INVALID_LIST_POSITION, |i| i as u32));
        pilih.set_hexpand(true);
        let (u, id): (_, Vec<String>) = (self.clone(), lain.iter().map(|x| x.id.clone()).collect());
        pilih.connect_selected_notify(move |d| {
            if let Some(i) = id.get(d.selected() as usize) {
                u.lawan.replace(Some(i.clone()));
                let u = u.clone();
                glib::idle_add_local_once(move || u.gambar_detail());
            }
        });
        let k = baris(12);
        k.append(&teks(&format!("{} dibanding", tanggal(s.mulai)), &["judul"]));
        k.append(&pilih);
        self.detail.append(&k);
        self.detail.append(&hasil::halaman(&self.lok, s, b, Bentuk::Utama));

        let r = hasil::rasa(&self.lok, &s.id);
        let e = Entry::builder().placeholder_text("Catatan bebas, misalnya: masih ghosting pas malam").text(p.catatan.get(&s.id).map_or("", |c| c.teks.as_str())).max_length(200).build();
        let (lok, id) = (self.lok.clone(), s.id.clone());
        e.connect_changed(move |e| { ubah_pengguna(&lok, |p| p.catatan.entry(id.clone()).or_default().teks = e.text().to_string()); });
        r.append(&e);
        let c = CheckButton::builder().label("Jadikan patokan, sesi lain dibandingkan dengan ini").active(p.patokan.as_ref() == Some(&s.id)).build();
        let (lok, id) = (self.lok.clone(), s.id.clone());
        c.connect_toggled(move |c| { ubah_pengguna(&lok, |p| p.patokan = c.is_active().then(|| id.clone())); });
        r.append(&c);
        self.detail.append(&kartu(&r, None, 18, 20));

        let semua = Grid::builder().column_spacing(24).row_spacing(4).margin_top(8).build();
        for (i, (k, v)) in s.setting.iter().enumerate() {
            semua.attach(&teks(k, &["redup"]), 0, i as i32, 1, 1);
            semua.attach(&teks(&nilai(k, v), &[]), 1, i as i32, 1, 1);
        }
        let k = kolom(0);
        k.append(&gtk::Expander::builder().label("Semua setting sesi ini").child(&semua).build());
        self.detail.append(&kartu(&k, None, 14, 20));
    }

    /// Rata-rata per kombinasi setting, berbobot lama main.
    fn gambar_kelompok<'a>(&self, sesi: impl Iterator<Item = &'a Sesi>) {
        kosongkan(&self.kelompok);
        self.kelompok.append(&teks("Rata-rata per setting", &["judul"]));
        self.kelompok.append(&paragraf("Hanya sesi dengan minimal 15 menit gameplay. Mengikuti saringan di kiri.", &["redup"]));
        let mut k: BTreeMap<String, Vec<&Sesi>> = BTreeMap::new();
        for s in sesi.filter(|s| s.ringkas.menit >= MIN_MENIT) {
            k.entry(format!("{}, {}", s.port, ringkas_setting(s))).or_default().push(s);
        }
        let rata = |v: &[&Sesi], f: fn(&Ringkas) -> Option<f64>| {
            let (jumlah, bobot) = v.iter().filter_map(|s| Some((f(&s.ringkas)?, s.ringkas.menit))).fold((0.0, 0.0), |a, x| (a.0 + x.0 * x.1, a.1 + x.1));
            (bobot > 0.0).then(|| jumlah / bobot)
        };
        let mut v: Vec<_> = k.into_iter().collect();
        v.sort_by(|a, b| rata(&b.1, |r| r.fps).unwrap_or(0.0).total_cmp(&rata(&a.1, |r| r.fps).unwrap_or(0.0)));
        let data = v.iter().map(|(nama, v)| {
            let menit = v.iter().map(|s| s.ringkas.menit).sum();
            let patah = rata(v, |r| r.patah).map_or(String::new(), |p| format!(", patah {}", persen(p)));
            (format!("{nama}  ({} sesi, {} menit{patah})", v.len(), angka(menit, 0)), rata(v, |r| r.fps).unwrap_or(0.0), rata(v, |r| r.fps_rendah).unwrap_or(0.0))
        }).collect();
        self.kelompok.append(&hasil::batang_setting(data));
    }
}
