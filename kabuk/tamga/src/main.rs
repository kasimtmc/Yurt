//! Tamga: Yurt'un üst paneli, ekranın üst kenarında yüzen bir cam şerit.
//!
//! ```text
//! cargo run -p tamga
//! env -u WAYLAND_DISPLAY -u DISPLAY YURT_ORNEK_PENCERELER=1 KOMPOZ_HEADLESS=1 \
//!     KOMPOZ_SCRIPT="wait 30; shot tamga.png; quit" cargo run -p tamga     (ekransız, örnek pencerelerle)
//! ```

use kompoz::prelude::*;
use std::process::ExitCode;
use tamga::{Kaynak, Serit};
use yurt_kabuk::gorunum::{TAMGA_KENAR_DP, TAMGA_KOSE_DP, TAMGA_YUKSEKLIK_DP};

fn main() -> ExitCode {
    // (Yula'nın durum soketi `kaynak.dinleyici`'de; program bitene dek açık kalır)
    let kaynak = Kaynak::ac();
    let (haberler, komutlar) = (kaynak.haberler.clone(), kaynak.komutlar.clone());
    let cikis =
        App::new("Tamga")
            .id("org.yurt.Tamga")
            .application(move |app: &ApplicationScope| {
                let kapat = app.clone();
                let (haberler, komutlar) = (haberler.clone(), komutlar.clone());
                kompozable_block!({
                    Window(
                        on_close_request = move || kapat.exit_application(),
                        title = "Tamga".to_string(),
                        undecorated = true,
                        transparent = true,
                        resizable = false,
                        corner_radius = TAMGA_KOSE_DP.dp(),
                        backdrop = WindowBackdrop::Blur,
                        // (genişliği `Top` bağı verir: compositor şeridi ekran eksi iki yandaki kenar
                        // kadar gerer; 1280 dp yalnız katmansız düz pencerede)
                        layer = Some(named_args!(WindowLayer(
                            anchor = LayerAnchor::Top,
                            level = LayerLevel::Top,
                            keyboard = LayerKeyboard::None,
                            reserve_space = true,
                            margin = TAMGA_KENAR_DP.dp()
                        ))),
                        state = remember_window_state(
                            size = DpSize(1280.dp(), TAMGA_YUKSEKLIK_DP.dp()),
                        ),
                        content =
                            move |_: &FrameWindowScope| Serit(haberler.clone(), komutlar.clone()),
                    );
                });
            });
    drop(kaynak);
    cikis
}
