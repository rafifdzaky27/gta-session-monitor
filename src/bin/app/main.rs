mod daftar;
mod foto;
mod garis;
mod gaya;
mod hasil;
mod isi;
mod layar;
mod monitor;
mod papan;
mod sesi;
mod strip;
mod utama;

use catatan_gta::dasar::Lokasi;
use gtk::{Application, gdk, glib, prelude::*};
use std::{env, rc::Rc};

const ID: &str = "local.catatan_gta";

fn main() -> glib::ExitCode {
    // Gambar pakai CPU: jendela ini jarang berubah, dan GPU sedang dipakai game.
    if env::var_os("GSK_RENDERER").is_none() {
        // SAFETY: belum ada thread lain di titik ini.
        unsafe { env::set_var("GSK_RENDERER", "cairo") };
    }
    let kedua = env::args().nth(1).as_deref() == Some("layar");
    let lok = Rc::new(Lokasi::baku());
    if let Err(e) = lok.siapkan() {
        eprintln!("catatan-gta: {e}");
        return glib::ExitCode::FAILURE;
    }
    let app = Application::builder().application_id(if kedua { format!("{ID}.layar") } else { ID.into() }).build();
    app.connect_startup(|_| {
        if let Some(d) = gdk::Display::default() {
            gaya::pasang_css(&d);
        }
        if let Some(s) = gtk::Settings::default() {
            s.set_gtk_interface_color_scheme(gtk::InterfaceColorScheme::Dark);
        }
    });
    app.connect_activate(move |app| {
        if kedua { layar::buka(app, &lok) } else { utama::buka(app, &lok) }
        #[cfg(feature = "foto")]
        foto(app);
    });
    app.run_with_args::<&str>(&[])
}

/// Simpan isi jendela ke CATATAN_GTA_FOTO lalu keluar. Untuk memeriksa tampilan tanpa membukanya di layar.
#[cfg(feature = "foto")]
fn foto(app: &Application) {
    let Some(path) = env::var_os("CATATAN_GTA_FOTO") else { return };
    let angka = |nama: &str| env::var(nama).ok().and_then(|t| t.parse::<i32>().ok());
    // Opsional: pakai jendela setinggi sekian, tekan tombol berurutan (dipisah "|"), dan tunggu lebih lama.
    if let (Some(w), Some(t)) = (app.windows().first(), angka("CATATAN_GTA_TINGGI")) {
        w.set_default_size(angka("CATATAN_GTA_LEBAR").unwrap_or(1240), t);
    }
    let mut tekan: Vec<String> = env::var("CATATAN_GTA_TEKAN").map_or(vec![], |t| t.split('|').rev().map(Into::into).collect());
    let (app, mut tunggu) = (app.clone(), angka("CATATAN_GTA_TUNGGU").unwrap_or(1500) / 100);
    glib::timeout_add_local(std::time::Duration::from_millis(100), move || {
        tunggu -= 1;
        let Some(w) = app.windows().into_iter().next().filter(|_| tunggu <= 0) else { return glib::ControlFlow::Continue };
        if let Some(nama) = tekan.pop() {
            match cari_tombol(w.upcast_ref(), &nama) {
                Some(b) => b.emit_clicked(),
                None => eprintln!("tombol {nama:?} tidak ada"),
            }
            tunggu = 12;
            return glib::ControlFlow::Continue;
        }
        // Pilihan yang sedang terbuka punya permukaan sendiri, jadi difoto sendiri.
        let isi = cari_popover(w.upcast_ref()).unwrap_or(w.clone().upcast());
        let s = gtk::Snapshot::new();
        gtk::WidgetPaintable::new(Some(&isi)).snapshot(&s, isi.width() as f64, isi.height() as f64);
        // Kosong kalau jendelanya sedang digambar ulang: coba lagi.
        let (Some(n), Some(r)) = (s.to_node(), w.renderer()) else { return glib::ControlFlow::Continue };
        println!("foto {}x{} {:?}", w.width(), w.height(), r.render_texture(n, None).save_to_png(&path));
        app.quit();
        glib::ControlFlow::Break
    });
}

#[cfg(feature = "foto")]
fn cari_popover(w: &gtk::Widget) -> Option<gtk::Widget> {
    if w.is::<gtk::Popover>() && w.is_mapped() {
        return Some(w.clone());
    }
    std::iter::successors(w.first_child(), |a| a.next_sibling()).find_map(|a| cari_popover(&a))
}

/// Tombol yang tampil, dicari dari keterangan atau tulisannya.
#[cfg(feature = "foto")]
fn cari_tombol(w: &gtk::Widget, nama: &str) -> Option<gtk::Button> {
    if !w.is_mapped() {
        return None;
    }
    if let Some(b) = w.downcast_ref::<gtk::Button>() {
        let isi = b.child();
        let teks = isi.clone().and_downcast::<gtk::Label>().or(isi.and_then(|k| k.last_child()).and_downcast()).map(|l| l.text());
        if b.tooltip_text().or(b.label()).or(teks).is_some_and(|t| t == nama) {
            return Some(b.clone());
        }
    }
    let mut anak = w.first_child();
    while let Some(a) = anak {
        if let Some(b) = cari_tombol(&a, nama) {
            return Some(b);
        }
        anak = a.next_sibling();
    }
    None
}
