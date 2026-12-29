//! Simge dosyasını bulma: temalar `$YURT_SIMGE_TEMASI`, sonra `hicolor`; son çare pixmaps.

use super::simge_ve_veri_klasorleri;
use std::path::{Path, PathBuf};

const UZANTILAR: [&str; 3] = ["png", "svg", "xpm"];

fn uzantiyla_bul(klasor: &Path, ad: &str) -> Option<PathBuf> {
    UZANTILAR
        .iter()
        .map(|u| klasor.join(format!("{ad}.{u}")))
        .find(|y| y.is_file())
}

/// `NxN` biçimli klasör adından `N`.
fn boyut_oku(ad: &str) -> Option<u32> {
    let (a, b) = ad.split_once('x')?;
    let a: u32 = a.parse().ok()?;
    let b: u32 = b.parse().ok()?;
    (a == b).then_some(a)
}

/// Bir tema klasöründe sırayla: tam boyut, `scalable`, en yakın boyut.
fn temada_bul(tema: &Path, ad: &str, boyut_px: u32) -> Option<PathBuf> {
    if let Some(y) = uzantiyla_bul(&tema.join(format!("{boyut_px}x{boyut_px}/apps")), ad) {
        return Some(y);
    }
    if let Some(y) = uzantiyla_bul(&tema.join("scalable/apps"), ad) {
        return Some(y);
    }
    let mut boyutlar: Vec<u32> = std::fs::read_dir(tema)
        .ok()?
        .flatten()
        .filter_map(|g| boyut_oku(g.file_name().to_str()?))
        .collect();
    boyutlar.sort_by_key(|b| (b.abs_diff(boyut_px), *b));
    boyutlar
        .into_iter()
        .find_map(|b| uzantiyla_bul(&tema.join(format!("{b}x{b}/apps")), ad))
}

/// Simge adı ya da mutlak yoldan dosya yolu. Bulunamazsa `None`.
pub fn simge_yolu(simge: &str, boyut_px: u32) -> Option<PathBuf> {
    if simge.is_empty() {
        return None;
    }
    if simge.starts_with('/') {
        let yol = PathBuf::from(simge);
        return yol.is_file().then_some(yol);
    }
    let mut temalar: Vec<String> = Vec::new();
    if let Some(t) = std::env::var("YURT_SIMGE_TEMASI")
        .ok()
        .filter(|t| !t.is_empty())
    {
        temalar.push(t);
    }
    if !temalar.iter().any(|t| t == "hicolor") {
        temalar.push("hicolor".to_string());
    }

    let mut kokler: Vec<PathBuf> = Vec::new();
    if let Some(ev) = std::env::var("HOME").ok().filter(|e| !e.is_empty()) {
        kokler.push(PathBuf::from(ev).join(".icons"));
    }
    kokler.extend(
        simge_ve_veri_klasorleri()
            .into_iter()
            .map(|k| k.join("icons")),
    );

    for tema in &temalar {
        for kok in &kokler {
            if let Some(y) = temada_bul(&kok.join(tema), simge, boyut_px) {
                return Some(y);
            }
        }
    }
    uzantiyla_bul(Path::new("/usr/share/pixmaps"), simge)
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::test_ortam::{ayarla, kilitle};
    use crate::uygulamalar::test_klasoru;

    fn ortami_kur() {
        ayarla("XDG_DATA_HOME", Some("/yok/boyle/klasor"));
        ayarla("XDG_DATA_DIRS", test_klasoru("").to_str());
        ayarla("YURT_SIMGE_TEMASI", None);
    }

    fn ortami_sifirla() {
        ayarla("XDG_DATA_HOME", None);
        ayarla("XDG_DATA_DIRS", None);
        ayarla("YURT_SIMGE_TEMASI", None);
    }

    #[test]
    fn tam_boyut_png() {
        let _k = kilitle();
        ortami_kur();
        let y = simge_yolu("raf", 48);
        ortami_sifirla();
        assert!(y.unwrap().ends_with("icons/hicolor/48x48/apps/raf.png"));
    }

    #[test]
    fn en_yakin_boyut() {
        let _k = kilitle();
        ortami_kur();
        let y = simge_yolu("raf", 22);
        ortami_sifirla();
        assert!(y.unwrap().ends_with("icons/hicolor/48x48/apps/raf.png"));
    }

    #[test]
    fn scalable_svg() {
        let _k = kilitle();
        ortami_kur();
        let y = simge_yolu("sergi", 48);
        ortami_sifirla();
        assert!(
            y.unwrap()
                .ends_with("icons/hicolor/scalable/apps/sergi.svg")
        );
    }

    #[test]
    fn mutlak_yol() {
        let _k = kilitle();
        ortami_kur();
        let var = test_klasoru("icons/hicolor/48x48/apps/raf.png");
        let a = simge_yolu(var.to_str().unwrap(), 48);
        let b = simge_yolu("/mutlak/yol.png", 48);
        ortami_sifirla();
        assert_eq!(a, Some(var));
        assert_eq!(b, None);
    }

    #[test]
    fn olmayan_simge() {
        let _k = kilitle();
        ortami_kur();
        let y = simge_yolu("yok", 48);
        let bos = simge_yolu("", 48);
        ortami_sifirla();
        assert_eq!(y, None);
        assert_eq!(bos, None);
    }

    #[test]
    fn ozel_tema_hicolordan_once() {
        let _k = kilitle();
        ortami_kur();
        let kok = std::env::temp_dir().join(format!("yurt-kabuk-tema-{}", std::process::id()));
        let klasor = kok.join("icons/ozel/48x48/apps");
        std::fs::create_dir_all(&klasor).unwrap();
        std::fs::write(klasor.join("raf.png"), b"x").unwrap();
        ayarla(
            "XDG_DATA_DIRS",
            Some(&format!("{}:{}", kok.display(), test_klasoru("").display())),
        );
        ayarla("YURT_SIMGE_TEMASI", Some("ozel"));
        let y = simge_yolu("raf", 48);
        ortami_sifirla();
        let _ = std::fs::remove_dir_all(&kok);
        assert!(y.unwrap().ends_with("icons/ozel/48x48/apps/raf.png"));
    }
}
