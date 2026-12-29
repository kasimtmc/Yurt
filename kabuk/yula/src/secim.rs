//! Arama metni ve seçili sonucun sırası.
//!
//! Sonuç listesi `Secim`'in dışında tutulur; her işlem o anki sonuç sayısını (`sayi`) alır.
//! Liste küçülünce seçim son sonuca çekilir; seçim hiçbir yönde sarmaz.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Secim {
    metin: String,
    sira: usize,
}

impl Secim {
    pub fn metin(&self) -> &str {
        &self.metin
    }

    /// Arama metnini değiştirir; seçim ilk sonuca döner.
    pub fn yaz(&mut self, metin: String) {
        self.metin = metin;
        self.sira = 0;
    }

    /// Seçimi bir sonraki sonuca taşır; son sonuçta durur.
    pub fn asagi(&mut self, sayi: usize) {
        if let Some(s) = self.secili(sayi) {
            self.sira = (s + 1).min(sayi - 1);
        }
    }

    /// Seçimi bir önceki sonuca taşır; ilk sonuçta durur.
    pub fn yukari(&mut self) {
        self.sira = self.sira.saturating_sub(1);
    }

    /// `sayi` sonuçlu listede seçili olanın sırası; liste boşsa `None`.
    pub fn secili(&self, sayi: usize) -> Option<usize> {
        (sayi > 0).then(|| self.sira.min(sayi - 1))
    }

    /// Metni ve seçimi sıfırlar.
    pub fn temizle(&mut self) {
        *self = Secim::default();
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn yazinca_secim_basa_doner() {
        let mut s = Secim::default();
        s.asagi(5);
        s.asagi(5);
        assert_eq!(s.secili(5), Some(2));
        s.yaz("raf".to_string());
        assert_eq!(s.metin(), "raf");
        assert_eq!(s.secili(5), Some(0));
    }

    #[test]
    fn asagi_son_elemanda_durur() {
        let mut s = Secim::default();
        for _ in 0..10 {
            s.asagi(3);
        }
        assert_eq!(s.secili(3), Some(2));
    }

    #[test]
    fn yukari_sifirda_durur() {
        let mut s = Secim::default();
        s.yukari();
        assert_eq!(s.secili(3), Some(0));
        s.asagi(3);
        s.yukari();
        s.yukari();
        assert_eq!(s.secili(3), Some(0));
    }

    #[test]
    fn bos_listede_secim_yok() {
        let mut s = Secim::default();
        assert_eq!(s.secili(0), None);
        s.asagi(0);
        s.yukari();
        assert_eq!(s.secili(0), None);
        assert_eq!(s.secili(1), Some(0));
    }

    #[test]
    fn temizle_metni_ve_secimi_sifirlar() {
        let mut s = Secim::default();
        s.yaz("tı".to_string());
        s.asagi(4);
        s.temizle();
        assert_eq!(s.metin(), "");
        assert_eq!(s.secili(4), Some(0));
        assert_eq!(s, Secim::default());
    }

    #[test]
    fn liste_kuculunce_secim_sona_cekilir() {
        let mut s = Secim::default();
        s.asagi(3);
        s.asagi(3);
        assert_eq!(s.secili(3), Some(2));
        assert_eq!(s.secili(1), Some(0));
        // Küçülmüş listede bir aşağı: son (tek) elemanda kalır.
        s.asagi(1);
        assert_eq!(s.secili(1), Some(0));
    }
}
