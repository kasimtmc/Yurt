//! Pencere düğmelerinin yerleşimi: yer yetmezse önce başlık kısalır, sonra düğme yalnızca
//! simgeye iner.

/// Bir düğmede başlığın alabileceği en geniş yer, dp.
pub const EN_GENIS_BASLIK_DP: f32 = 160.0;
/// Başlığı gösterilen bir düğmede başlığın en dar yeri, dp; daha azına yer yoksa yalnız simge.
pub const EN_DAR_BASLIK_DP: f32 = 48.0;
/// Simge ve düğmenin iç boşlukları, dp (yalnız simgeli düğmenin bütün genişliği).
pub const SIMGE_VE_BOSLUK_DP: f32 = 36.0;
/// Düğmeler arası, dp.
pub const DUGME_ARASI_DP: f32 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DugmeBicimi {
    Tam { baslik_genisligi_dp: f32 },
    YalnizSimge,
}

/// `kullanilabilir_dp` genişliğe `pencere_sayisi` düğme sığdıran biçim.
pub fn dugme_bicimi(kullanilabilir_dp: f32, pencere_sayisi: usize) -> DugmeBicimi {
    if pencere_sayisi == 0 {
        return DugmeBicimi::Tam {
            baslik_genisligi_dp: EN_GENIS_BASLIK_DP,
        };
    }
    let n = pencere_sayisi as f32;
    let basliklara = kullanilabilir_dp - n * SIMGE_VE_BOSLUK_DP - (n - 1.0) * DUGME_ARASI_DP;
    let baslik = (basliklara / n).min(EN_GENIS_BASLIK_DP);
    // (NaN da buraya düşer: karşılaştırma yanlış çıkar)
    if baslik >= EN_DAR_BASLIK_DP {
        DugmeBicimi::Tam {
            baslik_genisligi_dp: baslik,
        }
    } else {
        DugmeBicimi::YalnizSimge
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn genis_yerde_en_genis_baslik() {
        assert_eq!(
            dugme_bicimi(1000.0, 3),
            DugmeBicimi::Tam {
                baslik_genisligi_dp: 160.0
            }
        );
    }

    #[test]
    fn dar_yerde_baslik_kisalir() {
        match dugme_bicimi(300.0, 3) {
            DugmeBicimi::Tam {
                baslik_genisligi_dp: g,
            } => {
                assert!((48.0..160.0).contains(&g), "{g}");
                assert!((g - 61.33).abs() < 0.1, "{g}");
            }
            b => panic!("{b:?}"),
        }
    }

    #[test]
    fn cok_pencerede_yalniz_simge() {
        assert_eq!(dugme_bicimi(400.0, 20), DugmeBicimi::YalnizSimge);
    }

    #[test]
    fn sifir_pencere_ve_sifir_yer_panik_yapmaz() {
        let _ = dugme_bicimi(0.0, 0);
        let _ = dugme_bicimi(0.0, 5);
        let _ = dugme_bicimi(-10.0, 1);
        let _ = dugme_bicimi(f32::NAN, 3);
    }

    #[test]
    fn sinirda_en_dar_baslik_tam_kalir() {
        // 2 düğme: 2·36 + 4 + 2·48 = 172.
        assert_eq!(
            dugme_bicimi(172.0, 2),
            DugmeBicimi::Tam {
                baslik_genisligi_dp: 48.0
            }
        );
        assert_eq!(dugme_bicimi(171.0, 2), DugmeBicimi::YalnizSimge);
    }
}
