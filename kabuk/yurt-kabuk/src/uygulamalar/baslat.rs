//! `Exec` satırını ayırma ve uygulamayı başlatma.

use super::Uygulama;
use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

/// Tek başına bir argüman olarak ya da argümanın içinde atılan alan kodları.
const ALAN_KODLARI: &str = "fFuUdDnNickvm";

/// `Exec` değerini argv'ye böler (tırnaklar, `\` kaçışları, `%%`), alan kodlarını atar.
/// Kapanmamış tırnak ya da boş sonuç için `None`.
pub fn exec_ayir(exec: &str) -> Option<Vec<String>> {
    // 1) Tırnaklara göre sözcüklere böl. Her sözcüğün yanında "tırnaklı mıydı" bilgisi gerekmez:
    //    alan kodu tek başına olsa da tırnaklı olsa da düşer.
    let mut sozcukler: Vec<String> = Vec::new();
    let mut gecerli = String::new();
    let mut sozcukte = false;
    let mut tirnakta = false;
    let mut karakterler = exec.chars();
    while let Some(c) = karakterler.next() {
        if tirnakta {
            match c {
                '"' => tirnakta = false,
                '\\' => match karakterler.next() {
                    Some(k @ ('"' | '`' | '$' | '\\')) => gecerli.push(k),
                    Some(k) => {
                        gecerli.push('\\');
                        gecerli.push(k);
                    }
                    None => return None,
                },
                _ => gecerli.push(c),
            }
        } else if c == '"' {
            tirnakta = true;
            sozcukte = true;
        } else if c.is_whitespace() {
            if sozcukte {
                sozcukler.push(std::mem::take(&mut gecerli));
                sozcukte = false;
            }
        } else {
            gecerli.push(c);
            sozcukte = true;
        }
    }
    if tirnakta {
        return None;
    }
    if sozcukte {
        sozcukler.push(gecerli);
    }

    // 2) Alan kodlarını işle: `%%` -> `%`, öteki kodlar atılır; yalnız koddan ibaret argüman düşer.
    let mut argv = Vec::new();
    for s in sozcukler {
        let mut cikti = String::new();
        let mut kod_atildi = false;
        let mut it = s.chars();
        while let Some(c) = it.next() {
            if c != '%' {
                cikti.push(c);
                continue;
            }
            match it.next() {
                Some('%') => cikti.push('%'),
                Some(k) if ALAN_KODLARI.contains(k) => kod_atildi = true,
                Some(k) => {
                    cikti.push('%');
                    cikti.push(k);
                }
                None => cikti.push('%'),
            }
        }
        if cikti.is_empty() && kod_atildi {
            continue;
        }
        argv.push(cikti);
    }
    if argv.is_empty() { None } else { Some(argv) }
}

/// Uygulamayı kabuksuz, kendi süreç grubunda ve bağımsız başlatır. Hata günlüğe de yazılır.
/// Girdi boştur; çıktı ve hata akışları başlatanınkini kullanır (uyarıları günlüğe düşer).
pub fn baslat(uygulama: &Uygulama) -> io::Result<()> {
    let Some((program, argumanlar)) = uygulama.komut.split_first() else {
        let hata = io::Error::new(io::ErrorKind::InvalidInput, "boş komut");
        eprintln!("yurt-kabuk: {} başlatılamadı: {hata}", uygulama.kimlik);
        return Err(hata);
    };
    let sonuc = Command::new(program)
        .args(argumanlar)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn();
    match sonuc {
        Ok(mut cocuk) => {
            // Zombi kalmasın: çocuğu ayrı bir iş parçacığı bekleyip toplar.
            std::thread::spawn(move || {
                let _ = cocuk.wait();
            });
            Ok(())
        }
        Err(hata) => {
            eprintln!(
                "yurt-kabuk: {} başlatılamadı ({program}): {hata}",
                uygulama.kimlik
            );
            Err(hata)
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn dizi(l: &[&str]) -> Option<Vec<String>> {
        Some(l.iter().map(|s| s.to_string()).collect())
    }

    #[test]
    fn alan_kodu_atilir() {
        assert_eq!(exec_ayir("raf %U"), dizi(&["raf"]));
    }

    #[test]
    fn tirnakli_yol_ve_tirnakli_alan_kodu() {
        assert_eq!(
            exec_ayir("\"/opt/a b/prog\" --x \"%u\""),
            dizi(&["/opt/a b/prog", "--x"])
        );
    }

    #[test]
    fn yuzde_yuzde() {
        assert_eq!(
            exec_ayir("prog --oran=100%%"),
            dizi(&["prog", "--oran=100%"])
        );
    }

    #[test]
    fn butun_alan_kodlari() {
        assert_eq!(
            exec_ayir("prog %f %F %i %c %k %d %D %n %N %v %m"),
            dizi(&["prog"])
        );
    }

    #[test]
    fn argumanin_icindeki_kod_atilir() {
        assert_eq!(exec_ayir("prog --dosya=%f"), dizi(&["prog", "--dosya="]));
    }

    #[test]
    fn kapanmamis_tirnak_ve_bos() {
        assert_eq!(exec_ayir("\"kapanmamış"), None);
        assert_eq!(exec_ayir(""), None);
        assert_eq!(exec_ayir("   "), None);
        assert_eq!(exec_ayir("%U"), None);
    }

    #[test]
    fn tirnak_icinde_kacis() {
        assert_eq!(
            exec_ayir(r#"prog "a \"b\" c""#),
            dizi(&["prog", "a \"b\" c"])
        );
    }

    fn uyg(komut: &[&str]) -> Uygulama {
        Uygulama {
            kimlik: "t".into(),
            ad: "T".into(),
            genel_ad: None,
            anahtar_sozcukler: vec![],
            komut: komut.iter().map(|s| s.to_string()).collect(),
            simge: None,
            pencere_sinifi: None,
            ad_duz: None,
            genel_ad_duz: None,
            anahtar_duz: vec![],
        }
    }

    #[test]
    fn olmayan_program_hata_dondurur() {
        assert!(baslat(&uyg(&["/yok/boyle/bir/program"])).is_err());
        assert!(baslat(&uyg(&[])).is_err());
    }

    #[test]
    fn program_bagimsiz_baslar() {
        assert!(baslat(&uyg(&["true"])).is_ok());
    }
}
