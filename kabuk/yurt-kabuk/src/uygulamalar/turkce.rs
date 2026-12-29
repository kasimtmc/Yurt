//! Türkçe küçük harf çevirisi ve alfabe sırası (elle yazılmış tablo).

use std::cmp::Ordering;

/// `İ` -> `i`, `I` -> `ı`; öteki harfler olağan küçük harfe çevrilir.
pub fn turkce_kucuk(s: &str) -> String {
    let mut cikti = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            'İ' => cikti.push('i'),
            'I' => cikti.push('ı'),
            _ => cikti.extend(c.to_lowercase()),
        }
    }
    cikti
}

/// Yalnız eşleştirme için: Türkçe küçük harfe çevirip `ı`yı `i`ye katlar.
/// Böylece I, ı, İ, i aramada tek harf sayılır ("ink" Inkscape'i, "tini" Tını'yı bulur).
/// Gösterim, sıralama ve baş harf Türkçe kurallarla kalır.
pub(crate) fn arama_bicimi(s: &str) -> String {
    turkce_kucuk(s).replace('ı', "i")
}

const ALFABE: &str = "abcçdefgğhıijklmnoöpqrsştuüvwxyz";

/// Tablodaki harfler alfabe sırasıyla; tablo dışındakiler kod noktasıyla sona.
fn sira_degeri(c: char) -> u32 {
    match ALFABE.chars().position(|a| a == c) {
        Some(i) => i as u32,
        None => 1000 + c as u32,
    }
}

/// Türkçe alfabetik karşılaştırma; büyük/küçük harf sırayı değiştirmez.
/// Eşit çıkanlar (yalnız harf boyu farkı) kararlılık için özgün metne göre sıralanır.
pub fn turkce_karsilastir(a: &str, b: &str) -> Ordering {
    let ka = turkce_kucuk(a);
    let kb = turkce_kucuk(b);
    ka.chars()
        .map(sira_degeri)
        .cmp(kb.chars().map(sira_degeri))
        .then_with(|| a.cmp(b))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kucuk_harf() {
        assert_eq!(turkce_kucuk("İSTANBUL"), "istanbul");
        assert_eq!(turkce_kucuk("IRMAK"), "ırmak");
        assert_eq!(turkce_kucuk("Şal ÇAY"), "şal çay");
    }

    #[test]
    fn arama_biciminde_i_harfleri_tek() {
        assert_eq!(arama_bicimi("Inkscape"), "inkscape");
        assert_eq!(arama_bicimi("Tını"), "tini");
        assert_eq!(arama_bicimi("İzmir IRMAK ılık"), "izmir irmak ilik");
    }

    #[test]
    fn alfabetik_sira() {
        let mut l = ["Zil", "Çay", "Ilık", "İnce", "Cam", "Şal", "Öykü", "Ses"];
        l.sort_by(|a, b| turkce_karsilastir(a, b));
        assert_eq!(
            l,
            ["Cam", "Çay", "Ilık", "İnce", "Öykü", "Ses", "Şal", "Zil"]
        );
    }

    #[test]
    fn buyuk_kucuk_harf_yan_yana() {
        let mut l = ["Raf", "Sergi", "raf", "Ayar"];
        l.sort_by(|a, b| turkce_karsilastir(a, b));
        assert_eq!(l, ["Ayar", "Raf", "raf", "Sergi"]);
    }

    #[test]
    fn latin_harfler_dogal_siralanir() {
        let mut l = [
            "Zil",
            "Wireshark",
            "Qt Creator",
            "Xterm",
            "Vim",
            "Raf",
            "Yazı",
        ];
        l.sort_by(|a, b| turkce_karsilastir(a, b));
        assert_eq!(
            l,
            [
                "Qt Creator",
                "Raf",
                "Vim",
                "Wireshark",
                "Xterm",
                "Yazı",
                "Zil"
            ]
        );
    }

    #[test]
    fn tablo_disi_harfler_sona() {
        assert_eq!(turkce_karsilastir("zil", "1wiki"), Ordering::Less);
        assert_eq!(turkce_karsilastir("a", "ab"), Ordering::Less);
    }
}
