//! Sahte pencere kaynağı: compositor olmadan Tamga'yı denemek için.

use std::sync::mpsc::{Receiver, Sender};

use super::{Komut, Olay, Pencere, PencereKimligi};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kip {
    /// Raf (etkin), Tını, Sergi (küçültülmüş).
    Uc,
    /// 20 pencere, biri 200 harflik başlıklı.
    Cok,
}

impl Kip {
    pub(super) fn ayristir(deger: &str) -> Kip {
        if deger == "cok" { Kip::Cok } else { Kip::Uc }
    }
}

fn pencere(no: u64, baslik: &str, uygulama: &str, etkin: bool, kucultulmus: bool) -> Pencere {
    Pencere {
        kimlik: PencereKimligi(no),
        baslik: baslik.to_string(),
        uygulama_kimligi: uygulama.to_string(),
        etkin,
        kucultulmus,
    }
}

fn baslangic(kip: Kip) -> Vec<Pencere> {
    match kip {
        Kip::Uc => vec![
            pencere(1, "Raf", "yurt.raf", true, false),
            pencere(2, "Tını", "yurt.tini", false, false),
            pencere(3, "Sergi", "yurt.sergi", false, true),
        ],
        Kip::Cok => (1..=20)
            .map(|n| {
                let baslik = if n == 7 {
                    "Çok uzun başlık ".repeat(13).chars().take(200).collect()
                } else {
                    format!("Pencere {n}")
                };
                pencere(n, &baslik, "yurt.ornek", n == 1, false)
            })
            .collect(),
    }
}

pub(super) struct Durum {
    pencereler: Vec<Pencere>,
}

impl Durum {
    pub(super) fn yeni(kip: Kip) -> Durum {
        Durum {
            pencereler: baslangic(kip),
        }
    }

    /// Komutu uygular; değişen pencereleri döndürür.
    pub(super) fn komut_uygula(&mut self, komut: Komut) -> Vec<Pencere> {
        let (hedef, one) = match komut {
            Komut::OneGetir(k) => (k, true),
            Komut::Kucult(k) => (k, false),
        };
        if !self.pencereler.iter().any(|p| p.kimlik == hedef) {
            return Vec::new();
        }
        let mut degisen = Vec::new();
        for p in &mut self.pencereler {
            let (etkin, kucultulmus) = if p.kimlik == hedef {
                (one, !one)
            } else if one {
                (false, p.kucultulmus)
            } else {
                (p.etkin, p.kucultulmus)
            };
            if (p.etkin, p.kucultulmus) != (etkin, kucultulmus) {
                p.etkin = etkin;
                p.kucultulmus = kucultulmus;
                degisen.push(p.clone());
            }
        }
        degisen
    }
}

pub(super) fn calis(kip: Kip, olaylar: Sender<Olay>, komutlar: Receiver<Komut>) {
    let mut durum = Durum::yeni(kip);
    for p in &durum.pencereler {
        if olaylar.send(Olay::Eklendi(p.clone())).is_err() {
            return;
        }
    }
    // Komut göndericisi bırakılınca `recv` hata verir ve iş parçacığı biter.
    while let Ok(komut) = komutlar.recv() {
        for p in durum.komut_uygula(komut) {
            if olaylar.send(Olay::Degisti(p)).is_err() {
                return;
            }
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    fn etkinler(d: &Durum) -> Vec<u64> {
        d.pencereler
            .iter()
            .filter(|p| p.etkin)
            .map(|p| p.kimlik.0)
            .collect()
    }

    #[test]
    fn ornek_kaynak_komutlari_uygular() {
        let mut d = Durum::yeni(Kip::Uc);
        assert_eq!(etkinler(&d), [1]);
        assert!(d.pencereler[2].kucultulmus);

        // Öne getir: o etkin, öbürleri değil; küçültülmüşse açılır.
        let degisen = d.komut_uygula(Komut::OneGetir(PencereKimligi(3)));
        assert_eq!(degisen.len(), 2);
        assert_eq!(etkinler(&d), [3]);
        assert!(!d.pencereler[2].kucultulmus);

        // Küçült.
        d.komut_uygula(Komut::Kucult(PencereKimligi(3)));
        assert!(d.pencereler[2].kucultulmus && !d.pencereler[2].etkin);

        // Olmayan kimlik: değişiklik yok.
        assert!(d.komut_uygula(Komut::Kucult(PencereKimligi(99))).is_empty());
    }

    #[test]
    fn cok_kipi_yirmi_pencere_ve_uzun_baslik() {
        let d = Durum::yeni(Kip::Cok);
        assert_eq!(d.pencereler.len(), 20);
        assert!(d.pencereler.iter().any(|p| p.baslik.chars().count() == 200));
    }

    #[test]
    fn kaynak_olaylari_ve_komutu_kanaldan_gecirir() {
        let (olay_g, olaylar) = mpsc::channel();
        let (komut_g, komut_a) = mpsc::channel();
        let is = std::thread::spawn(move || calis(Kip::Uc, olay_g, komut_a));
        let bekle = Duration::from_secs(2);
        for _ in 0..3 {
            assert!(matches!(olaylar.recv_timeout(bekle), Ok(Olay::Eklendi(_))));
        }
        komut_g.send(Komut::OneGetir(PencereKimligi(2))).unwrap();
        let mut gelen = Vec::new();
        for _ in 0..2 {
            match olaylar.recv_timeout(bekle) {
                Ok(Olay::Degisti(p)) => gelen.push((p.kimlik.0, p.etkin)),
                baska => panic!("beklenmeyen: {baska:?}"),
            }
        }
        gelen.sort();
        assert_eq!(gelen, [(1, false), (2, true)]);
        drop(komut_g);
        is.join().unwrap();
    }
}
