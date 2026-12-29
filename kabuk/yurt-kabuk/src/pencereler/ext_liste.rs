//! Standart `ext_foreign_toplevel_list_v1`: pencerelerin kimliği, başlığı ve `app_id`'si.
//! Wayland iş parçacığının ana döngüsü de burada.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use wayland_client::backend::ObjectId;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_registry;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};

use super::cosmic::Paylasilan;
use super::cosmic_baglari::{
    zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1,
    zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
    zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1,
};
use super::{Komut, Olay, Pencere, PencereKimligi};

struct Kayit {
    kimlik: u64,
    baslik: String,
    uygulama_kimligi: String,
    etkin: bool,
    kucultulmus: bool,
    cosmic: Option<ZcosmicToplevelHandleV1>,
    /// COSMIC durumu geldi ama henüz yayımlanmadı.
    kirli: bool,
    /// Tüketiciye en son bildirilen hâl.
    bildirilen: Option<Pencere>,
}

impl Kayit {
    fn pencere(&self) -> Pencere {
        Pencere {
            kimlik: PencereKimligi(self.kimlik),
            baslik: self.baslik.clone(),
            uygulama_kimligi: self.uygulama_kimligi.clone(),
            etkin: self.etkin,
            kucultulmus: self.kucultulmus,
        }
    }
}

pub(super) struct Durum {
    bilgi: ZcosmicToplevelInfoV1,
    kayitlar: HashMap<ObjectId, Kayit>,
    sonraki_kimlik: u64,
    olaylar: Sender<Olay>,
    paylasilan: Arc<Paylasilan>,
    /// Alıcı kapandı; döngü sonlanmalı.
    alici_yok: bool,
}

impl Durum {
    fn kayit(&mut self, anahtar: ObjectId) -> &mut Kayit {
        let sonraki = &mut self.sonraki_kimlik;
        self.kayitlar.entry(anahtar).or_insert_with(|| {
            *sonraki += 1;
            Kayit {
                kimlik: *sonraki,
                baslik: String::new(),
                uygulama_kimligi: String::new(),
                etkin: false,
                kucultulmus: false,
                cosmic: None,
                kirli: false,
                bildirilen: None,
            }
        })
    }

    fn gonder(&mut self, olay: Olay) {
        if self.olaylar.send(olay).is_err() {
            self.alici_yok = true;
        }
    }

    /// Kayıt değiştiyse `Eklendi` (ilk kez) ya da `Degisti` gönderir.
    fn yayinla(&mut self, anahtar: &ObjectId) {
        let Some(kayit) = self.kayitlar.get_mut(anahtar) else {
            return;
        };
        let yeni = kayit.pencere();
        let olay = match &kayit.bildirilen {
            None => Olay::Eklendi(yeni.clone()),
            Some(eski) if *eski != yeni => Olay::Degisti(yeni.clone()),
            Some(_) => return,
        };
        kayit.bildirilen = Some(yeni);
        self.gonder(olay);
    }

    pub(super) fn cosmic_durumu(&mut self, anahtar: &ObjectId, (etkin, kucultulmus): (bool, bool)) {
        if let Some(k) = self.kayitlar.get_mut(anahtar) {
            k.etkin = etkin;
            k.kucultulmus = kucultulmus;
            k.kirli = true;
        }
    }

    pub(super) fn kirlileri_yayinla(&mut self) {
        let anahtarlar: Vec<ObjectId> = self
            .kayitlar
            .iter()
            .filter(|(_, k)| k.kirli)
            .map(|(a, _)| a.clone())
            .collect();
        for a in anahtarlar {
            if let Some(k) = self.kayitlar.get_mut(&a) {
                k.kirli = false;
            }
            self.yayinla(&a);
        }
    }

    fn kapat(&mut self, anahtar: &ObjectId) {
        let Some(kayit) = self.kayitlar.remove(anahtar) else {
            return;
        };
        self.paylasilan
            .tutamaklar
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&kayit.kimlik);
        if let Some(c) = kayit.cosmic {
            c.destroy();
        }
        if kayit.bildirilen.is_some() {
            self.gonder(Olay::Kapandi(PencereKimligi(kayit.kimlik)));
        }
    }
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Durum {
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

impl Dispatch<ExtForeignToplevelListV1, ()> for Durum {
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

    event_created_child!(Durum, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for Durum {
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
                durum.kapat(&anahtar);
                isleyici.destroy();
            }
            Event::Done => {
                let bilgi = durum.bilgi.clone();
                let kayit = durum.kayit(anahtar.clone());
                if kayit.cosmic.is_none() {
                    let c = bilgi.get_cosmic_toplevel(isleyici, kuyruk, anahtar.clone());
                    let kimlik = kayit.kimlik;
                    kayit.cosmic = Some(c.clone());
                    durum
                        .paylasilan
                        .tutamaklar
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(kimlik, c);
                    // İlk yayın, COSMIC durumu `done` ile gelince yapılır.
                } else {
                    durum.yayinla(&anahtar);
                }
            }
            Event::Title { title } => durum.kayit(anahtar).baslik = title,
            Event::AppId { app_id } => durum.kayit(anahtar).uygulama_kimligi = app_id,
            _ => {}
        }
    }
}

/// Wayland iş parçacığının gövdesi. Bağlantı ya da gerekli global yoksa tek bir
/// `Olay::Koptu` gönderip döner.
pub(super) fn calis(olaylar: Sender<Olay>, komutlar: Receiver<Komut>) {
    if let Err(neden) = calis_ic(&olaylar, komutlar) {
        eprintln!("yurt-kabuk: pencere listesi kullanılamıyor: {neden}");
    }
    let _ = olaylar.send(Olay::Koptu);
}

fn calis_ic(olaylar: &Sender<Olay>, komutlar: Receiver<Komut>) -> Result<(), String> {
    let baglanti =
        Connection::connect_to_env().map_err(|h| format!("compositor'a bağlanılamadı: {h}"))?;
    let (globaller, mut kuyruk) = registry_queue_init::<Durum>(&baglanti)
        .map_err(|h| format!("global listesi alınamadı: {h}"))?;
    let qh = kuyruk.handle();

    let _liste: ExtForeignToplevelListV1 = globaller
        .bind(&qh, 1..=1, ())
        .map_err(|_| "eksik global: ext_foreign_toplevel_list_v1".to_string())?;
    let bilgi: ZcosmicToplevelInfoV1 = globaller
        .bind(&qh, 2..=3, ())
        .map_err(|_| "eksik global: zcosmic_toplevel_info_v1 (sürüm 2 ya da üstü)".to_string())?;
    // Komutlar için gerekenler isteğe bağlıdır: yoksa liste yine çalışır.
    let yonetici: Option<ZcosmicToplevelManagerV1> = globaller.bind(&qh, 1..=4, ()).ok();
    let koltuk: Option<WlSeat> = globaller.bind(&qh, 1..=1, ()).ok();

    let paylasilan = Arc::new(Paylasilan {
        baglanti: baglanti.clone(),
        yonetici,
        koltuk,
        tutamaklar: Mutex::new(HashMap::new()),
    });

    // Komutlar Wayland döngüsünü beklemeden, istekler iş parçacığından güvenle gönderilir
    // (proxy'ler `Send + Sync`); bu yüzden poll/uyandırma borusu gerekmez.
    let komut_paylasilan = Arc::clone(&paylasilan);
    std::thread::Builder::new()
        .name("yurt-pencere-komutlari".into())
        .spawn(move || {
            while let Ok(komut) = komutlar.recv() {
                komut_paylasilan.komut_yurut(komut);
            }
        })
        .map_err(|h| format!("komut iş parçacığı başlatılamadı: {h}"))?;

    let mut durum = Durum {
        bilgi,
        kayitlar: HashMap::new(),
        sonraki_kimlik: 0,
        olaylar: olaylar.clone(),
        paylasilan: Arc::clone(&paylasilan),
        alici_yok: false,
    };
    while !durum.alici_yok {
        kuyruk
            .blocking_dispatch(&mut durum)
            .map_err(|h| format!("compositor bağlantısı koptu: {h}"))?;
    }
    paylasilan
        .tutamaklar
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear();
    Ok(())
}
