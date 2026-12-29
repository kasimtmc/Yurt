//! Kurulu uygulamalar: `.desktop` okuma, arama, başlatma ve simge bulma.

mod arama;
mod baslat;
pub(crate) mod girdi;
mod simge;
mod turkce;

pub use arama::ara;
pub use baslat::{baslat, exec_ayir};
pub use simge::simge_yolu;
pub use turkce::{turkce_karsilastir, turkce_kucuk};

use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Uygulama {
    /// `.desktop` uzantısız dosya kimliği, örn. `com.kasim.Raf`.
    pub kimlik: String,
    pub ad: String,
    pub genel_ad: Option<String>,
    pub anahtar_sozcukler: Vec<String>,
    /// Alan kodları atılmış argv.
    pub komut: Vec<String>,
    pub simge: Option<String>,
    /// `StartupWMClass`.
    pub pencere_sinifi: Option<String>,
    /// Çevrilmemiş `Name` (görünen ad çeviriyse ve ondan farklıysa); yalnız arama için.
    pub ad_duz: Option<String>,
    /// Çevrilmemiş `GenericName` (görünenden farklıysa); yalnız arama için.
    pub genel_ad_duz: Option<String>,
    /// Çevrilmemiş `Keywords`; yalnız arama için.
    pub anahtar_duz: Vec<String>,
}

/// `$XDG_DATA_HOME`, sonra `$XDG_DATA_DIRS`; her birinin `applications/` klasörü.
pub fn uygulama_klasorleri() -> Vec<PathBuf> {
    simge_ve_veri_klasorleri()
        .into_iter()
        .map(|k| k.join("applications"))
        .collect()
}

/// XDG veri klasörleri (başlarında `$XDG_DATA_HOME`), tekrarsız.
pub(crate) fn simge_ve_veri_klasorleri() -> Vec<PathBuf> {
    let ortam = |ad: &str| std::env::var(ad).ok().filter(|d| !d.is_empty());
    let mut sonuc: Vec<PathBuf> = Vec::new();
    let ev = ortam("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| ortam("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    sonuc.extend(ev);
    let dizi = ortam("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".to_string());
    for parca in dizi.split(':').filter(|p| !p.is_empty()) {
        sonuc.push(PathBuf::from(parca));
    }
    let mut goruldu = HashSet::new();
    sonuc.retain(|k| goruldu.insert(k.clone()));
    sonuc
}

/// Klasörlerdeki uygulamaları okur; aynı kimlik için önce bulunan kazanır.
/// Sonuç Türkçe alfabetik sıradadır. Okunamayan ya da bozuk dosyalar atlanır.
pub fn uygulamalari_oku(klasorler: &[PathBuf]) -> Vec<Uygulama> {
    let mut goruldu: HashSet<String> = HashSet::new();
    let mut sonuc = Vec::new();
    for klasor in klasorler {
        let mut dosyalar = Vec::new();
        dosyalari_topla(klasor, klasor, 0, &mut dosyalar);
        dosyalar.sort();
        for (kimlik, yol) in dosyalar {
            // Gizli bir dosya da aynı kimlikli sonrakileri gölgeler (XDG kuralı).
            if !goruldu.insert(kimlik.clone()) {
                continue;
            }
            let Ok(bayt) = std::fs::read(&yol) else {
                continue;
            };
            if let Some(u) = girdi::ayristir(&bayt, &kimlik) {
                sonuc.push(u);
            }
        }
    }
    sonuc.sort_by(|a, b| turkce_karsilastir(&a.ad, &b.ad).then_with(|| a.kimlik.cmp(&b.kimlik)));
    sonuc
}

const EN_FAZLA_DERINLIK: usize = 8;

fn dosyalari_topla(kok: &Path, klasor: &Path, derinlik: usize, cikti: &mut Vec<(String, PathBuf)>) {
    if derinlik > EN_FAZLA_DERINLIK {
        return;
    }
    let Ok(girdiler) = std::fs::read_dir(klasor) else {
        return;
    };
    for g in girdiler.flatten() {
        let yol = g.path();
        if yol.is_dir() {
            dosyalari_topla(kok, &yol, derinlik + 1, cikti);
        } else if yol.extension().is_some_and(|e| e == "desktop") {
            let Ok(goreli) = yol.strip_prefix(kok) else {
                continue;
            };
            let Some(goreli) = goreli.to_str() else {
                continue;
            };
            let kimlik = goreli.trim_end_matches(".desktop").replace('/', "-");
            cikti.push((kimlik, yol));
        }
    }
}

/// Bir pencerenin uygulama kimliğinden (app_id) uygulamayı bulur: önce dosya kimliği,
/// sonra `StartupWMClass`, sonra büyük/küçük harf duyarsız dosya kimliği.
pub fn pencerenin_uygulamasi<'a>(
    uygulamalar: &'a [Uygulama],
    uygulama_kimligi: &str,
) -> Option<&'a Uygulama> {
    if uygulama_kimligi.is_empty() {
        return None;
    }
    uygulamalar
        .iter()
        .find(|u| u.kimlik == uygulama_kimligi)
        .or_else(|| {
            uygulamalar.iter().find(|u| {
                u.pencere_sinifi
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case(uygulama_kimligi))
            })
        })
        .or_else(|| {
            uygulamalar
                .iter()
                .find(|u| u.kimlik.eq_ignore_ascii_case(uygulama_kimligi))
        })
}

#[cfg(test)]
pub(crate) fn test_klasoru(alt: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("testdata")
        .join(alt)
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::fs;

    fn adlar(l: &[Uygulama]) -> Vec<&str> {
        l.iter().map(|u| u.ad.as_str()).collect()
    }

    fn gecici(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("yurt-kabuk-test-{}-{ad}", std::process::id()));
        let _ = fs::remove_dir_all(&k);
        fs::create_dir_all(&k).unwrap();
        k
    }

    #[test]
    fn testdata_okunur_ve_alfabetik() {
        let l = uygulamalari_oku(&[test_klasoru("applications")]);
        assert_eq!(
            adlar(&l),
            [
                "Ayarlar",
                "Konrul",
                "Raf",
                "Sergi",
                "Tını",
                "Yeni Sergi Aracı"
            ]
        );
    }

    #[test]
    fn bozuk_klasor_yalniz_saglami_verir() {
        let l = uygulamalari_oku(&[test_klasoru("bozuk")]);
        assert_eq!(adlar(&l), ["Sağlam"]);
    }

    #[test]
    fn once_bulunan_kazanir() {
        let a = gecici("once-a");
        let b = gecici("once-b");
        fs::write(
            a.join("com.kasim.Raf.desktop"),
            "[Desktop Entry]\nName=Birinci\nExec=a\n",
        )
        .unwrap();
        fs::write(
            b.join("com.kasim.Raf.desktop"),
            "[Desktop Entry]\nName=Ikinci\nExec=b\n",
        )
        .unwrap();
        let l = uygulamalari_oku(&[a.clone(), b.clone()]);
        assert_eq!(adlar(&l), ["Birinci"]);
        let _ = fs::remove_dir_all(a);
        let _ = fs::remove_dir_all(b);
    }

    #[test]
    fn alt_klasor_kimligi_tireli() {
        let k = gecici("alt");
        fs::create_dir_all(k.join("kde")).unwrap();
        fs::write(k.join("kde/x.desktop"), "[Desktop Entry]\nName=X\nExec=x\n").unwrap();
        let l = uygulamalari_oku(std::slice::from_ref(&k));
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].kimlik, "kde-x");
        let _ = fs::remove_dir_all(k);
    }

    #[test]
    fn olmayan_klasor_sorun_cikarmaz() {
        assert!(uygulamalari_oku(&[PathBuf::from("/yok/boyle/klasor")]).is_empty());
    }

    #[test]
    fn klasorler_ortamdan() {
        let _kilit = crate::test_ortam::kilitle();
        crate::test_ortam::ayarla("XDG_DATA_HOME", Some("/a"));
        crate::test_ortam::ayarla("XDG_DATA_DIRS", Some("/b::/c:/a"));
        assert_eq!(
            uygulama_klasorleri(),
            [
                PathBuf::from("/a/applications"),
                PathBuf::from("/b/applications"),
                PathBuf::from("/c/applications")
            ]
        );
        crate::test_ortam::ayarla("XDG_DATA_HOME", None);
        crate::test_ortam::ayarla("XDG_DATA_DIRS", None);
    }

    fn u(kimlik: &str, sinif: Option<&str>) -> Uygulama {
        Uygulama {
            kimlik: kimlik.to_string(),
            ad: kimlik.to_string(),
            genel_ad: None,
            anahtar_sozcukler: vec![],
            komut: vec!["x".to_string()],
            simge: None,
            pencere_sinifi: sinif.map(str::to_string),
            ad_duz: None,
            genel_ad_duz: None,
            anahtar_duz: vec![],
        }
    }

    #[test]
    fn pencerenin_uygulamasi_kimlikle_eslesir() {
        let l = [u("com.kasim.Sergi", None), u("com.kasim.Raf", Some("Raf"))];
        assert_eq!(
            pencerenin_uygulamasi(&l, "com.kasim.Raf").unwrap().kimlik,
            "com.kasim.Raf"
        );
    }

    #[test]
    fn pencerenin_uygulamasi_sinifla_eslesir() {
        let l = [u("com.kasim.Sergi", None), u("com.kasim.Raf", Some("Raf"))];
        assert_eq!(
            pencerenin_uygulamasi(&l, "raf").unwrap().kimlik,
            "com.kasim.Raf"
        );
    }

    #[test]
    fn pencerenin_uygulamasi_eslesme_yoksa_none() {
        let l = [u("com.kasim.Raf", Some("Raf"))];
        assert!(pencerenin_uygulamasi(&l, "baska").is_none());
        assert!(pencerenin_uygulamasi(&l, "").is_none());
    }
}
