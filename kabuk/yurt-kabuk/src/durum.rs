//! Yula'nın Tamga'ya "açığım / kapalıyım" dediği Unix soketi kanalı.
//!
//! Yula her değişiklikte bir satır yazar: `acik\n` ya da `kapali\n`. Bağlantı
//! koparsa (Yula çöktü) Tamga `Kapali` yayar.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::Shutdown;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YulaDurumu {
    Acik,
    Kapali,
}

/// `$XDG_RUNTIME_DIR/yurt/tamga.sock`; çalışma klasörü tanımsızsa `/tmp/yurt-$UID/tamga.sock`.
pub fn soket_yolu() -> PathBuf {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(d) if !d.is_empty() => PathBuf::from(d).join("yurt").join("tamga.sock"),
        // Kullanıcıya özel yedek; klasörü `dinle` 0700 kurar ve sahibini denetler.
        _ => {
            let kim = kullanici_kimligi()
                .map(|u| u.to_string())
                .unwrap_or_else(|| "bilinmiyor".into());
            std::env::temp_dir()
                .join(format!("yurt-{kim}"))
                .join("tamga.sock")
        }
    }
}

/// Bu sürecin kullanıcı kimliği (`/proc/self`'in sahibi; libc'siz).
fn kullanici_kimligi() -> Option<u32> {
    std::fs::metadata("/proc/self").ok().map(|m| m.uid())
}

fn reddet(neden: String) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::PermissionDenied, neden)
}

/// Soketin klasörünü hazırlar: yoksa 0700 kurar; varsa gerçek bir klasör (bağ değil) olmalı ve
/// bize ait olmalıdır, öteki kullanıcılara açıksa 0700'e çekilir. Uymazsa hata (kanal açılmaz).
fn klasoru_hazirla(klasor: &Path) -> std::io::Result<()> {
    let kim = kullanici_kimligi().ok_or_else(|| reddet("kullanıcı kimliği okunamadı".into()))?;
    if let Err(e) = std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(klasor)
        && e.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(e);
    }
    let bilgi = std::fs::symlink_metadata(klasor)?;
    if bilgi.file_type().is_symlink() {
        return Err(reddet(format!("{} bir bağ; kullanılmaz", klasor.display())));
    }
    if !bilgi.is_dir() {
        return Err(reddet(format!("{} bir klasör değil", klasor.display())));
    }
    if bilgi.uid() != kim {
        return Err(reddet(format!(
            "{} başka bir kullanıcının (uid {})",
            klasor.display(),
            bilgi.uid()
        )));
    }
    if bilgi.mode() & 0o077 != 0 {
        std::fs::set_permissions(klasor, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Yoldaki dosyanın kimliği (aygıt, düğüm); yalnız soketse.
fn soket_kimligi(yol: &Path) -> Option<(u64, u64)> {
    let b = std::fs::symlink_metadata(yol).ok()?;
    b.file_type().is_socket().then(|| (b.dev(), b.ino()))
}

/// Açık bağlantılar; dinleyici düşünce kapatılır ki okuyucular bitsin.
type Baglantilar = Arc<Mutex<HashMap<u64, UnixStream>>>;

/// Tamga tarafı: soketi dinler. Düşürülünce dinlemeyi ve bağlantıları bırakır, kendi soket
/// dosyasını siler (yerine başkası konduysa dokunmaz).
pub struct DurumDinleyici {
    dur: Arc<AtomicBool>,
    yol: PathBuf,
    kimlik: Option<(u64, u64)>,
    baglantilar: Baglantilar,
}

impl DurumDinleyici {
    pub fn dinle(yol: &Path) -> std::io::Result<(DurumDinleyici, Receiver<YulaDurumu>)> {
        if let Some(ust) = yol.parent() {
            klasoru_hazirla(ust)?;
        }
        let dinleyici = match UnixListener::bind(yol) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                if UnixStream::connect(yol).is_ok() {
                    return Err(e); // başka bir Tamga dinliyor
                }
                // Yalnız eski bir soket dosyası silinir; başka bir şeyse dokunulmaz.
                if soket_kimligi(yol).is_none() {
                    return Err(e);
                }
                std::fs::remove_file(yol)?;
                UnixListener::bind(yol)?
            }
            Err(e) => return Err(e),
        };
        let kimlik = soket_kimligi(yol);
        let (gonder, al) = mpsc::channel();
        let dur = Arc::new(AtomicBool::new(false));
        let baglantilar: Baglantilar = Arc::default();
        let dur2 = dur.clone();
        let baglantilar2 = baglantilar.clone();
        std::thread::spawn(move || {
            // Bloklu bekler; `Drop` durdurma bayrağını kurup bir kez bağlanarak uyandırır.
            for (no, akim) in (0_u64..).zip(dinleyici.incoming()) {
                if dur2.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(akim) = akim else { break };
                if let Ok(kopya) = akim.try_clone() {
                    baglantilar2.lock().unwrap().insert(no, kopya);
                }
                let g = gonder.clone();
                let d = dur2.clone();
                let b = baglantilar2.clone();
                std::thread::spawn(move || {
                    baglantiyi_oku(akim, g, &d);
                    b.lock().unwrap().remove(&no);
                });
            }
        });
        Ok((
            DurumDinleyici {
                dur,
                yol: yol.to_path_buf(),
                kimlik,
                baglantilar,
            },
            al,
        ))
    }
}

impl Drop for DurumDinleyici {
    fn drop(&mut self) {
        self.dur.store(true, Ordering::SeqCst);
        // Bekleyen accept'i uyandır.
        let _ = UnixStream::connect(&self.yol);
        // Açık bağlantıları kapat: okuyucular EOF görüp biter.
        for (_, akim) in self.baglantilar.lock().unwrap().drain() {
            let _ = akim.shutdown(Shutdown::Both);
        }
        if self.kimlik.is_some() && soket_kimligi(&self.yol) == self.kimlik {
            let _ = std::fs::remove_file(&self.yol);
        }
    }
}

fn baglantiyi_oku(akim: UnixStream, gonder: Sender<YulaDurumu>, dur: &AtomicBool) {
    let mut okuyucu = BufReader::new(akim);
    let mut satir = String::new();
    // Bu bağlantının bildirdiği son durum; hiçbir şey bildirmeyen bağlantı (yoklama) Kapali yaymaz.
    let mut son: Option<YulaDurumu> = None;
    // Zaman aşımı yok: bağlantı kapanınca (EOF) ya da dinleyici kapatınca biter.
    loop {
        match okuyucu.read_line(&mut satir) {
            Ok(0) | Err(_) => break,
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
        }
    }
    // Bağlantı koptu: Yula açıkken gittiyse artık yok (dinleyici kendisi kapattıysa yayılmaz).
    if son == Some(YulaDurumu::Acik) && !dur.load(Ordering::SeqCst) {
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

    #[test]
    fn yedek_yol_kullaniciya_ozel() {
        use crate::test_ortam::{ayarla, kilitle};
        use std::os::unix::fs::MetadataExt;
        let _k = kilitle();
        ayarla("XDG_RUNTIME_DIR", None);
        let kim = std::fs::metadata("/proc/self").unwrap().uid();
        assert_eq!(
            soket_yolu(),
            std::env::temp_dir()
                .join(format!("yurt-{kim}"))
                .join("tamga.sock")
        );
    }

    fn kip(yol: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(yol).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn klasor_0700_kurulur() {
        let g = Gecici::yeni("kip");
        let soket = g.0.join("alt").join("tamga.sock");
        let (_d, _al) = DurumDinleyici::dinle(&soket).unwrap();
        assert_eq!(kip(&g.0.join("alt")), 0o700);
    }

    #[test]
    fn acik_klasor_0700e_cekilir() {
        use std::os::unix::fs::PermissionsExt;
        let g = Gecici::yeni("acik");
        std::fs::set_permissions(&g.0, std::fs::Permissions::from_mode(0o755)).unwrap();
        let (_d, _al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        assert_eq!(kip(&g.0), 0o700);
    }

    #[test]
    fn bag_klasor_reddedilir() {
        let g = Gecici::yeni("bag");
        let hedef = g.0.join("hedef");
        std::fs::create_dir(&hedef).unwrap();
        let bag = g.0.join("bag");
        std::os::unix::fs::symlink(&hedef, &bag).unwrap();
        assert!(DurumDinleyici::dinle(&bag.join("tamga.sock")).is_err());
        assert!(!hedef.join("tamga.sock").exists());
    }

    #[test]
    fn klasor_olmayan_reddedilir() {
        let g = Gecici::yeni("dosya");
        let dosya = g.0.join("dosya");
        std::fs::write(&dosya, b"").unwrap();
        assert!(DurumDinleyici::dinle(&dosya.join("tamga.sock")).is_err());
    }

    #[test]
    fn baskasinin_klasoru_reddedilir() {
        use std::os::unix::fs::MetadataExt;
        if std::fs::metadata("/proc/self").unwrap().uid() == 0 {
            return; // kök kullanıcıyla anlamsız
        }
        // `/` köke ait: soket oraya kurulmamalı.
        let sonuc = DurumDinleyici::dinle(Path::new("/tamga-yurt-deneme.sock"));
        assert_eq!(
            sonuc.err().map(|e| e.kind()),
            Some(std::io::ErrorKind::PermissionDenied)
        );
    }

    #[test]
    fn soket_olmayan_eski_dosya_silinmez() {
        let g = Gecici::yeni("duz");
        std::fs::write(g.soket(), b"veri").unwrap();
        assert!(DurumDinleyici::dinle(&g.soket()).is_err());
        assert_eq!(std::fs::read(g.soket()).unwrap(), b"veri");
    }

    #[test]
    fn dusunce_yerine_konan_soket_silinmez() {
        let g = Gecici::yeni("yerine");
        let (d, _al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        std::fs::remove_file(g.soket()).unwrap();
        let _baska = UnixListener::bind(g.soket()).unwrap();
        drop(d);
        assert!(g.soket().exists());
    }

    #[test]
    fn dusunce_kendi_soketini_siler() {
        let g = Gecici::yeni("siler");
        let (d, _al) = DurumDinleyici::dinle(&g.soket()).unwrap();
        drop(d);
        assert!(!g.soket().exists());
    }
}
