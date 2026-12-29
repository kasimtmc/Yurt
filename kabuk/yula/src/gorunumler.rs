//! Üç görünümün ölçüleri ve okların seçimi nasıl taşıdığı (çizimden bağımsız, sınanabilir).
//!
//! Bütün ölçüler dp. Ekran boyutu, yakalayıcı ya da tam ekran pencerenin ölçtüğü alandır.

use crate::Secim;
use yurt_kabuk::ayar::Gorunum;
use yurt_kabuk::gorunum::menu_yeri;

/// Kutunun ve menünün köşesi.
pub const KUTU_KOSE_DP: f32 = 14.0;
/// Arama kutusu.
pub const ARAMA_YUKSEKLIK_DP: f32 = 40.0;
pub const ARAMA_KOSE_DP: f32 = 10.0;
pub const ARAMA_CERCEVE_DP: f32 = 1.5;
/// Arama ile sonuçlar arası.
pub const BOLUM_ARASI_DP: f32 = 12.0;
/// Izgara satırları arası.
pub const SATIR_ARASI_DP: f32 = 8.0;
/// Izgara hücresinde ad satırının yüksekliği, simge ile ad arası ve hücrenin üst/alt boşluğu.
pub const ETIKET_DP: f32 = 16.0;
pub const SIMGE_ETIKET_ARASI_DP: f32 = 6.0;
pub const HUCRE_IC_DP: f32 = 8.0;
/// Seçili öğenin köşesi.
pub const SECIM_KOSE_DP: f32 = 8.0;
/// "Uygulama bulunamadı" satırının yüksekliği.
pub const BOS_SONUC_DP: f32 = 48.0;

/// `Kutu`: 6 sütun, simge 48; genişlik ekranın %52'si (en az 520), yükseklik en fazla %70.
pub const KUTU_SUTUN: usize = 6;
pub const KUTU_SIMGE_DP: f32 = 48.0;
pub const KUTU_IC_BOSLUK_DP: f32 = 16.0;
pub const KUTU_GENISLIK_ORANI: f32 = 0.52;
pub const KUTU_EN_DAR_DP: f32 = 520.0;
pub const KUTU_YUKSEKLIK_ORANI: f32 = 0.70;

/// `TamEkran`: simge 64, sütun başına 120; arama genişliğin %44'ü, ızgara %80'i.
pub const TAM_SIMGE_DP: f32 = 64.0;
pub const TAM_SUTUN_DP: f32 = 120.0;
pub const TAM_EN_AZ_SUTUN: usize = 4;
pub const TAM_ARAMA_ORANI: f32 = 0.44;
pub const TAM_IZGARA_ORANI: f32 = 0.80;
pub const TAM_UST_BOSLUK_DP: f32 = 64.0;
pub const TAM_BOLUM_ARASI_DP: f32 = 24.0;

/// `Menu`: 320 genişlik, satırda simge 24 ve ad; yükseklik en fazla ekranın %60'ı.
pub const MENU_GENISLIK_DP: f32 = 320.0;
pub const MENU_SIMGE_DP: f32 = 24.0;
pub const MENU_SATIR_DP: f32 = 36.0;
pub const MENU_SATIR_ARASI_DP: f32 = 2.0;
pub const MENU_IC_BOSLUK_DP: f32 = 12.0;
pub const MENU_YUKSEKLIK_ORANI: f32 = 0.60;

/// Bir ızgara hücresinin yüksekliği.
pub fn hucre_yuksekligi(simge_dp: f32) -> f32 {
    simge_dp + SIMGE_ETIKET_ARASI_DP + ETIKET_DP + 2.0 * HUCRE_IC_DP
}

/// `sayi` sonuçlu, `sutun` sütunlu ızgaranın yüksekliği; sonuç yoksa "bulunamadı" satırı.
pub fn izgara_yuksekligi(sayi: usize, sutun: usize, simge_dp: f32) -> f32 {
    if sayi == 0 {
        return BOS_SONUC_DP;
    }
    let satir = sayi.div_ceil(sutun.max(1)) as f32;
    satir * hucre_yuksekligi(simge_dp) + (satir - 1.0) * SATIR_ARASI_DP
}

/// `Kutu` penceresinin (genişlik, yükseklik) değeri: içerik kadar, en fazla ekranın %70'i.
pub fn kutu_boyutu(ekran: (f32, f32), sayi: usize) -> (f32, f32) {
    let genislik = (ekran.0 * KUTU_GENISLIK_ORANI)
        .max(KUTU_EN_DAR_DP)
        .min(ekran.0);
    let icerik = 2.0 * KUTU_IC_BOSLUK_DP
        + ARAMA_YUKSEKLIK_DP
        + BOLUM_ARASI_DP
        + izgara_yuksekligi(sayi, KUTU_SUTUN, KUTU_SIMGE_DP);
    (genislik, icerik.min(ekran.1 * KUTU_YUKSEKLIK_ORANI))
}

/// Menü penceresinin üstündeki saydam dolgu: pencere `TopLeft`'e her iki kenardan
/// `menu_yeri().0` boşlukla yerleşir (KompozR'da kenara göre ayrı boşluk yok); kutunun
/// `menu_yeri().1`'de başlaması için aradaki fark pencerenin içinde saydam kalır.
pub fn menu_ust_dolgu() -> f32 {
    let (x, y) = menu_yeri();
    y - x
}

/// Menü listesinin yüksekliği; sonuç yoksa "bulunamadı" satırı.
pub fn menu_liste_yuksekligi(sayi: usize) -> f32 {
    if sayi == 0 {
        return BOS_SONUC_DP;
    }
    let n = sayi as f32;
    n * MENU_SATIR_DP + (n - 1.0) * MENU_SATIR_ARASI_DP
}

/// Menü kutusunun (genişlik, yükseklik) değeri: içerik kadar, en fazla ekranın %60'ı.
pub fn menu_kutusu_boyutu(ekran: (f32, f32), sayi: usize) -> (f32, f32) {
    let icerik =
        2.0 * MENU_IC_BOSLUK_DP + ARAMA_YUKSEKLIK_DP + BOLUM_ARASI_DP + menu_liste_yuksekligi(sayi);
    let genislik = MENU_GENISLIK_DP.min(ekran.0 - 2.0 * menu_yeri().0).max(0.0);
    (genislik, icerik.min(ekran.1 * MENU_YUKSEKLIK_ORANI))
}

/// Menü penceresinin boyutu: kutu ve üstündeki saydam dolgu.
pub fn menu_penceresi_boyutu(ekran: (f32, f32), sayi: usize) -> (f32, f32) {
    let (g, y) = menu_kutusu_boyutu(ekran, sayi);
    (g, y + menu_ust_dolgu())
}

/// `TamEkran`'da ızgaranın genişliği ve sütun sayısı: genişlik / 120 (en az 4).
pub fn tam_ekran_izgarasi(ekran_genisligi: f32) -> (f32, usize) {
    let genislik = (ekran_genisligi * TAM_IZGARA_ORANI).max(0.0);
    // (NaN `as usize` 0 verir: en az 4'e düşer)
    let sutun = ((genislik / TAM_SUTUN_DP).floor() as usize).max(TAM_EN_AZ_SUTUN);
    (genislik, sutun)
}

/// Görünümün sütun sayısı (`Menu`'de 1).
pub fn sutun_sayisi(gorunum: Gorunum, ekran_genisligi: f32) -> usize {
    match gorunum {
        Gorunum::Kutu => KUTU_SUTUN,
        Gorunum::TamEkran => tam_ekran_izgarasi(ekran_genisligi).1,
        Gorunum::Menu => 1,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Yon {
    Sag,
    Sol,
    Asagi,
    Yukari,
}

/// Bir ok tuşu: ızgarada sağ/sol bir öğe, aşağı/yukarı bir satır; menüde yalnız aşağı/yukarı
/// (sağ/sol arama kutusunda imleci taşır). Seçim sarmaz. Tuş kullanıldıysa `true`.
pub fn tasi(secim: &mut Secim, gorunum: Gorunum, yon: Yon, sutun: usize, sayi: usize) -> bool {
    let sutun = sutun.max(1);
    match (gorunum, yon) {
        (Gorunum::Menu, Yon::Sag | Yon::Sol) => return false,
        (_, Yon::Sag) => secim.asagi(sayi),
        (_, Yon::Sol) => secim.yukari(),
        (Gorunum::Menu, Yon::Asagi) => secim.asagi(sayi),
        (Gorunum::Menu, Yon::Yukari) => secim.yukari(),
        (_, Yon::Asagi) => {
            if let Some(s) = secim.secili(sayi) {
                // Son satırda değilse bir satır aşağı; alttaki satır kısaysa sonuncusuna.
                if s / sutun < (sayi - 1) / sutun {
                    for _ in 0..sutun.min(sayi - 1 - s) {
                        secim.asagi(sayi);
                    }
                }
            }
        }
        (_, Yon::Yukari) => {
            if let Some(s) = secim.secili(sayi)
                && s >= sutun
            {
                // (seçim liste küçülmeden kalmış olabilir: önce gerçek yerine çekilir)
                let mut yeni = secim.clone();
                yeni.yaz(secim.metin().to_string());
                for _ in 0..(s - sutun) {
                    yeni.asagi(sayi);
                }
                *secim = yeni;
            }
        }
    }
    true
}

#[cfg(test)]
mod testler {
    use super::*;

    fn secimde(sira: usize, sayi: usize) -> Secim {
        let mut s = Secim::default();
        for _ in 0..sira {
            s.asagi(sayi);
        }
        s
    }

    #[test]
    fn kutu_genisligi_yuzde_52_en_az_520() {
        assert_eq!(kutu_boyutu((1920.0, 1080.0), 6).0, 1920.0 * 0.52);
        assert_eq!(kutu_boyutu((800.0, 600.0), 6).0, 520.0);
        // Ekran 520'den darsa ekran kadar.
        assert_eq!(kutu_boyutu((400.0, 600.0), 6).0, 400.0);
    }

    #[test]
    fn kutu_yuksekligi_icerik_kadar_en_fazla_yuzde_70() {
        let bir_satir = kutu_boyutu((1920.0, 1080.0), 6).1;
        assert_eq!(bir_satir, 32.0 + 40.0 + 12.0 + hucre_yuksekligi(48.0));
        let iki_satir = kutu_boyutu((1920.0, 1080.0), 7).1;
        assert_eq!(
            iki_satir,
            bir_satir + hucre_yuksekligi(48.0) + SATIR_ARASI_DP
        );
        assert_eq!(kutu_boyutu((1920.0, 1080.0), 500).1, 1080.0 * 0.7);
        // Sonuç yokken de "bulunamadı" satırına yer var.
        assert!(kutu_boyutu((1920.0, 1080.0), 0).1 > 32.0 + 40.0 + 12.0);
    }

    #[test]
    fn menu_yeri_ve_boyutu() {
        assert_eq!(menu_ust_dolgu(), 44.0);
        let (g, y) = menu_kutusu_boyutu((1920.0, 1080.0), 3);
        assert_eq!(g, 320.0);
        assert_eq!(y, 24.0 + 40.0 + 12.0 + 3.0 * 36.0 + 2.0 * 2.0);
        assert_eq!(
            menu_penceresi_boyutu((1920.0, 1080.0), 3),
            (320.0, y + 44.0)
        );
        assert_eq!(menu_kutusu_boyutu((1920.0, 1080.0), 500).1, 1080.0 * 0.6);
    }

    #[test]
    fn tam_ekran_sutunlari() {
        assert_eq!(tam_ekran_izgarasi(1920.0), (1536.0, 12));
        assert_eq!(tam_ekran_izgarasi(400.0).1, 4);
        assert_eq!(tam_ekran_izgarasi(f32::NAN).1, 4);
        assert_eq!(sutun_sayisi(Gorunum::Menu, 1920.0), 1);
        assert_eq!(sutun_sayisi(Gorunum::Kutu, 1920.0), 6);
    }

    #[test]
    fn izgarada_sag_sol_bir_oge() {
        let mut s = Secim::default();
        assert!(tasi(&mut s, Gorunum::Kutu, Yon::Sag, 6, 10));
        assert_eq!(s.secili(10), Some(1));
        tasi(&mut s, Gorunum::Kutu, Yon::Sol, 6, 10);
        tasi(&mut s, Gorunum::Kutu, Yon::Sol, 6, 10);
        assert_eq!(s.secili(10), Some(0));
    }

    #[test]
    fn izgarada_asagi_yukari_bir_satir() {
        let mut s = secimde(2, 14);
        tasi(&mut s, Gorunum::Kutu, Yon::Asagi, 6, 14);
        assert_eq!(s.secili(14), Some(8));
        tasi(&mut s, Gorunum::Kutu, Yon::Asagi, 6, 14);
        // Alttaki satırda 2 öğe var: sonuncusuna.
        assert_eq!(s.secili(14), Some(13));
        // Son satırda aşağı: yerinde.
        tasi(&mut s, Gorunum::Kutu, Yon::Asagi, 6, 14);
        assert_eq!(s.secili(14), Some(13));
        tasi(&mut s, Gorunum::Kutu, Yon::Yukari, 6, 14);
        assert_eq!(s.secili(14), Some(7));
        tasi(&mut s, Gorunum::Kutu, Yon::Yukari, 6, 14);
        assert_eq!(s.secili(14), Some(1));
        // İlk satırda yukarı: yerinde.
        tasi(&mut s, Gorunum::Kutu, Yon::Yukari, 6, 14);
        assert_eq!(s.secili(14), Some(1));
    }

    #[test]
    fn menude_yalniz_asagi_yukari() {
        let mut s = Secim::default();
        assert!(!tasi(&mut s, Gorunum::Menu, Yon::Sag, 1, 5));
        assert!(!tasi(&mut s, Gorunum::Menu, Yon::Sol, 1, 5));
        assert_eq!(s.secili(5), Some(0));
        assert!(tasi(&mut s, Gorunum::Menu, Yon::Asagi, 1, 5));
        assert_eq!(s.secili(5), Some(1));
        assert!(tasi(&mut s, Gorunum::Menu, Yon::Yukari, 1, 5));
        assert_eq!(s.secili(5), Some(0));
    }

    #[test]
    fn bos_listede_oklar_panik_yapmaz() {
        for g in [Gorunum::Kutu, Gorunum::TamEkran, Gorunum::Menu] {
            for y in [Yon::Sag, Yon::Sol, Yon::Asagi, Yon::Yukari] {
                let mut s = Secim::default();
                tasi(&mut s, g, y, 6, 0);
                tasi(&mut s, g, y, 0, 3);
                assert_eq!(s.secili(0), None);
            }
        }
    }

    #[test]
    fn kucuk_listede_kalmis_secimle_yukari() {
        // Seçim 9'dayken liste 4'e indi: gerçek yeri 3; bir satır (2 sütun) yukarı 1.
        let mut s = secimde(9, 10);
        tasi(&mut s, Gorunum::TamEkran, Yon::Yukari, 2, 4);
        assert_eq!(s.secili(4), Some(1));
    }
}
