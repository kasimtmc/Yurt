//! Uygulama arama: ad başı, ad içi, sonra genel ad ve anahtar sözcükler.

use super::Uygulama;
use super::turkce::{arama_bicimi, turkce_karsilastir};

/// Katman 0: adın başı. Katman 1: adın içinde herhangi bir yer (sözcük başları dahil).
/// Katman 2: genel ad ya da anahtar sözcük. Katman içinde Türkçe alfabetik.
/// Boş (ya da yalnız boşluk) sorgu hepsini alfabetik verir.
/// Eşleştirme harf boyuna bakmaz ve I, ı, İ, i harflerini ayırmaz
/// ("ink" Inkscape'i, "tini" ya da "TINI" Tını'yı bulur); sıralama Türkçe alfabeyle.
pub fn ara<'a>(uygulamalar: &'a [Uygulama], sorgu: &str) -> Vec<&'a Uygulama> {
    let sorgu = arama_bicimi(sorgu.trim());
    let mut bulunanlar: Vec<(u8, &Uygulama)> = Vec::new();
    for u in uygulamalar {
        if sorgu.is_empty() {
            bulunanlar.push((0, u));
            continue;
        }
        let adlar: Vec<String> = std::iter::once(&u.ad)
            .chain(u.ad_duz.as_ref())
            .map(|a| arama_bicimi(a))
            .collect();
        let icerir = |g: &String| arama_bicimi(g).contains(&sorgu);
        let katman = if adlar.iter().any(|a| a.starts_with(&sorgu)) {
            0
        } else if adlar.iter().any(|a| a.contains(&sorgu)) {
            1
        } else if u.genel_ad.iter().chain(u.genel_ad_duz.iter()).any(icerir)
            || u.anahtar_sozcukler
                .iter()
                .chain(u.anahtar_duz.iter())
                .any(icerir)
        {
            2
        } else {
            continue;
        };
        bulunanlar.push((katman, u));
    }
    bulunanlar.sort_by(|(ka, a), (kb, b)| {
        ka.cmp(kb)
            .then_with(|| turkce_karsilastir(&a.ad, &b.ad))
            .then_with(|| a.kimlik.cmp(&b.kimlik))
    });
    bulunanlar.into_iter().map(|(_, u)| u).collect()
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::uygulamalar::{test_klasoru, uygulamalari_oku};

    fn bul(l: &[Uygulama], sorgu: &str) -> Vec<String> {
        ara(l, sorgu).iter().map(|u| u.ad.clone()).collect()
    }

    fn liste() -> Vec<Uygulama> {
        uygulamalari_oku(&[test_klasoru("applications")])
    }

    #[test]
    fn ad_basi_once_sonra_ad_ici() {
        assert_eq!(bul(&liste(), "ser"), ["Sergi", "Yeni Sergi Aracı"]);
    }

    #[test]
    fn genel_ad_ile() {
        assert_eq!(bul(&liste(), "dosya"), ["Raf"]);
    }

    #[test]
    fn buyuk_harf_ve_turkce_i() {
        assert_eq!(bul(&liste(), "TINI"), ["Tını"]);
    }

    #[test]
    fn anahtar_sozcukle() {
        assert_eq!(bul(&liste(), "tercih"), ["Ayarlar"]);
    }

    #[test]
    fn bos_sorgu_hepsi_alfabetik() {
        let tum = [
            "Ayarlar",
            "Konrul",
            "Raf",
            "Sergi",
            "Tını",
            "Yeni Sergi Aracı",
        ];
        assert_eq!(bul(&liste(), ""), tum);
        assert_eq!(bul(&liste(), "   "), tum);
        // Girdi sırası ne olursa olsun sonuç alfabetik.
        let mut ters = liste();
        ters.reverse();
        assert_eq!(bul(&ters, ""), tum);
    }

    #[test]
    fn eslesme_yoksa_bos() {
        assert!(bul(&liste(), "xyz").is_empty());
    }

    #[test]
    fn katman_sirasi() {
        // "ra": Raf (ad başı), "Yeni Sergi Aracı" (ad içi), Sergi'nin genel adı "Resim..." değil -> yok.
        assert_eq!(bul(&liste(), "ra"), ["Raf", "Yeni Sergi Aracı"]);
    }

    #[test]
    fn cevrilmemis_ad_ve_anahtarlar_aranir() {
        let u = crate::uygulamalar::girdi::ayristir(
            "[Desktop Entry]\nName=Files\nName[tr]=Dosyalar\nKeywords=folder;\nKeywords[tr]=klasör;\nExec=d\n".as_bytes(),
            "d",
        )
        .unwrap();
        let l = [u];
        assert_eq!(bul(&l, "files"), ["Dosyalar"]);
        assert_eq!(bul(&l, "fil"), ["Dosyalar"]);
        assert_eq!(bul(&l, "folder"), ["Dosyalar"]);
        assert_eq!(bul(&l, "klasör"), ["Dosyalar"]);
        assert_eq!(l[0].ad, "Dosyalar");
    }

    #[test]
    fn i_harfleri_eslesmede_ayrilmaz() {
        let u = crate::uygulamalar::girdi::ayristir(
            "[Desktop Entry]\nName=Inkscape\nExec=inkscape\n".as_bytes(),
            "inkscape",
        )
        .unwrap();
        let l = [u];
        assert_eq!(bul(&l, "ink"), ["Inkscape"]);
        assert_eq!(bul(&l, "Ink"), ["Inkscape"]);
        assert_eq!(bul(&l, "ınk"), ["Inkscape"]);
        assert_eq!(bul(&l, "scape"), ["Inkscape"]);
        // Gösterilen ad Türkçe kurallarla değişmez.
        assert_eq!(l[0].ad, "Inkscape");
    }

    #[test]
    fn tini_kucuk_harfle_bulunur() {
        assert_eq!(bul(&liste(), "tini"), ["Tını"]);
        assert_eq!(bul(&liste(), "TINI"), ["Tını"]);
        assert_eq!(bul(&liste(), "tİnİ"), ["Tını"]);
    }
}
