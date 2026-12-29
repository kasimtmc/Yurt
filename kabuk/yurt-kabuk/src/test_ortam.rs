//! Ortam değişkeni değiştiren testlerin ortak kilidi (cargo testleri paralel koşar).

use std::sync::{Mutex, MutexGuard};

static ORTAM_KILIDI: Mutex<()> = Mutex::new(());

/// Ortam değişkenine dokunan her test, işi bitene kadar bu kilidi tutar.
pub(crate) fn kilitle() -> MutexGuard<'static, ()> {
    ORTAM_KILIDI.lock().unwrap_or_else(|e| e.into_inner())
}

/// Yalnızca `kilitle()` korumasının altında çağrılmalıdır.
pub(crate) fn ayarla(ad: &str, deger: Option<&str>) {
    // SAFETY: bu değişkenleri yalnızca `ORTAM_KILIDI` altındaki testler değiştirir.
    unsafe {
        match deger {
            Some(d) => std::env::set_var(ad, d),
            None => std::env::remove_var(ad),
        }
    }
}
