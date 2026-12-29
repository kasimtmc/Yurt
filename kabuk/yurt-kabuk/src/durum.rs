//! Yula'nın Tamga'ya "açığım / kapalıyım" dediği Unix soketi kanalı.
//!
//! Yula her değişiklikte bir satır yazar: `acik\n` ya da `kapali\n`. Bağlantı
//! koparsa (Yula çöktü) Tamga `Kapali` yayar.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YulaDurumu {
    Acik,
    Kapali,
}

/// `$XDG_RUNTIME_DIR/yurt/tamga.sock`.
pub fn soket_yolu() -> PathBuf {
    let taban = match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(d) if !d.is_empty() => PathBuf::from(d),
        // Çalışma klasörü tanımsızsa kullanıcıya özel yedek.
        _ => std::env::temp_dir(),
    };
    taban.join("yurt").join("tamga.sock")
}

/// Tamga tarafı: soketi dinler. Düşürülünce dinlemeyi bırakır ve dosyayı siler.
pub struct DurumDinleyici {
    dur: Arc<AtomicBool>,
    yol: PathBuf,
}

impl DurumDinleyici {
    pub fn dinle(yol: &Path) -> std::io::Result<(DurumDinleyici, Receiver<YulaDurumu>)> {
        if let Some(ust) = yol.parent() {
            std::fs::create_dir_all(ust)?;
        }
        let dinleyici = match UnixListener::bind(yol) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                if UnixStream::connect(yol).is_ok() {
                    return Err(e); // başka bir Tamga dinliyor
                }
                std::fs::remove_file(yol)?;
                UnixListener::bind(yol)?
            }
            Err(e) => return Err(e),
        };
        dinleyici.set_nonblocking(true)?;
        let (gonder, al) = mpsc::channel();
        let dur = Arc::new(AtomicBool::new(false));
        let dur2 = dur.clone();
        std::thread::spawn(move || {
            while !dur2.load(Ordering::Relaxed) {
                match dinleyici.accept() {
                    Ok((akim, _)) => {
                        let g = gonder.clone();
                        let d = dur2.clone();
                        std::thread::spawn(move || baglantiyi_oku(akim, g, d));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => break,
                }
            }
        });
        Ok((
            DurumDinleyici {
                dur,
                yol: yol.to_path_buf(),
            },
            al,
        ))
    }
}

impl Drop for DurumDinleyici {
    fn drop(&mut self) {
        self.dur.store(true, Ordering::Relaxed);
        let _ = std::fs::remove_file(&self.yol);
    }
}

fn baglantiyi_oku(akim: UnixStream, gonder: Sender<YulaDurumu>, dur: Arc<AtomicBool>) {
    let _ = akim.set_nonblocking(false);
    // Dinleyici düşünce bağlantı da bırakılsın diye okuma zaman aşımlıdır.
    let _ = akim.set_read_timeout(Some(Duration::from_millis(100)));
    let mut okuyucu = BufReader::new(akim);
    let mut satir = String::new();
    // Bu bağlantının bildirdiği son durum; hiçbir şey bildirmeyen bağlantı (yoklama) Kapali yaymaz.
    let mut son: Option<YulaDurumu> = None;
    loop {
        match okuyucu.read_line(&mut satir) {
            Ok(0) => break,
            Ok(_) => {
                if satir.ends_with('\n') {
                    let durum = match satir.trim() {
                        "acik" => Some(YulaDurumu::Acik),
                        "kapali" => Some(YulaDurumu::Kapali),
                        _ => None,
                    };
                    satir.clear();
                    if durum.is_some() {
                        son = durum;
                    }
                    if let Some(d) = durum
                        && gonder.send(d).is_err()
                    {
                        return;
                    }
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                if dur.load(Ordering::Relaxed) {
                    return;
                }
            }
            Err(_) => break,
        }
    }
    // Bağlantı koptu: Yula açıkken gittiyse artık yok.
    if son == Some(YulaDurumu::Acik) {
        let _ = gonder.send(YulaDurumu::Kapali);
    }
}

/// Yula tarafı: durumu bildirir; Tamga yoksa sessizce devam eder.
pub struct DurumYayini {
    yol: PathBuf,
    akim: Option<UnixStream>,
}

impl DurumYayini {
    pub fn yeni(yol: PathBuf) -> DurumYayini {
        DurumYayini { yol, akim: None }
    }

    /// Bağlıyken durumu yazar; bağlı değilse bağlanmayı dener (bağlanınca o anki durum yazılır).
    pub fn bildir(&mut self, durum: YulaDurumu) {
        let satir: &[u8] = match durum {
            YulaDurumu::Acik => b"acik\n",
            YulaDurumu::Kapali => b"kapali\n",
        };
        if let Some(akim) = self.akim.as_mut() {
            if akim.write_all(satir).is_ok() {
                return;
            }
            self.akim = None;
        }
        // Yeni bağlantı: yazılan ilk satır o anki durumdur.
        if let Ok(mut akim) = UnixStream::connect(&self.yol) {
            let _ = akim.set_write_timeout(Some(Duration::from_millis(500)));
            if akim.write_all(satir).is_ok() {
                self.akim = Some(akim);
            }
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const BEKLE: Duration = Duration::from_secs(1);

    struct Gecici(PathBuf);
    impl Gecici {
        fn yeni(ad: &str) -> Gecici {
            let k = std::env::temp_dir().join(format!("yurt-durum-{}-{ad}", std::process::id()));
            let _ = std::fs::remove_dir_all(&k);
            std::fs::create_dir_all(&k).unwrap();
            Gecici(k)
        }
        fn soket(&self) -> PathBuf {
            self.0.join("tamga.sock")
        }
    }
    impl Drop for Gecici {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn yayin_dinleyiciye_ulasir() {
        let g = Gecici::yeni("ulasir");
        let (_d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        y.bildir(YulaDurumu::Kapali);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Kapali));
    }

    #[test]
    fn baglanan_once_su_anki_durumu_yazar() {
        let g = Gecici::yeni("once");
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Kapali); // Tamga yok, sessiz
        let (_d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        y.bildir(YulaDurumu::Acik); // yeniden bağlanır, ilk satır o anki durum
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
        assert!(al.recv_timeout(Duration::from_millis(100)).is_err());
    }

    #[test]
    fn yula_kopunca_kapali_gelir() {
        let g = Gecici::yeni("kopunca");
        let (_d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
        drop(y);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Kapali));
    }

    #[test]
    fn yoklama_baglantisi_kapali_yaymaz() {
        let g = Gecici::yeni("yoklama");
        let (_d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
        // İkinci bir Tamga'nın yoklaması: bağlan ve hemen kapat.
        drop(UnixStream::connect(g.soket()).unwrap());
        assert!(al.recv_timeout(Duration::from_millis(300)).is_err());
        // Gerçek Yula yine de düşerse Kapali gelir.
        drop(y);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Kapali));
    }

    #[test]
    fn tamga_yokken_bildir_panik_yapmaz() {
        let g = Gecici::yeni("yok");
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        y.bildir(YulaDurumu::Kapali);
    }

    #[test]
    fn eski_soket_dosyasi_temizlenir() {
        let g = Gecici::yeni("eski");
        // Dinleyicisi olmayan eski soket dosyası bırak.
        drop(UnixListener::bind(g.soket()).unwrap());
        assert!(g.soket().exists());
        let (_d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
    }

    #[test]
    fn tamga_sonradan_gelince_yeniden_baglanir() {
        let g = Gecici::yeni("sonradan");
        let mut y = DurumYayini::yeni(g.soket());
        y.bildir(YulaDurumu::Acik);
        let (d, al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        y.bildir(YulaDurumu::Acik);
        assert_eq!(al.recv_timeout(BEKLE), Ok(YulaDurumu::Acik));
        // Tamga yeniden başlar: yayın kopukluğu fark edip yeniden bağlanır.
        drop(d);
        let (_d2, al2) = DurumDinleyici::dinle(&g.soket()).unwrap();
        for _ in 0..3 {
            y.bildir(YulaDurumu::Kapali);
            if al2.recv_timeout(Duration::from_millis(300)) == Ok(YulaDurumu::Kapali) {
                return;
            }
        }
        panic!("yeniden bağlanılamadı");
    }

    #[test]
    fn soket_yolu_ortamdan() {
        use crate::test_ortam::{ayarla, kilitle};
        let _k = kilitle();
        ayarla("XDG_RUNTIME_DIR", Some("/run/user/9"));
        assert_eq!(soket_yolu(), PathBuf::from("/run/user/9/yurt/tamga.sock"));
    }
}
