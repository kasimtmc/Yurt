//! COSMIC'in pencere protokolleri: etkin/küçültülmüş durumu okur, komutları gönderir.
//!
//! Kimlik, başlık ve `app_id` standart listeden gelir (`ext_liste`); burada her pencere için
//! `get_cosmic_toplevel` ile alınan tutamak üzerinden yalnızca durum izlenir.

use std::collections::HashMap;
use std::sync::Mutex;

use wayland_client::backend::ObjectId;
use wayland_client::globals::GlobalList;
use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_client::{Connection, Dispatch, QueueHandle, event_created_child};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1;

use super::Komut;
use super::cosmic_baglari::{
    zcosmic_toplevel_handle_v1::{self, State, ZcosmicToplevelHandleV1},
    zcosmic_toplevel_info_v1::{self, ZcosmicToplevelInfoV1},
    zcosmic_toplevel_manager_v1::{self, ZcosmicToplevelManagerV1},
};
use super::ext_liste::Durum;

/// `state` dizisini (4 baytlık yerel sıralı `u32`'ler) çözer: `(etkin, küçültülmüş)`.
/// Dört bayta tamamlanmayan artık baytlar yok sayılır.
pub(crate) fn durum_coz(dizi: &[u8]) -> (bool, bool) {
    let mut etkin = false;
    let mut kucultulmus = false;
    for parca in dizi.as_chunks::<4>().0 {
        let deger = u32::from_ne_bytes(*parca);
        if deger == State::Activated as u32 {
            etkin = true;
        } else if deger == State::Minimized as u32 {
            kucultulmus = true;
        }
    }
    (etkin, kucultulmus)
}

/// COSMIC durum ve komut kaynağı. Yurt compositor'una geçerken yalnızca bu dosya değişir:
/// genel taraf (`ext_liste`) bu türün içini bilmez.
pub(super) struct Cosmic {
    baglanti: Connection,
    bilgi: ZcosmicToplevelInfoV1,
    yonetici: Option<ZcosmicToplevelManagerV1>,
    koltuk: Option<WlSeat>,
    /// `PencereKimligi.0` -> COSMIC tutamağı.
    tutamaklar: Mutex<HashMap<u64, ZcosmicToplevelHandleV1>>,
}

impl Cosmic {
    /// Global'leri bağlar. Durum bilgisi zorunludur; komutlar için yönetici ve koltuk
    /// isteğe bağlıdır (yoksa liste yine çalışır, komutlar günlüğe yazılıp atlanır).
    pub fn bagla(
        baglanti: &Connection,
        globaller: &GlobalList,
        qh: &QueueHandle<Durum>,
    ) -> Result<Cosmic, String> {
        let bilgi: ZcosmicToplevelInfoV1 = globaller.bind(qh, 2..=3, ()).map_err(|_| {
            "eksik global: zcosmic_toplevel_info_v1 (sürüm 2 ya da üstü)".to_string()
        })?;
        Ok(Cosmic {
            baglanti: baglanti.clone(),
            bilgi,
            yonetici: globaller.bind(qh, 1..=4, ()).ok(),
            koltuk: globaller.bind(qh, 1..=1, ()).ok(),
            tutamaklar: Mutex::new(HashMap::new()),
        })
    }

    /// Standart listedeki bir pencere için COSMIC tutamağını açar; durumu `Durum::cosmic_durumu`
    /// ve `Durum::kirlileri_yayinla` ile gelir.
    pub fn pencere_ekle(
        &self,
        ext: &ExtForeignToplevelHandleV1,
        qh: &QueueHandle<Durum>,
        anahtar: ObjectId,
        kimlik: u64,
    ) {
        let tutamak = self.bilgi.get_cosmic_toplevel(ext, qh, anahtar);
        self.tutamaklar
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(kimlik, tutamak);
    }

    pub fn pencere_kaldir(&self, kimlik: u64) {
        let tutamak = self
            .tutamaklar
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&kimlik);
        if let Some(t) = tutamak {
            t.destroy();
        }
    }

    pub fn temizle(&self) {
        self.tutamaklar
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }

    pub fn komut_yurut(&self, komut: Komut) {
        let Some(yonetici) = &self.yonetici else {
            eprintln!("yurt-kabuk: zcosmic_toplevel_manager_v1 yok; komut yok sayıldı");
            return;
        };
        let kimlik = match komut {
            Komut::OneGetir(k) | Komut::Kucult(k) => k.0,
        };
        let tutamaklar = self.tutamaklar.lock().unwrap_or_else(|e| e.into_inner());
        let Some(tutamak) = tutamaklar.get(&kimlik) else {
            return;
        };
        match komut {
            Komut::OneGetir(_) => {
                let Some(koltuk) = &self.koltuk else {
                    eprintln!("yurt-kabuk: wl_seat yok; öne getirilemedi");
                    return;
                };
                // Küçültülmüşse önce açılır; etkin pencereye zararsızdır.
                yonetici.unset_minimized(tutamak);
                yonetici.activate(tutamak, koltuk);
            }
            Komut::Kucult(_) => yonetici.set_minimized(tutamak),
        }
        if let Err(hata) = self.baglanti.flush() {
            eprintln!("yurt-kabuk: komut gönderilemedi: {hata}");
        }
    }
}

impl Dispatch<ZcosmicToplevelInfoV1, ()> for Durum {
    fn event(
        durum: &mut Self,
        _: &ZcosmicToplevelInfoV1,
        olay: zcosmic_toplevel_info_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zcosmic_toplevel_info_v1::Event::Done = olay {
            durum.kirlileri_yayinla();
        }
    }

    // v1 `toplevel` olayı v2+ bağlandığı için hiç gelmez.
    event_created_child!(Durum, ZcosmicToplevelInfoV1, [
        zcosmic_toplevel_info_v1::EVT_TOPLEVEL_OPCODE => (ZcosmicToplevelHandleV1, ObjectId::null()),
    ]);
}

impl Dispatch<ZcosmicToplevelHandleV1, ObjectId> for Durum {
    fn event(
        durum: &mut Self,
        _: &ZcosmicToplevelHandleV1,
        olay: zcosmic_toplevel_handle_v1::Event,
        ext_anahtar: &ObjectId,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zcosmic_toplevel_handle_v1::Event::State { state } = olay {
            durum.durum_geldi(ext_anahtar, durum_coz(&state));
        }
    }
}

impl Dispatch<ZcosmicToplevelManagerV1, ()> for Durum {
    fn event(
        _: &mut Self,
        _: &ZcosmicToplevelManagerV1,
        _: zcosmic_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<WlSeat, ()> for Durum {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn dizi(degerler: &[u32]) -> Vec<u8> {
        degerler.iter().flat_map(|d| d.to_ne_bytes()).collect()
    }

    #[test]
    fn durum_dizisi_cozulur() {
        assert_eq!(durum_coz(&dizi(&[])), (false, false));
        assert_eq!(durum_coz(&dizi(&[2])), (true, false));
        assert_eq!(durum_coz(&dizi(&[1])), (false, true));
        assert_eq!(durum_coz(&dizi(&[0, 2, 1, 4])), (true, true));
        assert_eq!(durum_coz(&dizi(&[0, 3])), (false, false));
    }

    #[test]
    fn tek_uzunluklu_dizi_panik_yapmaz() {
        let mut b = dizi(&[2]);
        b.extend_from_slice(&[1, 0, 0]); // yarım bir değer
        assert_eq!(durum_coz(&b), (true, false));
        assert_eq!(durum_coz(&[2, 0]), (false, false));
        assert_eq!(durum_coz(&[7]), (false, false));
    }
}
