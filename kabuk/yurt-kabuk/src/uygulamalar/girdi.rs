//! Tek bir `.desktop` dosyasının ayrıştırılması.

use super::Uygulama;
use super::baslat::exec_ayir;

/// `OnlyShowIn`/`NotShowIn` karşılaştırması için sabit masaüstü adı.
const MASAUSTU: &str = "Yurt";

/// Yerel ada göre değer: `tr_TR` > `tr` > düz anahtar.
#[derive(Default)]
struct Yerelli {
    tr_tr: Option<String>,
    tr: Option<String>,
    duz: Option<String>,
}

impl Yerelli {
    fn koy(&mut self, yerel: Option<&str>, deger: &str) {
        // Boş değer yok sayılır; böylece bir üst yerel ya da düz değer geçerli kalır.
        if deger.is_empty() {
            return;
        }
        let yuva = match yerel {
            None => &mut self.duz,
            Some("tr_TR") => &mut self.tr_tr,
            Some("tr") => &mut self.tr,
            Some(_) => return,
        };
        *yuva = Some(deger.to_string());
    }

    /// Görüntülenecek değer (çeviri varsa çeviri) ve çevrilmemiş düz değer.
    fn sec(self) -> (Option<String>, Option<String>) {
        let duz = self.duz.clone();
        (self.tr_tr.or(self.tr).or(self.duz), duz)
    }
}

fn mantiksal(d: &str) -> bool {
    d.trim().eq_ignore_ascii_case("true") || d.trim() == "1"
}

fn liste(d: &str) -> Vec<String> {
    d.split(';')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

/// `.desktop` içeriğini okur. Görünmeyecek, bozuk ya da `Name`/`Exec`i olmayan dosya için `None`.
pub(crate) fn ayristir(bayt: &[u8], kimlik: &str) -> Option<Uygulama> {
    let metin = std::str::from_utf8(bayt).ok()?;

    let mut grupta = false;
    let mut ad = Yerelli::default();
    let mut genel = Yerelli::default();
    let mut anahtar = Yerelli::default();
    let mut exec: Option<String> = None;
    let mut simge: Option<String> = None;
    let mut sinif: Option<String> = None;
    let mut tur: Option<String> = None;
    let mut gizli = false;
    let mut terminal = false;
    let mut yalniz: Option<Vec<String>> = None;
    let mut degil: Vec<String> = Vec::new();

    for satir in metin.lines() {
        let satir = satir.trim();
        if satir.is_empty() || satir.starts_with('#') {
            continue;
        }
        if satir.starts_with('[') && satir.ends_with(']') {
            grupta = satir == "[Desktop Entry]";
            continue;
        }
        if !grupta {
            continue;
        }
        let Some((anahtar_adi, deger)) = satir.split_once('=') else {
            continue;
        };
        let anahtar_adi = anahtar_adi.trim();
        let deger = deger.trim();
        let (taban, yerel) = match anahtar_adi.split_once('[') {
            Some((t, y)) => (t.trim(), Some(y.trim_end_matches(']').trim())),
            None => (anahtar_adi, None),
        };
        match taban {
            "Name" => ad.koy(yerel, deger),
            "GenericName" => genel.koy(yerel, deger),
            "Keywords" => anahtar.koy(yerel, deger),
            "Exec" if yerel.is_none() => exec = Some(deger.to_string()),
            "Icon" if yerel.is_none() => simge = Some(deger.to_string()),
            "StartupWMClass" if yerel.is_none() => sinif = Some(deger.to_string()),
            "Type" if yerel.is_none() => tur = Some(deger.to_string()),
            "NoDisplay" | "Hidden" if yerel.is_none() => gizli |= mantiksal(deger),
            "Terminal" if yerel.is_none() => terminal = mantiksal(deger),
            "OnlyShowIn" if yerel.is_none() => yalniz = Some(liste(deger)),
            "NotShowIn" if yerel.is_none() => degil = liste(deger),
            _ => {}
        }
    }

    if gizli || terminal {
        return None;
    }
    if tur.as_deref().is_some_and(|t| t != "Application") {
        return None;
    }
    if yalniz.is_some_and(|l| !l.iter().any(|m| m == MASAUSTU)) {
        return None;
    }
    if degil.iter().any(|m| m == MASAUSTU) {
        return None;
    }

    // `Name` zorunludur: yalnızca çevirisi olan dosya atlanır.
    let (ad, ad_duz) = ad.sec();
    ad_duz.as_ref()?;
    let ad = ad?;
    let (genel_ad, genel_duz) = genel.sec();
    let (anahtar_goruntulenen, anahtar_duz) = anahtar.sec();
    let komut = exec_ayir(&exec?)?;
    if komut.is_empty() {
        return None;
    }
    let ad_duz_fark = ad_duz.filter(|d| *d != ad);
    let genel_duz_fark = genel_duz.filter(|d| Some(d) != genel_ad.as_ref());
    Some(Uygulama {
        kimlik: kimlik.to_string(),
        ad,
        genel_ad,
        anahtar_sozcukler: anahtar_goruntulenen.map(|k| liste(&k)).unwrap_or_default(),
        ad_duz: ad_duz_fark,
        genel_ad_duz: genel_duz_fark,
        anahtar_duz: anahtar_duz.map(|k| liste(&k)).unwrap_or_default(),
        komut,
        simge: simge.filter(|s| !s.is_empty()),
        pencere_sinifi: sinif.filter(|s| !s.is_empty()),
    })
}

#[cfg(test)]
mod testler {
    use super::*;

    fn oku(metin: &str) -> Option<Uygulama> {
        ayristir(metin.as_bytes(), "x")
    }

    #[test]
    fn ad_once_turkce_cevirisi() {
        let u = oku("[Desktop Entry]\nName=Files\nName[tr]=Dosyalar\nExec=d\n").unwrap();
        assert_eq!(u.ad, "Dosyalar");
        let u =
            oku("[Desktop Entry]\nName=Files\nName[tr]=Dosyalar\nName[tr_TR]=Dosyalarım\nExec=d\n")
                .unwrap();
        assert_eq!(u.ad, "Dosyalarım");
        let u = oku("[Desktop Entry]\nName[tr_TR]=Dosyalarım\nName=Files\nExec=d\n").unwrap();
        assert_eq!(u.ad, "Dosyalarım");
        let u = oku("[Desktop Entry]\nName=Files\nName[de]=Dateien\nExec=d\n").unwrap();
        assert_eq!(u.ad, "Files");
    }

    #[test]
    fn yalniz_turkce_ad_atlanir() {
        assert!(oku("[Desktop Entry]\nName[tr_TR]=X\nExec=d\n").is_none());
    }

    #[test]
    fn eylem_grubu_karistirilmaz() {
        let u = oku(
            "[Desktop Entry]\nName=Raf\nExec=raf\n\n[Desktop Action yeni]\nName=Yeni pencere\nExec=raf --yeni\n",
        )
        .unwrap();
        assert_eq!(u.ad, "Raf");
        assert_eq!(u.komut, ["raf"]);
        // Ana grup sonda da olabilir.
        let u = oku("[Desktop Action yeni]\nName=Yeni\n\n[Desktop Entry]\nName=Raf\nExec=raf\n")
            .unwrap();
        assert_eq!(u.ad, "Raf");
    }

    #[test]
    fn gizliler_atlanir() {
        let taban = |ek: &str| format!("[Desktop Entry]\nName=A\nExec=a\n{ek}\n");
        for ek in [
            "NoDisplay=true",
            "Hidden=true",
            "Type=Link",
            "Terminal=true",
            "OnlyShowIn=GNOME;",
            "NotShowIn=Yurt;",
            "NotShowIn=GNOME;Yurt;",
        ] {
            assert!(oku(&taban(ek)).is_none(), "{ek} listede olmamalı");
        }
        for ek in [
            "OnlyShowIn=Yurt;GNOME;",
            "NotShowIn=GNOME;",
            "NoDisplay=false",
            "Type=Application",
        ] {
            assert!(oku(&taban(ek)).is_some(), "{ek} listede olmalı");
        }
    }

    #[test]
    fn bozuk_dosya_panik_yapmaz() {
        assert!(ayristir(b"[Desktop Entry]\nName=\xff\xfe\nExec=a\n", "x").is_none());
        assert!(oku("[Desktop Entry]\nName=Adsız\n").is_none());
        assert!(oku("").is_none());
        assert!(oku("[Desktop Entry").is_none());
        assert!(oku("[Desktop Entry]\nName=A\nExec=\"kapanmamış\n").is_none());
        assert!(oku("[Desktop Entry]\nName=A\nExec=%U\n").is_none());
        assert!(oku("=\n[]\n[[\n\u{0}\n").is_none());
    }

    #[test]
    fn yorum_ve_bosluk() {
        let u = oku(
            "# yorum\n\n[Desktop Entry]\n# Name=Yanlış\nName = Raf\n  Exec = raf %U\nIcon = raf\n",
        )
        .unwrap();
        assert_eq!(u.ad, "Raf");
        assert_eq!(u.komut, ["raf"]);
        assert_eq!(u.simge.as_deref(), Some("raf"));
    }

    #[test]
    fn ek_alanlar() {
        let u = oku(
            "[Desktop Entry]\nName=Raf\nExec=raf\nGenericName=Files\nGenericName[tr]=Dosya Yöneticisi\nKeywords=a;b;\nKeywords[tr]=dosya;;klasör;\nStartupWMClass=Raf\n",
        )
        .unwrap();
        assert_eq!(u.genel_ad.as_deref(), Some("Dosya Yöneticisi"));
        assert_eq!(u.anahtar_sozcukler, ["dosya", "klasör"]);
        assert_eq!(u.pencere_sinifi.as_deref(), Some("Raf"));
        assert_eq!(u.kimlik, "x");
    }

    #[test]
    fn bos_ceviri_yedege_duser() {
        let u = oku("[Desktop Entry]\nName=Files\nName[tr]=\nGenericName=Browser\nGenericName[tr]=\nExec=d\n")
            .unwrap();
        assert_eq!(u.ad, "Files");
        assert_eq!(u.genel_ad.as_deref(), Some("Browser"));
    }

    #[test]
    fn duz_degerler_saklanir() {
        let u = oku("[Desktop Entry]\nName=Files\nName[tr]=Dosyalar\nKeywords=files;folder;\nKeywords[tr]=dosya;\nExec=d\n")
            .unwrap();
        assert_eq!(u.ad, "Dosyalar");
        assert_eq!(u.ad_duz.as_deref(), Some("Files"));
        assert_eq!(u.anahtar_duz, ["files", "folder"]);
    }
}
