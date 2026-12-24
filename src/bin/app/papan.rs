//! Papan dengan koordinat tetap, seperti di desain. Layar penuh diskala utuh ke ukuran monitornya.

use crate::gaya::{Gaya, Tulisan};
use gtk::{Box as Kotak, Orientation, Overflow, Widget, glib, prelude::*, subclass::prelude::*};

/// Tempat satu isi. `w` dan `h` 0 berarti seperlunya, dan `x` ada di `jangkar` bagian lebarnya.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Letak {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub jangkar: f64,
}

pub const fn di(x: f64, y: f64) -> Letak {
    Letak { x, y, w: 0.0, h: 0.0, jangkar: 0.0 }
}

pub const fn kotak(x: f64, y: f64, w: f64, h: f64) -> Letak {
    Letak { x, y, w, h, jangkar: 0.0 }
}

/// Rata tengah di `x`.
pub const fn tengah(x: f64, y: f64) -> Letak {
    Letak { x, y, w: 0.0, h: 0.0, jangkar: 0.5 }
}

mod dalam {
    use super::*;
    use gtk::{gsk, graphene};
    use std::cell::{Cell, RefCell};

    #[derive(Default)]
    pub struct Denah {
        pub ukuran: Cell<(f64, f64)>,
        pub skala: Cell<bool>,
        pub isi: RefCell<Vec<(glib::WeakRef<Widget>, Letak)>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Denah {
        const NAME: &'static str = "CatatanGtaDenah";
        type Type = super::Denah;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Denah {}

    impl LayoutManagerImpl for Denah {
        fn measure(&self, _: &Widget, arah: Orientation, _: i32) -> (i32, i32, i32, i32) {
            let (w, h) = self.ukuran.get();
            let n = if arah == Orientation::Horizontal { w } else { h } as i32;
            (if self.skala.get() { 0 } else { n }, n, -1, -1)
        }

        fn allocate(&self, _: &Widget, lebar: i32, tinggi: i32, _: i32) {
            let (w, h) = self.ukuran.get();
            let (mut k, mut ox, mut oy) = (1.0, 0.0, 0.0);
            if self.skala.get() {
                k = (f64::from(lebar) / w).min(f64::from(tinggi) / h);
                (ox, oy) = ((f64::from(lebar) - w * k) / 2.0, (f64::from(tinggi) - h * k) / 2.0);
            }
            for (a, l) in &*self.isi.borrow() {
                let Some(a) = a.upgrade().filter(|a| a.should_layout()) else { continue };
                let (min, alami, ..) = a.measure(Orientation::Horizontal, -1);
                let cw = if l.w > 0.0 { (l.w.round() as i32).max(min) } else { alami };
                let (min, alami, ..) = a.measure(Orientation::Vertical, cw);
                let ch = if l.h > 0.0 { (l.h.round() as i32).max(min) } else { alami };
                let (x, y) = (ox + (l.x - l.jangkar * f64::from(cw)) * k, oy + l.y * k);
                let t = gsk::Transform::new().translate(&graphene::Point::new(x.round() as f32, y.round() as f32)).scale(k as f32, k as f32);
                a.allocate(cw, ch, -1, Some(t));
            }
        }
    }
}

glib::wrapper! {
    pub struct Denah(ObjectSubclass<dalam::Denah>) @extends gtk::LayoutManager;
}

#[derive(Clone)]
pub struct Papan {
    pub akar: Kotak,
    denah: Denah,
}

impl Papan {
    pub fn baru(w: f64, h: f64, skala: bool) -> Self {
        let denah: Denah = glib::Object::new();
        denah.imp().ukuran.set((w, h));
        denah.imp().skala.set(skala);
        let akar = Kotak::builder().overflow(Overflow::Hidden).build();
        akar.set_layout_manager(Some(denah.clone()));
        Self { akar, denah }
    }

    pub fn taruh(&self, w: &impl IsA<Widget>, l: Letak) {
        let w: &Widget = w.upcast_ref();
        self.denah.imp().isi.borrow_mut().push((w.downgrade(), l));
        self.akar.append(w);
    }

    pub fn tulis(&self, l: Letak, g: Gaya, isi: &str) -> Tulisan {
        let t = Tulisan::baru(g, isi);
        self.taruh(&t.label, l);
        t
    }

    pub fn pindah(&self, w: &impl IsA<Widget>, l: Letak) {
        let w: &Widget = w.upcast_ref();
        if let Some(i) = self.denah.imp().isi.borrow_mut().iter_mut().find(|i| i.0.upgrade().as_ref() == Some(w)).filter(|i| i.1 != l) {
            i.1 = l;
            self.akar.queue_allocate();
        }
    }

    pub fn tinggi(&self, h: f64) {
        let w = self.denah.imp().ukuran.get().0;
        self.denah.imp().ukuran.set((w, h));
        self.akar.queue_resize();
    }
}
