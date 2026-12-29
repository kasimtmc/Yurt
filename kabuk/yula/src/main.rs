//! Yula: Yurt'un başlatıcısı. `yula` komutu çalışan Yula'yı açar ya da kapatır; çalışan yoksa
//! başlatır ve görünür açar.
//!
//! ```text
//! cargo run -p yula
//! env -u WAYLAND_DISPLAY -u DISPLAY KOMPOZ_HEADLESS=1 \
//!     KOMPOZ_SCRIPT="wait 30; @Yula: shot yula.png; quit" cargo run -p yula     (ekransız)
//! ```

use kompoz::prelude::*;
use kompoz::single_instance::{Claim, claim};
use std::process::ExitCode;
use yula::{KIMLIK, Yula};

fn main() -> ExitCode {
    // İlk iş tek kopya: Yula çalışıyorsa ona aç/kapa iletilir ve KompozR hiç kurulmadan çıkılır.
    // (`App::single_instance` kullanılmaz: aynı adı ikinci kez talep ederdi.)
    let bu = SecondInstance {
        args: std::env::args().collect(),
        cwd: std::env::current_dir()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default(),
        activation_token: ["XDG_ACTIVATION_TOKEN", "DESKTOP_STARTUP_ID"]
            .iter()
            .find_map(|ad| std::env::var(ad).ok().filter(|v| !v.trim().is_empty())),
    };
    if claim(KIMLIK, &bu) == Claim::HandedOver {
        return ExitCode::SUCCESS;
    }
    App::new("Yula")
        .id(KIMLIK)
        .application(move |_: &ApplicationScope| {
            kompozable_block!({
                Yula();
            });
        })
}
