//! Açık pencerelerin okunması ve yönetilmesi.
//!
//! Model (`PencereListesi`, `Olay`, `Komut`) protokolden bağımsızdır. [`baglan`] kendi iş
//! parçacığında ya Wayland arka ucunu (`ext_liste`, `cosmic`) ya da örnek kaynağı (`ornek`)
//! çalıştırır ve olayları bir kanaldan verir.

pub mod cosmic;
pub mod cosmic_baglari;
mod ext_liste;
mod ornek;

use std::sync::mpsc::{self, Receiver, Sender};

/// Bir pencerenin oturum boyunca değişmeyen kimliği.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PencereKimligi(pub u64);

#[derive(Clone, PartialEq, Debug)]
pub struct Pencere {
    pub kimlik: PencereKimligi,
    pub baslik: String,
    pub uygulama_kimligi: String,
    pub etkin: bool,
    pub kucultulmus: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Olay {
    Eklendi(Pencere),
    Degisti(Pencere),
    Kapandi(PencereKimligi),
    /// Kaynak yok ya da bağlantı koptu; liste boşalır.
    Koptu,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Komut {
    OneGetir(PencereKimligi),
    Kucult(PencereKimligi),
}

/// Açık pencereler, açılış sırasıyla.
#[derive(Default, Debug)]
pub struct PencereListesi {
    pencereler: Vec<Pencere>,
}

impl PencereListesi {
    pub fn uygula(&mut self, olay: Olay) {
        match olay {
            Olay::Eklendi(yeni) => match self.bul(yeni.kimlik) {
                Some(i) => self.pencereler[i] = yeni,
                None => self.pencereler.push(yeni),
            },
            Olay::Degisti(yeni) => {
                if let Some(i) = self.bul(yeni.kimlik) {
                    self.pencereler[i] = yeni;
                }
            }
            Olay::Kapandi(kimlik) => {
                if let Some(i) = self.bul(kimlik) {
                    self.pencereler.remove(i);
                }
            }
            Olay::Koptu => self.pencereler.clear(),
        }
    }

    pub fn pencereler(&self) -> &[Pencere] {
        &self.pencereler
    }

    /// Düğmeye tıklanınca gönderilecek komut: yalnızca etkin ve küçültülmemiş pencere
    /// küçültülür, ötekiler öne gelir.
    pub fn tiklama_komutu(&self, kimlik: PencereKimligi) -> Option<Komut> {
        let p = &self.pencereler[self.bul(kimlik)?];
        Some(if p.etkin && !p.kucultulmus {
            Komut::Kucult(kimlik)
        } else {
            Komut::OneGetir(kimlik)
        })
    }

    fn bul(&self, kimlik: PencereKimligi) -> Option<usize> {
        self.pencereler.iter().position(|p| p.kimlik == kimlik)
    }
}

pub struct Baglanti {
    pub olaylar: Receiver<Olay>,
    pub komutlar: Sender<Komut>,
}

/// `YURT_ORNEK_PENCERELER` tanımlıysa (`1` ya da `cok`) örnek kaynağı, değilse Wayland
/// arka ucunu kendi iş parçacığında başlatır. Çağıran tarafta panik olmaz; kaynak
/// yoksa tek bir `Olay::Koptu` gelir.
pub fn baglan() -> Baglanti {
    let (olay_g, olaylar) = mpsc::channel();
    let (komutlar, komut_a) = mpsc::channel();
    let ornek = std::env::var("YURT_ORNEK_PENCERELER")
        .ok()
        .filter(|d| !d.is_empty());
    let koptu_g = olay_g.clone();
    let sonuc = std::thread::Builder::new()
        .name("yurt-pencereler".into())
        .spawn(move || match ornek {
            Some(kip) => ornek::calis(ornek::Kip::ayristir(&kip), olay_g, komut_a),
            None => ext_liste::calis(olay_g, komut_a),
        });
    if let Err(hata) = sonuc {
        eprintln!("yurt-kabuk: pencere iş parçacığı başlatılamadı: {hata}");
        let _ = koptu_g.send(Olay::Koptu);
    }
    Baglanti { olaylar, komutlar }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn p(no: u64, baslik: &str) -> Pencere {
        Pencere {
            kimlik: PencereKimligi(no),
            baslik: baslik.to_string(),
            uygulama_kimligi: "uygulama".to_string(),
            etkin: false,
            kucultulmus: false,
        }
    }

    fn uc_pencereli() -> PencereListesi {
        let mut l = PencereListesi::default();
        for (n, b) in [(1, "A"), (2, "B"), (3, "C")] {
            l.uygula(Olay::Eklendi(p(n, b)));
        }
        l
    }

    fn basliklar(l: &PencereListesi) -> Vec<&str> {
        l.pencereler().iter().map(|p| p.baslik.as_str()).collect()
    }

    #[test]
    fn eklenen_pencere_sona_girer() {
        let mut l = uc_pencereli();
        assert_eq!(basliklar(&l), ["A", "B", "C"]);
        l.uygula(Olay::Degisti(p(2, "B'")));
        assert_eq!(basliklar(&l), ["A", "B'", "C"]);
    }

    #[test]
    fn kapanan_pencere_cikar() {
        let mut l = uc_pencereli();
        l.uygula(Olay::Kapandi(PencereKimligi(2)));
        assert_eq!(basliklar(&l), ["A", "C"]);
    }

    #[test]
    fn koptu_listeyi_bosaltir() {
        let mut l = uc_pencereli();
        l.uygula(Olay::Koptu);
        assert!(l.pencereler().is_empty());
    }

    #[test]
    fn bilinmeyen_kimlik_yok_sayilir() {
        let mut l = uc_pencereli();
        l.uygula(Olay::Degisti(p(99, "X")));
        l.uygula(Olay::Kapandi(PencereKimligi(99)));
        assert_eq!(basliklar(&l), ["A", "B", "C"]);
    }

    #[test]
    fn etkin_olmayan_tiklaninca_one_gelir() {
        let l = uc_pencereli();
        assert_eq!(
            l.tiklama_komutu(PencereKimligi(1)),
            Some(Komut::OneGetir(PencereKimligi(1)))
        );
    }

    #[test]
    fn etkin_olan_tiklaninca_kuculur() {
        let mut l = uc_pencereli();
        l.uygula(Olay::Degisti(Pencere {
            etkin: true,
            ..p(1, "A")
        }));
        assert_eq!(
            l.tiklama_komutu(PencereKimligi(1)),
            Some(Komut::Kucult(PencereKimligi(1)))
        );
    }

    #[test]
    fn kucultulmus_tiklaninca_one_gelir() {
        let mut l = uc_pencereli();
        l.uygula(Olay::Degisti(Pencere {
            etkin: true,
            kucultulmus: true,
            ..p(1, "A")
        }));
        assert_eq!(
            l.tiklama_komutu(PencereKimligi(1)),
            Some(Komut::OneGetir(PencereKimligi(1)))
        );
    }

    #[test]
    fn olmayan_kimligin_komutu_yok() {
        assert_eq!(uc_pencereli().tiklama_komutu(PencereKimligi(99)), None);
    }

    use std::sync::Mutex;
    use std::time::Duration;

    /// Ortam değişkeni değiştiren testler bu kilidi alır (cargo testleri paralel koşar).
    static ORTAM_KILIDI: Mutex<()> = Mutex::new(());

    fn ortam_ayarla(ad: &str, deger: Option<&str>) {
        // SAFETY: bu değişkenleri yalnızca `ORTAM_KILIDI` altındaki testler değiştirir.
        unsafe {
            match deger {
                Some(d) => std::env::set_var(ad, d),
                None => std::env::remove_var(ad),
            }
        }
    }

    #[test]
    fn baglan_compositor_yoksa_koptu_der() {
        let _kilit = ORTAM_KILIDI.lock().unwrap_or_else(|e| e.into_inner());
        ortam_ayarla("YURT_ORNEK_PENCERELER", None);
        ortam_ayarla("WAYLAND_DISPLAY", Some("yurt-olmayan-soket-0"));
        let b = baglan();
        let ilk = b.olaylar.recv_timeout(Duration::from_secs(2));
        assert_eq!(ilk, Ok(Olay::Koptu));
        // Tek bir `Koptu`; sonra iş parçacığı biter ve kanal kapanır.
        assert!(b.olaylar.recv_timeout(Duration::from_secs(2)).is_err());
    }

    #[test]
    fn baglan_ornek_kipinde_ornek_pencereleri_verir() {
        let _kilit = ORTAM_KILIDI.lock().unwrap_or_else(|e| e.into_inner());
        ortam_ayarla("YURT_ORNEK_PENCERELER", Some("1"));
        let b = baglan();
        ortam_ayarla("YURT_ORNEK_PENCERELER", None);
        let mut liste = PencereListesi::default();
        for _ in 0..3 {
            let olay = b.olaylar.recv_timeout(Duration::from_secs(2)).unwrap();
            liste.uygula(olay);
        }
        assert_eq!(basliklar(&liste), ["Raf", "Tını", "Sergi"]);
    }
}
