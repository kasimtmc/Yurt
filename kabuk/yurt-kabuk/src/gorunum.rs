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

/// Simgesi olmayan uygulamanın karesi: (zemin, yazı), `0xRRGGBB`.
pub fn kare_renkleri(uygulama_kimligi: &str) -> (u32, u32) {
    KARE_RENKLERI[(fnv1a(uygulama_kimligi.as_bytes()) % KARE_RENKLERI.len() as u64) as usize]
}

/// Karelerin renkleri (zemin, yazı): Yurt mavisi, koyu mavi ve taslaktaki şeftali ile yeşil.
pub const KARE_RENKLERI: [(u32, u32); 4] = [
    (0x41B4CE, 0x2B2420),
    (0x237386, 0xF3EEE5),
    (0xE8A27C, 0x2B2420),
    (0x9BC48B, 0x2B2420),
];

/// 64 bitlik FNV-1a: Rust sürümleri arasında değişmeyen bir karma (`DefaultHasher` değişebilir).
fn fnv1a(bayt: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bayt {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Karenin üstündeki baş harf, Türkçe büyük harfle (`i` → `İ`); ad boşsa `?`.
pub fn bas_harf(ad: &str) -> String {
    match ad.trim_start().chars().next() {
        None => "?".to_string(),
        Some('i') => "İ".to_string(),
        Some('ı') => "I".to_string(),
        Some(c) => c.to_uppercase().collect(),
    }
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

    #[test]
    fn kare_rengi_sabit_ve_paletten() {
        // FNV-1a: sürümden sürüme aynı.
        assert_eq!(kare_renkleri("yurt.raf"), kare_renkleri("yurt.raf"));
        for k in [
            "",
            "yurt.raf",
            "yurt.tini",
            "yurt.sergi",
            "org.gnome.Nautilus",
        ] {
            assert!(KARE_RENKLERI.contains(&kare_renkleri(k)), "{k}");
        }
        assert_eq!(
            kare_renkleri(""),
            KARE_RENKLERI[fnv1a(b"") as usize % KARE_RENKLERI.len()]
        );
        assert_eq!(fnv1a(b"a"), 0xaf63dc4c8601ec8c);
    }

    #[test]
    fn farkli_kimlikler_farkli_renk_alabilir() {
        let renkler: std::collections::HashSet<(u32, u32)> =
            ["yurt.raf", "yurt.tini", "yurt.sergi", "a", "b", "c"]
                .iter()
                .map(|k| kare_renkleri(k))
                .collect();
        assert!(renkler.len() > 1);
    }

    #[test]
    fn bas_harf_turkce_buyuk() {
        assert_eq!(bas_harf("raf"), "R");
        assert_eq!(bas_harf("ırmak"), "I");
        assert_eq!(bas_harf("izmir"), "İ");
        assert_eq!(bas_harf("  şiir"), "Ş");
        assert_eq!(bas_harf(""), "?");
    }
}
