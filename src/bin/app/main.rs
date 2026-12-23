mod grafik;
mod hasil;
mod layar;
mod monitor;
mod utama;
mod widget;

use catatan_gta::dasar::Lokasi;
use gtk::{Application, CssProvider, gdk, glib, prelude::*};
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
        let css = CssProvider::new();
        css.load_from_string(include_str!("gaya.css"));
        if let Some(d) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&d, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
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
    // Opsional: tekan tombol tertentu dulu, dan pakai jendela setinggi sekian.
    if let Some(w) = app.windows().into_iter().next() {
        if let Some(t) = env::var("CATATAN_GTA_TINGGI").ok().and_then(|t| t.parse().ok()) {
            w.set_default_size(1240, t);
        }
        if let Some(b) = env::var("CATATAN_GTA_TEKAN").ok().and_then(|t| cari_tombol(w.upcast_ref(), &t)) {
            b.emit_clicked();
        }
    }
    let (app, mut coba) = (app.clone(), 0);
    glib::timeout_add_local(std::time::Duration::from_millis(130), move || {
        coba += 1;
        let Some(w) = app.windows().into_iter().next().filter(|_| coba > 4) else { return glib::ControlFlow::Continue };
        let s = gtk::Snapshot::new();
        gtk::WidgetPaintable::new(Some(&w)).snapshot(&s, w.width() as f64, w.height() as f64);
        // Kosong kalau jendelanya sedang digambar ulang: coba lagi.
        let (Some(n), Some(r)) = (s.to_node(), w.renderer()) else { return glib::ControlFlow::Continue };
        println!("foto {}x{} {:?}", w.width(), w.height(), r.render_texture(n, None).save_to_png(&path));
        app.quit();
        glib::ControlFlow::Break
    });
}

#[cfg(feature = "foto")]
fn cari_tombol(w: &gtk::Widget, nama: &str) -> Option<gtk::Button> {
    if let Some(b) = w.downcast_ref::<gtk::Button>().filter(|b| b.label().is_some_and(|l| l == nama)) {
        return Some(b.clone());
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
