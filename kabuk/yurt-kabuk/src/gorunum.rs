//! Tamga ile Yula'nın paylaştığı tasarım değerleri.

pub const TAMGA_YUKSEKLIK_DP: f32 = 36.0;
pub const TAMGA_KENAR_DP: f32 = 8.0;
pub const TAMGA_KOSE_DP: f32 = 12.0;
pub const TAMGA_IC_BOSLUK_DP: f32 = 8.0;
pub const YURT_SIMGESI_PX: f32 = 22.0;
pub const MENU_ARALIK_DP: f32 = 8.0;

/// Renkler `0xRRGGBB` olarak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Renkler {
    pub zemin: u32,
    pub yazi: u32,
    pub mavi: u32,
    pub koyu_mavi: u32,
    /// Seçili öğenin zemini (Yurt uygulamalarındaki şeftali).
    pub seftali: u32,
    /// Şeftali zemin üstündeki yazı.
    pub seftali_yazi: u32,
}

pub fn renkler(koyu: bool) -> Renkler {
    if koyu {
        Renkler {
            zemin: 0x2B2420,
            yazi: 0xF3EEE5,
            mavi: 0x41B4CE,
            koyu_mavi: 0x237386,
            seftali: 0x5E3520,
            seftali_yazi: 0xFFDBC8,
        }
    } else {
        Renkler {
            zemin: 0xF3EEE5,
            yazi: 0x2B2420,
            mavi: 0x41B4CE,
            koyu_mavi: 0x237386,
            seftali: 0xFFDBC8,
            seftali_yazi: 0x3B1E0E,
        }
    }
}

/// Camın opaklığı: bulanıklıkla açıkta %75, koyuda %65; bulanıklık yoksa %92.
pub fn cam_opakligi(koyu: bool, bulanik: bool) -> f32 {
    match (bulanik, koyu) {
        (false, _) => 0.92,
        (true, true) => 0.65,
        (true, false) => 0.75,
    }
}

/// Yurt simgesinin (x, y, boyut) değeri, dp, ekranın sol üstünden.
pub fn yurt_simgesi_yeri() -> (f32, f32, f32) {
    (
        TAMGA_KENAR_DP + TAMGA_IC_BOSLUK_DP,
        TAMGA_KENAR_DP + (TAMGA_YUKSEKLIK_DP - YURT_SIMGESI_PX) / 2.0,
        YURT_SIMGESI_PX,
    )
}

/// Yula menüsünün sol üst köşesi, dp.
pub fn menu_yeri() -> (f32, f32) {
    (
        TAMGA_KENAR_DP,
        TAMGA_KENAR_DP + TAMGA_YUKSEKLIK_DP + MENU_ARALIK_DP,
    )
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn cam_opakligi_oranlari() {
        assert_eq!(cam_opakligi(true, true), 0.65);
        assert_eq!(cam_opakligi(false, true), 0.75);
        assert_eq!(cam_opakligi(true, false), 0.92);
        assert_eq!(cam_opakligi(false, false), 0.92);
    }

    #[test]
    fn menu_yeri_degeri() {
        assert_eq!(menu_yeri(), (8.0, 52.0));
    }

    #[test]
    fn renk_degerleri() {
        assert_eq!(renkler(true).zemin, 0x2B2420);
        assert_eq!(renkler(true).mavi, 0x41B4CE);
        assert_eq!(renkler(false).zemin, 0xF3EEE5);
        assert_eq!(renkler(false).yazi, 0x2B2420);
        assert_eq!(renkler(true).seftali, 0x5E3520);
        assert_eq!(renkler(false).seftali, 0xFFDBC8);
        assert_eq!(renkler(false).koyu_mavi, 0x237386);
    }

    #[test]
    fn simge_yeri_dikey_ortada() {
        assert_eq!(yurt_simgesi_yeri(), (16.0, 15.0, 22.0));
    }
}
