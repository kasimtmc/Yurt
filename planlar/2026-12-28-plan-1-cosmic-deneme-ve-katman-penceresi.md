# Plan 1: cosmic-comp denemesi ve KompozR'da katman penceresi

> **Ajanlar için:** Görev görev uygulamak için superpowers:subagent-driven-development ya da
> superpowers:executing-plans kullanın. Adımlar onay kutusuyla (`- [ ]`) izlenir.

**Amaç:** cosmic-comp'un Yurt'un ihtiyaçlarını karşıladığını doğrulamak ve KompozR'a, Tamga'nın ve Yula'nın
üstüne kurulacağı herkese açık bir **katman penceresi** API'si (`Window(layer = WindowLayer(…))`) eklemek.

**Mimari:** `kompoz-ui`'de yeni bir adlı tür (`WindowLayer`) ve `Window`'un yeni `layer` parametresi bulunur. Bu
parametre `WindowProperties` ve `WindowSpec` üzerinden platformlara iner. Wayland'de wlr-layer-shell yüzeyi olarak
açılır (bugünkü `make_layer_surface` genelleştirilir). X11'de dock penceresi ve strut, Windows'ta AppBar, macOS'ta
pencere düzeyi kullanılır. layer-shell'i olmayan compositor'da pencere düz, çerçevesiz bir pencere olarak açılır.

**Teknoloji:** Rust, KompozR (stage20 dalı), Wayland (wlr-layer-shell v1–v5), X11 EWMH, Win32 `SHAppBarMessage`,
AppKit, cosmic-comp 1.12 (CachyOS `cosmic` deposu).

**Tasarım belgesi:** `Tasarım/sistem/2026-12-28-ilk-iso-tasarimi.md` (§5 kısıtlar, §7 Tamga ve Yula, §8 sıra).

## Genel kısıtlar

- KompozR deposunda `CLAUDE.md` ve `HANDOFF.md`'deki kurallar bağlayıcıdır:
  - Commit mesajları İngilizcedir ve **Claude ya da Anthropic adı, `Co-Authored-By` satırı içermez**.
  - Dosyalar adıyla stage edilir. `.claude/` ve `CLAUDE.md` commit'lenmez.
  - cargo `-j3` ile, `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only --offline` ayarlarıyla çalışır.
  - İndirme ya da kurulum kullanıcının açık onayı olmadan yapılmaz. Bu cosmic-comp paketi için de geçerli.
  - stage20 dalına gönderme serbesttir. main'e ve etikete yalnızca Kasım'ın onayıyla gönderilir.
  - Kapsam daraltılmaz. API dört masaüstü platformunda da tanımlı bir davranışa sahip olmalıdır.
- KompozR'da iş `stage20`'den açılan `s20-layer-window` dalında, kendi çalışma ağacında yapılır.
- İki yazım tek API: Rust'taki `WindowLayer(…)` ile Kotlin'deki `WindowLayer(…)` aynı adlı türdür
  (`#[kompoz_runtime::named(type)]`).
- Herkese açık yapılara (`WindowSpec`, `WindowProperties`) alan eklemek bir API kırılmasıdır.
  `xtask/api-breaks.txt`'e yazılır.
- Yurt deposunda Kasım istemeden commit yapılmaz.
- (KompozR lideri, 28.12.2026) Bu iş 20. aşamaya girmiyor, sonraki aşamaya gidiyor. Dal, stage20 main'e alınınca
  origin/main'in üstüne rebase edilir ve api-breaks satırları yeniden kontrol edilir. main'e birleştirmeyi KompozR
  lideri yapar. Windows PC ve telefonda denemeyi yalnızca lider yapar; ne çalıştırılacağı ona yazılır.
- (KompozR lideri) Her görevin sonunda şunlar çalıştırılır: `cargo fmt`, `cargo clippy -D warnings`, ilgili
  testler, `cargo xtask` --check takımı (docs, kotlin-index, catalog, components-list, features, affected,
  manifests, versions) ve `cargo xtask api`. Ardından commit ve test sonuçları lidere yazılır.

## Gözden geçirmenin odakları

1. **Yer ayıran panel ve ekran boyutu:** Tamga ekranın üstüne yapışıp 36 dp yer ayırdığında, tam ekran olmayan
   pencereler panelin altına girmemelidir. Ekran çözünürlüğü değişince panel yeni genişliğe uymalıdır (configure
   ile gelen genişlik).
2. **Klavye:** `LayerKeyboard::None` olan bir panel hiçbir zaman klavye odağı almamalıdır. Yula (`OnDemand`)
   tıklanınca klavyeyi almalı, Esc'yi duymalı ve odak başka yere gidince kapanabilmelidir.
3. **layer-shell olmayan compositor (GNOME):** Pencere çökmeden, çerçevesiz düz bir pencere olarak açılmalıdır.
4. **Çıktı kaybolursa:** Panelin ekranı çıkarılınca (`closed` olayı) uygulama çökmemeli, pencere kapatılmış
   sayılmalıdır (bugünkü popup davranışı).
5. **`popup` ile `layer` birlikte verilirse:** `Window` KompozR'ın `require` düzeniyle
   (`assert!(…, "kompoz: …")`) paniğe girer. İkisi birlikte verilemez (KompozR liderinin isteği).

Her birinin testi aşağıda ilgili görevin içinde yer alıyor.

---

### Task 1: cosmic-comp denemesi (bulgu görevi, kod yok)

**Dosyalar:**
- Değişecek: `/mnt/Data/Project Yurt/Tasarım/sistem/2026-12-28-ilk-iso-tasarimi.md` (yeni bölüm: "11. cosmic-comp
  denemesi: bulgular")

- [ ] **Adım 1: Kurulum onayı.** Kasım'a sorulur: `sudo pacman -S cosmic-comp` (CachyOS `cosmic`/`extra` deposu,
  1.12.0). Onay yoksa görev burada durur.
- [ ] **Adım 2: İç içe çalıştırma.** Mevcut KDE oturumunda `cosmic-comp` bir pencere içinde açılır (winit arka ucu).
  Açılan soketin adı günlükten okunur (`WAYLAND_DISPLAY=wayland-N`).
- [ ] **Adım 3: Uygulamaları içinde açma.** Sergi'nin ve Raf'ın mevcut derlemeleri
  (`/mnt/Data/Projects/Gallery/target/…`, `/mnt/Data/Projects/FileManager/target/…`) bu soketle açılır. Yoksa
  `cargo build -j3 --offline` ile derlenir.
- [ ] **Adım 4: Denetim listesi.** Her madde için evet ya da hayır, ekran görüntüsü ve gerekiyorsa günlük satırı
  kaydedilir:
  - a. `ext_background_effect_manager_v1` duyuruluyor mu (`WAYLAND_DEBUG=1` ile `wl_registry` satırları) ve cam
    zemin gerçekten bulanık mı?
  - b. `zwlr_layer_shell_v1` duyuruluyor mu?
  - c. Pencereler varsayılan olarak serbest mi?
  - d. `xdg-decoration` ile istemci tarafı çerçeve istendiğinde cosmic-comp kendi başlığını çiziyor mu? Odak
    çerçevesini (aktif pencere kenarlığı) hangi ayar kapatıyor (`~/.config/cosmic/com.system76.CosmicComp/v1/`)?
  - e. Raf'ın tepsi açılır penceresi (`popup`) doğru yerde açılıyor mu?
  - f. `ext-foreign-toplevel-list-v1`, `zwlr_foreign_toplevel_manager_v1` ve
    `zcosmic_toplevel_info_v1`/`zcosmic_toplevel_manager_v1` duyuruluyor mu? Tamga'nın açık pencereler listesi
    bunlara göre yazılacak.
- [ ] **Adım 5: Bulguları yazma.** Bulgular tasarım belgesinin 11. bölümüne yazılır. "Yama gerekiyor" denen her
  madde için tek satırlık bir yama notu düşülür (hangi dosya, ne değişecek). Yurt deposunda commit yapılmaz.

**Bitti sayılır:** 4a–4f'nin her birinin cevabı belgede yazılı.

### Task 2: `WindowLayer` türü ve `Window(layer = …)` parametresi (kompoz-ui)

**Dosyalar:**
- Değişecek: `crates/core/kompoz-ui/src/window/application.rs` (`WindowPopup`'ın yanında yeni tür,
  `WindowProperties.layer`, `Window(…, layer, …)`)
- Değişecek: `crates/core/kompoz-ui/src/kotlin_names.rs` (Kotlin adları, gerekiyorsa)
- Test: aynı dosyanın `#[cfg(test)]` modülü

**Arayüzler:**
- Üretir (sonraki görevler bunları kullanır):

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LayerAnchor { #[default] Top, Bottom, Left, Right, TopStart, TopEnd, BottomStart, BottomEnd, Center, Fill }
// Top/Bottom/Left/Right: o kenar boyunca uzanır (kenara dik boyut pencerenin boyutu).
// Köşe olanlar ve Center: pencerenin kendi boyutu. Fill: bütün ekran.

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LayerLevel { Background, Bottom, #[default] Top, Overlay }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum LayerKeyboard { None, #[default] OnDemand, Exclusive }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LayerThickness { Height, Width }

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowLayer {
    pub anchor: LayerAnchor,
    pub level: LayerLevel,
    pub keyboard: LayerKeyboard,
    /// Yalnızca kenar boyunca uzanan bağlarda: pencerenin kalınlığı kadar yer ayırır (öteki pencereler ona girmez).
    pub reserve_space: bool,
    /// Bağlandığı kenarlardan uzaklık.
    pub margin: Dp,
}
// #[non_exhaustive]: yalnızca WindowLayer(…) ile kurulur, böylece ileride alan eklemek API kırmaz.
// Ekran seçimi (screen) yok: KompozR'da ekran kimliği ve ekranları sayan bir API yok, bir noktayla seçmek kırılgan
// (KompozR lideri). Ekran listesi API'siyle birlikte sonra gelir; o zamana kadar ekranı platform seçer.

impl WindowLayer {
    /// Kenara dik kalınlık: Top/Bottom için Some(Height), Left/Right için Some(Width), ötekiler için None (yer
    /// ayıramaz). (kompoz-foundation'ın Orientation'ı kompoz-ui'den görülmez; bu yüzden kendi türü.)
    /// Platformların yardımcısı: #[doc(hidden)] (LayerThickness de).
    pub fn thickness(&self) -> Option<LayerThickness>;
}

#[kompoz_runtime::named(type)]
pub fn WindowLayer(
    #[default(LayerAnchor::Top)] anchor: LayerAnchor,
    #[default(LayerLevel::Top)] level: LayerLevel,
    #[default(LayerKeyboard::OnDemand)] keyboard: LayerKeyboard,
    #[default(false)] reserve_space: bool,
    #[default(Dp(0.0))] margin: Dp,
) -> WindowLayer;
```

- `WindowProperties` alanı: `pub layer: Option<WindowLayer>`.
- `Window(...)`'a `popup`'tan hemen sonra eklenir: `#[default(None)] layer: Option<WindowLayer>`.

- [ ] **Adım 1: Başarısız testleri yazma.**
  - `window_layer_defaults_are_a_top_panel`: `WindowLayer()` için anchor `Top`, level `Top`, keyboard `OnDemand`,
    `reserve_space == false`, `margin == Dp(0.0)`.
  - `a_window_cant_be_both_a_popup_and_a_layer`: `#[should_panic(expected = "kompoz: a Window can't be both a popup and a layer")]`.
  - `only_edge_anchors_have_a_thickness`: `Top` ve `Bottom` için `Some(Height)`, `Left` ve `Right` için
    `Some(Width)`, `TopStart`, `Center` ve `Fill` için `None`.
  - `layer_is_a_window_property`: `layer` değişen iki `WindowProperties` eşit değildir. Bu, pencere yeniden
    açılırken değişikliğin görüldüğünü gösterir.
- [ ] **Adım 2: Testlerin başarısız olduğunu görme.**
  `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo test -j3 --offline -p kompoz-ui window_layer`
  derleme hatasıyla düşmeli (tür yok).
- [ ] **Adım 3: Türleri, adlı türü, `thickness`'i ve parametreyi yazma.** Belge yorumu `WindowPopup`'ınki gibi
  yazılır: her platformun davranışı ve `popup` ile birlikte verilince `layer`'ın yok sayıldığı.
- [ ] **Adım 4: Testlerin geçtiğini görme.** Aynı komutla PASS.
- [ ] **Adım 5: Commit.**
  `git commit -m "kompoz-ui: WindowLayer and Window's layer: a window as a layer of the desktop (panels, launchers, overlays)"`

### Task 3: Platforma iniş ve başsız (headless) platform

**Dosyalar:**
- Değişecek: `crates/core/kompoz-platform/src/app/platform.rs` (`WindowSpec.layer: Option<WindowLayer>`)
- Değişecek: `crates/core/kompoz-platform/src/app/app_core.rs` (`popup`'ın taşındığı her yere `layer`)
- Değişecek: `crates/core/kompoz-platform/src/headless/mod.rs` (açılan pencerenin `layer`'ını kaydeder)
- Değişecek: `xtask/api-breaks.txt` (`WindowSpec` ve `WindowProperties`'e yeni alan)
- Test: `crates/core/kompoz-platform/tests/app_core.rs`

**Arayüzler:**
- Tüketir: Görev 2'deki `WindowLayer`, `WindowProperties.layer`.
- Üretir: `WindowSpec.layer`. (popup ile layer'ın birlikte gelemeyeceğini Görev 2'deki `assert!` sağlar.)

- [ ] **Adım 1: Başarısız testleri yazma** (`tests/app_core.rs`, başsız platformla):
  - `a_layer_window_reaches_the_platform`: `Window(layer = Some(WindowLayer(anchor = LayerAnchor::Bottom, reserve_space = true)))`
    açılınca başsız platformun gördüğü `WindowSpec.layer` aynıdır.
  - `changing_the_layer_reopens_the_window`: `layer` değişince pencere yeniden açılır (`popup` değişince olanla aynı
    yol).
- [ ] **Adım 2: Başarısız olduklarını görme.** `cargo test -j3 --offline -p kompoz-platform --test app_core layer`
- [ ] **Adım 3: Alanı ekleme ve taşıma.** `popup`'ın geçtiği her yere `layer` eklenir.
- [ ] **Adım 4: Geçtiklerini görme.** Aynı komut. Ardından `cargo xtask` içindeki semver denetimi (`api-breaks.txt`
  ile) geçmeli.
- [ ] **Adım 5: Commit.**
  `"kompoz-platform: WindowSpec carries a window's layer"`

### Task 4: Wayland: katman yüzeyi

**Dosyalar:**
- Değişecek: `crates/core/kompoz-platform/src/linux/wayland/window.rs` (`make_layer_surface`,
  `place_layer_surface`, `on_layer_surface`)
- Değişecek: `crates/core/kompoz-platform/src/linux/wayland/mod.rs` (katman penceresinin açılış yolu)
- Test: aynı dosyanın test modülü ve `crates/core/kompoz-platform/tests/layer_windows.rs` (yeni, gerçek ekran
  testi)

**Arayüzler:**
- Tüketir: `WindowSpec.layer`.
- Üretir (saf işlevler, test edilir):

```rust
/// wlr-layer-shell bağ bitleri (TOP=1, BOTTOM=2, LEFT=4, RIGHT=8).
fn layer_anchor_bits(anchor: LayerAnchor) -> u32;
/// Ayrılan yer, yüzey pikseli değil mantıksal nokta: reserve_space ve bir kalınlığı (`thickness`) varsa kalınlık + margin;
/// yoksa 0; Fill için -1 (öteki panellerin yerine de uzanır).
fn layer_exclusive_zone(layer: &WindowLayer, width: i32, height: i32) -> i32;
/// set_size'a gidecek boyut: kenar boyunca uzanan eksen 0 (compositor doldurur).
fn layer_size(layer: &WindowLayer, width: i32, height: i32) -> (u32, u32);
fn layer_level(level: LayerLevel) -> ZwlrLayerShellV1Layer;
/// layer-shell v4'ten önce OnDemand yoksa Exclusive'e döner.
fn layer_keyboard(keyboard: LayerKeyboard, version: u32) -> ZwlrLayerSurfaceV1KeyboardInteractivity;
```

- Ad alanı (`namespace`) `WindowSpec.app_title`'dır. Tamga'nınki `"tamga"` olur.

- [ ] **Adım 1: Saf işlevlerin başarısız testlerini yazma.**
  - `layer_anchors_are_wlr_bits`: `Top` 1|4|8 (=13), `Bottom` 2|4|8 (=14), `Left` 1|2|4 (=7), `Right` 1|2|8 (=11),
    `TopStart` 1|4, `TopEnd` 1|8, `BottomStart` 2|4, `BottomEnd` 2|8, `Center` 0, `Fill` 15.
  - `a_reserving_top_panel_takes_its_height` (odak 1): `Top`, `reserve_space`, 1920×36, margin 0 → 36; margin 4 →
    40; `reserve_space == false` → 0; `Center` ile `reserve_space == true` → 0; `Fill` → -1.
  - `an_edge_layer_leaves_its_length_to_the_compositor`: `Top` 1920×36 → (0, 36); `Left` 48×1080 → (48, 0);
    `Center` 640×480 → (640, 480); `Fill` → (0, 0).
  - `keyboard_none_never_takes_focus` (odak 2): `None` → NONE (her sürümde); `OnDemand` v4 → ON_DEMAND;
    `OnDemand` v3 → EXCLUSIVE; `Exclusive` → EXCLUSIVE.
- [ ] **Adım 2: Başarısız olduklarını görme.** `cargo test -j3 --offline -p kompoz-platform layer_`
- [ ] **Adım 3: İşlevleri yazma ve `make_layer_surface`'i genelleştirme.** `spec.layer` varken bu işlevlerle
  kurulur. Çıktı (ekran) verilmez; compositor seçer. Configure'dan gelen boyut
  pencerenin boyutu olur ve çözünürlük değişince yeniden ölçülür (odak 1). `closed` olayı pencereyi kapatılmış
  sayar (odak 4, bugünkü yol). `zwlr_layer_shell_v1` yoksa pencere `undecorated` düz bir xdg-toplevel olarak açılır
  ve bir kez `log::info!` yazılır (odak 3).
- [ ] **Adım 4: Saf testlerin geçtiğini görme.**
- [ ] **Adım 5: Gerçek ekran testi** (`tests/layer_windows.rs`, `KOMPOZ_DISPLAY_TESTS=1` ve
  `WAYLAND_DISPLAY` varken; yoksa atlanır; `desktop_windows.rs`'teki alt süreç düzeni).
  - `a_top_panel_spans_its_screen`: Alt süreç `Window(layer = WindowLayer(anchor = Top, reserve_space = true), state = 36 dp yüksek)`
    açar ve `LocalWindowInfo.current().container_size().width`'ı (piksel) ekranın piksel genişliğiyle birlikte yazdırır. Test bu genişliğin, yazdırılan ekran genişliğine eşit
    olduğunu bekler.
  - `a_layer_without_layer_shell_opens_plain` (odak 3): `KOMPOZ_WAYLAND_NO_LAYER_SHELL=1` test anahtarıyla
    layer-shell yok sayılır. Pencere açılır, ilk kare çizilir, süreç 0 ile çıkar. (Anahtar yalnızca `cfg(test)` ya
    da test özelliği altında okunur.)
  - Çalıştırma: `KOMPOZ_DISPLAY_TESTS=1 cargo test -j3 --offline -p kompoz-platform --test layer_windows`. KDE
    oturumunda ve Görev 1'deki iç içe cosmic-comp'ta geçmeli.
- [ ] **Adım 6: Commit.**
  `"Wayland: a layer window as a wlr-layer-shell surface (anchored, reserving, at its level, its keyboard as asked); a plain window where there is no layer-shell"`

### Task 5: X11: dock penceresi ve strut

**Dosyalar:**
- Değişecek: `crates/core/kompoz-platform/src/linux/x11/mod.rs`
- Test: `crates/core/kompoz-platform/src/linux/x11/display_tests.rs` ve saf işlevin test modülü

**Arayüzler:**
- Üretir:

```rust
/// _NET_WM_STRUT_PARTIAL'ın 12 değeri (left, right, top, bottom, left_start_y, left_end_y, right_start_y,
/// right_end_y, top_start_x, top_end_x, bottom_start_x, bottom_end_x), kök pencere pikseli; ayırmıyorsa None.
/// monitor: pencerenin açıldığı monitör (ekran seçimi yokken birincil monitör).
fn strut_partial(layer: &WindowLayer, monitor: IntRect, root: IntSize, size: IntSize) -> Option<[u32; 12]>;
/// Pencerenin monitördeki yeri ve boyutu (bağa göre; Fill: monitörün tamamı).
fn layer_geometry(layer: &WindowLayer, monitor: IntRect, size: IntSize) -> IntRect;
```

- Davranış: Kenar bağlarında `_NET_WM_WINDOW_TYPE_DOCK`, ötekilerde `_NET_WM_WINDOW_TYPE_UTILITY` kullanılır.
  `Top` ve `Overlay` düzeyinde `_NET_WM_STATE_ABOVE`, `Background` ve `Bottom` düzeyinde `_NET_WM_STATE_BELOW`
  konur. Her durumda `_NET_WM_STATE_STICKY` ile `SKIP_TASKBAR` ve `SKIP_PAGER` eklenir ve çerçeve yoktur.
  `LayerKeyboard::None` olunca `WM_HINTS.input = False`.

- [ ] **Adım 1: Başarısız test.** `struts_reserve_the_panels_edge`: 1920×1080'lik monitör (0,0), kök 3840×1080,
  `Top` 36 → `[0,0,36,0, 0,0,0,0, 0,1919,0,0]`. Aynı panel ikinci monitörde (1920,0) →
  `top_start_x = 1920`, `top_end_x = 3839`. `Bottom` 40 → `bottom = 40`, `bottom_start_x = 0`,
  `bottom_end_x = 1919`. `reserve_space == false` → `None`. `layer_geometry` için `Top` → (0,0,1920,36),
  `BottomEnd` 300×200 → (1620,880,300,200), `Center` 640×480 → (640,300,640,480).
- [ ] **Adım 2: Başarısız olduğunu görme.**
- [ ] **Adım 3: İşlevleri yazma ve pencere açılışına bağlama.**
- [ ] **Adım 4: Geçtiğini görme.** Ardından `display_tests.rs`'e `a_layer_window_is_a_dock_with_its_strut`
  eklenir: Xvfb'de (mevcut görüntü testleri düzeni) açılan pencerenin `_NET_WM_WINDOW_TYPE` ve
  `_NET_WM_STRUT_PARTIAL` özellikleri geri okunur.
- [ ] **Adım 5: Commit.** `"X11: a layer window as a dock (or utility) window, above or below, its strut reserving its edge"`

### Task 6: Windows: AppBar

**Dosyalar:**
- Değişecek: `crates/core/kompoz-platform/src/windows/window.rs`
- Test: aynı dosyanın test modülü. Gerçek denemeyi lider Windows bilgisayarda Kasım'la birlikte yapar; ajanlar
  dokunmaz.

**Arayüzler:**
- Üretir: `fn appbar_edge(anchor: LayerAnchor) -> Option<u32>` (`ABE_TOP`, `ABE_BOTTOM`, `ABE_LEFT`, `ABE_RIGHT`;
  ötekiler `None`).
- Davranış: Pencere `WS_POPUP`, `WS_EX_TOOLWINDOW` ve `Top`/`Overlay` düzeyinde `WS_EX_TOPMOST` ile açılır.
  `reserve_space` olan kenar bağlarında `SHAppBarMessage(ABM_NEW)`, `ABM_QUERYPOS` ve `ABM_SETPOS` ile yer
  ayrılır. Kapanırken `ABM_REMOVE` çağrılır. `ABN_POSCHANGED` gelince yeniden yerleşir. `LayerKeyboard::None`
  olunca `WS_EX_NOACTIVATE` eklenir.

- [ ] **Adım 1: Başarısız test.** `appbar_edges_match_anchors`: `Top` → `ABE_TOP`, `Left` → `ABE_LEFT`, `Center` →
  `None`.
- [ ] **Adım 2–4:** Yazma, `cargo check --target x86_64-pc-windows-gnu -j3 --offline -p kompoz-platform` (projede
  kullanılan Windows hedefi), saf test PASS.
- [ ] **Adım 5: Commit.** `"Windows: a layer window as a tool window, an appbar where it reserves its edge"`

### Task 7: macOS: pencere düzeyi

**Dosyalar:**
- Değişecek: `crates/core/kompoz-platform/src/macos/window.rs`

**Arayüzler:**
- Üretir: `fn layer_window_level(level: LayerLevel) -> isize`. Değerler: `Background` → `kCGDesktopWindowLevel + 1`,
  `Bottom` → `kCGNormalWindowLevel - 1`, `Top` → `NSStatusWindowLevel`, `Overlay` → `NSScreenSaverWindowLevel`.
- Davranış: Pencere çerçevesiz (`NSWindowStyleMaskBorderless`) ve
  `collectionBehavior = canJoinAllSpaces | stationary | ignoresCycle` ile açılır, ekranın görünür alanına bağa göre
  yerleşir. **`reserve_space` macOS'ta yer ayırmaz**, çünkü öteki uygulamalara bunu söyletecek bir API yok. Bu
  durum belge yorumunda ve `docs/limits.md`/`limits.tr.md`'de yazılır. `LayerKeyboard::None` olunca
  `canBecomeKeyWindow = NO` olur.

- [ ] **Adım 1: Başarısız test.** `layer_levels_order`: Dört düzeyin değerleri küçükten büyüğe sıralı olmalı.
- [ ] **Adım 2–4:** Yazma, `cargo check` (macOS hedefi CI'da), saf test.
- [ ] **Adım 5: Commit.** `"macOS: a layer window at its level on every space; no space reserved (documented)"`

### Task 8: Belgeler, örnek ve CI

**Dosyalar:**
- Değişecek: `docs/components.md`, `docs/components.tr.md` (Window'un parametreleri)
- Rehbere ek: göreli (`Start`/`End`) ve fiziksel (`Left`/`Right`) bağ takımlarının farkı; `docs/limits*`'e Windows'ta
  Background/Bottom'ın ikisinin de `HWND_BOTTOM`, Overlay'in yalnızca topmost olduğu
- Değişecek: `docs/guide/en/10-platform-services.md`, `docs/guide/tr/10-platform-services.md` (yeni bölüm:
  "Katman pencereleri: paneller ve başlatıcılar". Dört platformun davranışı ve GNOME düşüşü)
- Değişecek: `docs/limits.md`, `docs/limits.tr.md` (macOS'ta yer ayırma yok, GNOME'da layer-shell yok)
- Değişecek: `CHANGELOG.md` (aşama adı belli olunca "next stage" başlığı altında)
- Yeniden üretilecek: Kotlin dizini (`cargo xtask kotlin-index`)
- Oluşacak: `examples/layer-panel/` (üstte 36 dp, yer ayıran bir panel ve ortada `Center` + `OnDemand` bir
  başlatıcı. Esc ile kapanır, Rust ve Kotlin yazımının ikisiyle). Kılavuzdaki `<!-- example: … -->` işaretleri bu
  örnekten beslenir.

- [ ] **Adım 1:** Belgeleri ve örneği yazma. Kılavuzdaki örnek bloklarının derlendiği denetimi
  (`cargo xtask` altındaki belge örnekleri denetimi) çalıştırma: PASS.
- [ ] **Adım 2:** `cargo run -j3 --offline -p layer-panel` hem KDE'de hem iç içe cosmic-comp'ta denenir. Panel
  üstte yer ayırır, başlatıcı Esc ile kapanır. Ekran görüntüleri Kasım'a gösterilir.
- [ ] **Adım 3:** Commit, ardından `s20-layer-window` dalı gönderilir ve CI izlenir. stage20'ye birleştirme
  Kasım'ın onayıyla yapılır.
  `"docs, example: layer windows (panels, launchers); limits on macOS and GNOME"`

### Task 9: Yurt tarafı: sonucu kaydetme

**Dosyalar:**
- Değişecek: `/mnt/Data/Project Yurt/Tasarım/sistem/2026-12-28-ilk-iso-tasarimi.md` (§5'teki "KompozR'da panel
  penceresi açacak bir API yok" maddesi, birleşen dalın sha'sıyla "eklendi" olarak güncellenir)
- Değişecek: `/mnt/Data/Project Yurt/DEVIR.md` (durum tablosu: compositor kararı, plan 1'in sonucu, sıradaki
  plan: Tamga ve Yula)

- [ ] **Adım 1:** İki belgeyi güncelleme. Yurt deposunda commit Kasım isterse yapılır.

### Task 10: Göreli ve fiziksel bağlar, yazı yönü (KompozR liderinin kararı, 4–6 birleştikten sonra)

**Neden:** `LayerAnchor`'da `Left`/`Right` fiziksel, `TopStart`/`TopEnd` göreli; karışık. Compose'daki `Alignment` /
`AbsoluteAlignment` ayrımı gibi iki ad takımı olur. Yön app_core'da çözülür, platformlar yalnızca fiziksel kenar görür.

**Dosyalar:**
- Değişecek: `crates/core/kompoz-ui/src/window/application.rs` (`LayerAnchor` varyantları, `#[non_exhaustive]`)
- Değişecek: `crates/core/kompoz-platform/src/app/platform.rs` (`WindowSpec.layer` çözülmüş fiziksel bağı taşır;
  yön değişince yeri güncelleyen platform çağrısı)
- Değişecek: `crates/core/kompoz-platform/src/app/app_core.rs`, `app/windows.rs` (çözme, yön değişimi)
- Değişecek: Wayland, X11 ve Windows katman kodu (yalnızca fiziksel bağları eşler; yeniden yerleşme çağrısı)
- Test: `tests/app_core.rs`, platformların saf testleri

**Arayüzler:**
```rust
#[non_exhaustive]
pub enum LayerAnchor {
    Top, Bottom, Center, Fill,                        // yönden bağımsız
    Start, End, TopStart, TopEnd, BottomStart, BottomEnd, // göreli: RTL'de çevrilir
    Left, Right, TopLeft, TopRight, BottomLeft, BottomRight, // fiziksel: hiç çevrilmez
}
/// kompoz-platform: platformların gördüğü, yönü çözülmüş bağ.
pub enum PhysicalAnchor { Top, Bottom, Left, Right, TopLeft, TopRight, BottomLeft, BottomRight, Center, Fill }
pub fn resolve_anchor(anchor: LayerAnchor, direction: LayoutDirection) -> PhysicalAnchor;
```
- Yön kaynağı: uygulamanın o pencerenin içeriğine verdiği `LocalLayoutDirection`. Sistem dili ayrıca okunmaz.
- Yön çalışırken değişirse bu bir rol değişikliği değildir: pencere yeniden açılmaz, yalnızca yeri güncellenir
  (Wayland `set_anchor` + commit, X11 strut ve konum, Windows `ABM_SETPOS`).
- `Start`/`End` kenar boyunca uzanır (`Left`/`Right` gibi), yer ayırabilir.

- [ ] **Adım 1: Başarısız testler.**
  - `relative_anchors_follow_the_layout_direction`: LTR'de `TopStart` → `TopLeft`, `End` → `Right`; RTL'de
    `TopStart` → `TopRight`, `Start` → `Right`, `BottomEnd` → `BottomLeft`; `Left`, `TopRight`, `Top`, `Center`,
    `Fill` her iki yönde aynı.
  - `a_layer_reaches_the_platform_resolved` (başsız): RTL içerikli `TopStart` katmanının `WindowSpec`'teki bağı
    `TopRight`.
  - `a_direction_change_moves_the_layer_without_reopening`: yön değişince pencere sayısı ve kimliği aynı kalır,
    platform yeni fiziksel bağla yeniden yerleşme çağrısı alır.
- [ ] **Adım 2–4:** Kırmızı, uygulama, yeşil. Platformların saf testleri fiziksel bağlarla güncellenir
  (`layer_anchor_bits`, `strut_partial`/`layer_geometry`, `appbar_edge`).
- [ ] **Adım 5:** Kapı: fmt, clippy -D warnings (Linux ve Windows hedefi), testler, xtask --check takımı,
  `cargo xtask api` (LayerAnchor artık `#[non_exhaustive]`: api-breaks satırı). Commit.

## Sonraki planlar (bu planın dışında)

- Plan 2: Tamga ve Yula ilk sürüm, `yurt-kabuk` (Görev 1'in 4f bulgusuna göre açık pencereler katmanı).
- Plan 3: Dört uygulamaya Yurt'ta kendi çerçeveleri (`XDG_CURRENT_DESKTOP=Yurt`).
- Plan 4: PKGBUILD'ler, yerel depo ve gerekirse yamalı cosmic-comp.
- Plan 5: archiso profili, otomatik giriş, oturum.
- Plan 6: Plymouth teması ve çıkışın Tamga'ya bağlanması.
