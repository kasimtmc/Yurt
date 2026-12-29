//! Açık pencereleri döker: `<ext kimliği> | <app_id> | <başlık> | etkin=<e/h> küçük=<e/h>`.
//!
//! Her değişiklikte ilgili satır yeniden yazılır. Compositor'a bağlanılamazsa ya da
//! gerekli bir global yoksa hangisinin eksik olduğunu yazıp 2 koduyla çıkar.

use std::collections::HashMap;
use std::process::ExitCode;

use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};
use yurt_kabuk::pencereler::cosmic_baglari::{
    zcosmic_toplevel_handle_v1::{self, State, ZcosmicToplevelHandleV1},
    zcosmic_toplevel_info_v1::{self, ZcosmicToplevelInfoV1},
};

#[derive(Default)]
struct Pencere {
    kimlik: String,
    app_id: String,
    baslik: String,
    etkin: bool,
    kucuk: bool,
    cosmic: Option<ZcosmicToplevelHandleV1>,
    kirli: bool,
}

impl Pencere {
    fn satir(&self) -> String {
        let eh = |b: bool| if b { "e" } else { "h" };
        format!(
            "{} | {} | {} | etkin={} küçük={}",
            self.kimlik,
            self.app_id,
            self.baslik,
            eh(self.etkin),
            eh(self.kucuk)
        )
    }
}

struct Uygulama {
    bilgi: ZcosmicToplevelInfoV1,
    pencereler: HashMap<wayland_client::backend::ObjectId, Pencere>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Uygulama {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for Uygulama {
    fn event(
        _: &mut Self,
        _: &ExtForeignToplevelListV1,
        _: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // `toplevel` olayı Dispatch<ExtForeignToplevelHandleV1> tarafında karşılanır.
    }

    event_created_child!(Uygulama, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for Uygulama {
    fn event(
        durum: &mut Self,
        isleyici: &ExtForeignToplevelHandleV1,
        olay: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        kuyruk: &QueueHandle<Self>,
    ) {
        use ext_foreign_toplevel_handle_v1::Event;
        let anahtar = isleyici.id();
        match olay {
            Event::Closed => {
                if let Some(p) = durum.pencereler.remove(&anahtar) {
                    println!("{} | kapandı", p.kimlik);
                    if let Some(c) = p.cosmic {
                        c.destroy();
                    }
                }
                isleyici.destroy();
            }
            Event::Done => {
                let bilgi = durum.bilgi.clone();
                let p = durum.pencereler.entry(anahtar.clone()).or_default();
                if p.cosmic.is_none() {
                    p.cosmic = Some(bilgi.get_cosmic_toplevel(isleyici, kuyruk, anahtar));
                    // COSMIC durumu `done` ile gelince satır yazılır.
                    p.kirli = true;
                } else {
                    println!("{}", p.satir());
                }
            }
            Event::Title { title } => {
                durum.pencereler.entry(anahtar).or_default().baslik = title;
            }
            Event::AppId { app_id } => {
                durum.pencereler.entry(anahtar).or_default().app_id = app_id;
            }
            Event::Identifier { identifier } => {
                durum.pencereler.entry(anahtar).or_default().kimlik = identifier;
            }
            _ => {}
        }
    }
}

impl Dispatch<ZcosmicToplevelInfoV1, ()> for Uygulama {
    fn event(
        durum: &mut Self,
        _: &ZcosmicToplevelInfoV1,
        olay: zcosmic_toplevel_info_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zcosmic_toplevel_info_v1::Event::Done = olay {
            for p in durum.pencereler.values_mut().filter(|p| p.kirli) {
                p.kirli = false;
                println!("{}", p.satir());
            }
        }
    }

    // v1 `toplevel` olayı v2+ bağlandığı için hiç gelmez.
    event_created_child!(Uygulama, ZcosmicToplevelInfoV1, [
        zcosmic_toplevel_info_v1::EVT_TOPLEVEL_OPCODE => (ZcosmicToplevelHandleV1, wayland_client::backend::ObjectId::null()),
    ]);
}

impl Dispatch<ZcosmicToplevelHandleV1, wayland_client::backend::ObjectId> for Uygulama {
    fn event(
        durum: &mut Self,
        _: &ZcosmicToplevelHandleV1,
        olay: zcosmic_toplevel_handle_v1::Event,
        anahtar: &wayland_client::backend::ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zcosmic_toplevel_handle_v1::Event::State { state } = olay {
            let Some(p) = durum.pencereler.get_mut(anahtar) else {
                return;
            };
            let degerler: Vec<u32> = state
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| u32::from_ne_bytes(*b))
                .collect();
            p.etkin = degerler.contains(&(State::Activated as u32));
            p.kucuk = degerler.contains(&(State::Minimized as u32));
            p.kirli = true;
        }
    }
}

fn main() -> ExitCode {
    let baglanti = match Connection::connect_to_env() {
        Ok(b) => b,
        Err(hata) => {
            eprintln!("compositor'a bağlanılamadı: {hata}");
            return ExitCode::from(2);
        }
    };
    let (globaller, mut kuyruk) = match registry_queue_init::<Uygulama>(&baglanti) {
        Ok(r) => r,
        Err(hata) => {
            eprintln!("compositor'a bağlanılamadı (global listesi alınamadı): {hata}");
            return ExitCode::from(2);
        }
    };
    let qh = kuyruk.handle();

    let liste: ExtForeignToplevelListV1 = match globaller.bind(&qh, 1..=1, ()) {
        Ok(l) => l,
        Err(_) => {
            eprintln!("eksik global: ext_foreign_toplevel_list_v1");
            return ExitCode::from(2);
        }
    };
    let bilgi: ZcosmicToplevelInfoV1 = match globaller.bind(&qh, 2..=3, ()) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("eksik global: zcosmic_toplevel_info_v1 (sürüm 2 ya da üstü)");
            return ExitCode::from(2);
        }
    };
    let _liste = liste;
    let mut uygulama = Uygulama {
        bilgi,
        pencereler: HashMap::new(),
    };
    loop {
        if let Err(hata) = kuyruk.blocking_dispatch(&mut uygulama) {
            eprintln!("compositor bağlantısı koptu: {hata}");
            return ExitCode::from(2);
        }
    }
}
