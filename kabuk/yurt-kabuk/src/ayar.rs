//! Yula'nın ayar dosyası: `$XDG_CONFIG_HOME/yurt/yula.toml`.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gorunum {
    #[default]
    Kutu,
    TamEkran,
    Menu,
}

/// `$XDG_CONFIG_HOME/yurt/yula.toml`, yoksa `~/.config/yurt/yula.toml`.
pub fn ayar_yolu() -> PathBuf {
    let taban = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
    };
    taban.join("yurt").join("yula.toml")
}

/// Görünümü okur. İkinci değer günlüğe yazılacak uyarıdır; dosya yoksa uyarı yoktur.
pub fn gorunumu_oku(yol: &Path) -> (Gorunum, Option<String>) {
    let metin = match std::fs::read_to_string(yol) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Gorunum::Kutu, None),
        Err(e) => {
            return (
                Gorunum::Kutu,
                Some(format!("{} okunamadı: {e}", yol.display())),
            );
        }
    };
    let tablo: toml::Table = match metin.parse() {
        Ok(t) => t,
        Err(e) => {
            return (Gorunum::Kutu, Some(format!("{} bozuk: {e}", yol.display())));
        }
    };
    match tablo.get("gorunum") {
        None => (Gorunum::Kutu, None),
        Some(toml::Value::String(s)) => match s.as_str() {
            "kutu" => (Gorunum::Kutu, None),
            "tam-ekran" => (Gorunum::TamEkran, None),
            "menu" => (Gorunum::Menu, None),
            diger => (
                Gorunum::Kutu,
                Some(format!(
                    "gorunum = \"{diger}\" bilinmiyor (kutu, tam-ekran, menu); kutu kullanılıyor"
                )),
            ),
        },
        Some(diger) => (
            Gorunum::Kutu,
            Some(format!(
                "gorunum bir metin olmalı, {diger} bulundu; kutu kullanılıyor"
            )),
        ),
    }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::test_ortam::{ayarla, kilitle};

    fn dosya(ad: &str, icerik: Option<&str>) -> PathBuf {
        let klasor = std::env::temp_dir().join(format!("yurt-ayar-{}-{ad}", std::process::id()));
        std::fs::create_dir_all(&klasor).unwrap();
        let yol = klasor.join("yula.toml");
        let _ = std::fs::remove_file(&yol);
        if let Some(i) = icerik {
            std::fs::write(&yol, i).unwrap();
        }
        yol
    }

    fn temizle(yol: &Path) {
        let _ = std::fs::remove_dir_all(yol.parent().unwrap());
    }

    fn oku(ad: &str, icerik: Option<&str>) -> (Gorunum, Option<String>) {
        let yol = dosya(ad, icerik);
        let s = gorunumu_oku(&yol);
        temizle(&yol);
        s
    }

    #[test]
    fn dosya_yoksa_kutu() {
        assert_eq!(oku("yok", None), (Gorunum::Kutu, None));
    }

    #[test]
    fn bilinen_degerler() {
        assert_eq!(
            oku("tam", Some("gorunum = \"tam-ekran\"")),
            (Gorunum::TamEkran, None)
        );
        assert_eq!(
            oku("menu", Some("gorunum = \"menu\"")),
            (Gorunum::Menu, None)
        );
        assert_eq!(
            oku("kutu", Some("gorunum = \"kutu\"")),
            (Gorunum::Kutu, None)
        );
    }

    #[test]
    fn bilinmeyen_deger_uyari_verir() {
        let (g, u) = oku("yuvarlak", Some("gorunum = \"yuvarlak\""));
        assert_eq!(g, Gorunum::Kutu);
        assert!(u.unwrap().contains("yuvarlak"));
    }

    #[test]
    fn bozuk_toml_uyari_verir() {
        let (g, u) = oku("bozuk", Some("gorunum = = ["));
        assert_eq!(g, Gorunum::Kutu);
        assert!(u.is_some());
    }

    #[test]
    fn metin_olmayan_deger_uyari_verir() {
        let (g, u) = oku("sayi", Some("gorunum = 3"));
        assert_eq!(g, Gorunum::Kutu);
        assert!(u.is_some());
    }

    #[test]
    fn anahtar_yoksa_sessiz_kutu() {
        assert_eq!(oku("anahtaryok", Some("baska = 1")), (Gorunum::Kutu, None));
    }

    #[test]
    fn ayar_yolu_ortamdan() {
        let _k = kilitle();
        ayarla("XDG_CONFIG_HOME", Some("/x/ayar"));
        assert_eq!(ayar_yolu(), PathBuf::from("/x/ayar/yurt/yula.toml"));
        ayarla("XDG_CONFIG_HOME", None);
        ayarla("HOME", Some("/home/t"));
        assert_eq!(ayar_yolu(), PathBuf::from("/home/t/.config/yurt/yula.toml"));
    }
}
