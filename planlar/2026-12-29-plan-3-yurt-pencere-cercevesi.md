# Plan 3: Yurt pencere çerçevesi (dört uygulama) uygulama planı

> **Ajanlar için:** Bu plan görev görev uygulanır; adımlar `- [ ]` ile izlenir. Her görev kendi uygulamasının
> deposunda, o deponun kurallarıyla yapılır.

**Amaç:** Raf, Tını, Sergi ve Konrul, Yurt oturumunda KompozR'ın kendi çerçevesiyle açılsın; Raf'ın sekmeleri
şeride girsin; Yurt dışında hiçbir şey değişmesin.

**Mimari:** Şeridi, düğmeleri, köşeyi, gölgeyi ve "Yurt'ta mıyız" kararını KompozR yapar (`window-frame` dalı,
`6e67077b`). Uygulamalar pencerelerinde `own_frame = true` (Kotlin biçiminde `ownFrame = true`) açar. Raf ayrıca
sekme satırını `WindowTitleBar`'a koyar.

**Teknoloji:** Rust, KompozR (Rust ve Konrul'da Kotlin biçimi `.kr`).

**Tasarım belgesi:** `Tasarım/sistem/2026-12-29-yurt-pencere-cercevesi-tasarimi.md` (görseller
`Tasarım/sistem/ekler/yurt-pencere-*.webp`).

## Genel kısıtlar

- KompozR bağımlılığı (her uygulamada `kompoz`, varsa `kompoz-platform`, `kompoz-json`):
  `git = "https://github.com/kasimtmc/KompozR", rev = "cf7a2cda6a7c06d68b2d2f839972f95b9dbb33f8"` (window-frame,
  v0.6.0'ın üstünde; 29.12.2026'da 6e67077b'nin yerine geçti, API aynı). Kasım GitHub'dan indirmeye izin verdi.
  Aşağıda `6e67077b` geçen yerlerde bu revizyon kullanılır.
- İş her depoda **`yurt-cerceve`** adlı bir dalda yapılır, `main`'e alınmaz. KompozR bu işi 21. aşamayla
  `main`'e alıp etiketlediğinde bağımlılık o etikete çevrilir ve dal birleştirilir (ayrı bir iş, Kasım'ın onayıyla).
- Commit yazarı Kasım; `Co-Authored-By` satırı yok (Yurt uygulaması kuralı). Push Kasım'ın onayına bağlı.
- Çerçeve yalnızca normal pencerelerde açılır: tepsi paneli (`popup`), açılır pencereler ve resim içinde resim
  hariç. KompozR `popup`/`layer` pencerelerinde seçeneği zaten yok sayar.
- Uygulamalar şeridin rengini, yüksekliğini, düğmelerini kendileri çizmez; renkler pencerenin en dıştaki
  `MaterialTheme`'inden gelir.
- `transparent = true` ve `backdrop = WindowBackdrop::Blur` olduğu gibi kalır.
- Kapatma her zaman uygulamanın bugünkü `on_close_request`'inden geçer; davranışı değişmez.
- Deneme ortam değişkenleri: `KOMPOZ_OWN_FRAME=1` zorla açar, `0` kapatır; değişken yoksa `XDG_CURRENT_DESKTOP`
  listesinde `Yurt` varsa açılır.
- Kullanılacak API (KompozR `6e67077b`):
  - `Window(…, own_frame: bool, …)`; Kotlin biçiminde `Window(…, ownFrame = true, …)`.
    `single_window_content` / `singleWindowApplication`'da bu seçenek yok.
  - `WindowTitleBar(modifier: Modifier, content_color: Color, tint: Color, content: Option<Rc<dyn Fn()>>)`
    (`kompoz-foundation`): içerik bunu koyarsa şerit o olur; öğeler şeridin başından başlar. Pencerenin kendi
    çerçevesi yokken hiçbir şey çizmez.
  - `LocalWindowFrame.current()` → `WindowFrameInfo`: `is_title_bar_shown()`, `title_bar_height()` (40 dp ya da
    0), `is_active`, `is_maximized`, `can_minimize`, `can_maximize`.
  - Örnek kullanım: KompozR `examples/window-frame/src/lib.rs` (`FrameWindow`, `FrameContent`).

## Dikkat edilecekler (Review Focus)

1. **Yurt dışında değişiklik:** `KOMPOZ_OWN_FRAME` yokken ve `XDG_CURRENT_DESKTOP=KDE` iken her pencere bugünkü
   gibi sistem çerçevesiyle açılır; Raf'ta sekmeler bugünkü yerinde durur.
2. **Kapatma davranışı:** Konrul'un ana penceresi kapanınca Konrul tepside kalır; paylaşım penceresi gönderimi
   iptal eder; ekran penceresi ekranı durdurur. Şeridin Kapat düğmesi bunlardan başka bir şey yapmaz.
3. **Raf'ın sekmeleri şeritte:** sekme açma, kapama, geçiş ve kaydırma çalışır. Sekmeler arasındaki boşluktan
   sürükleme pencereyi taşır. Çok sekme ya da dar pencere sekmeleri düğmelerin altına sokmaz; satır kayar.
4. **Tını'nın klavyesi ve tek örneği:** `single_window_content`'ten `application { Window(…) }`'a geçince Boşluk
   ile çal/duraklat, medya tuşları, tek örnek ve `tini::remote::wake()` bugünkü gibi çalışır.
5. **Tema:** Şerit uygulamanın kendi temasını izler. Konrul'un tema ayarı (otomatik/açık/koyu) değişince şerit de
   değişir.

---

### Görev 1: Raf

**Depo:** `/mnt/Data/Projects/FileManager`, dal `yurt-cerceve` (`main`'den).

**Dosyalar:**
- Değişecek: `Cargo.toml` (KompozR bağımlılıkları, `Cargo.lock`)
- Değişecek: `app/src/main.rs` (`Window(…)`'a `own_frame = true`)
- Değişecek: `app/src/desktop.rs` (geniş düzen: `Row(Places | shown)` ve `TabBar`)
- Test: Raf'ın masaüstü arayüz testlerinin durduğu yer (`app/tests/`), yeni test dosyası
  `app/tests/own_frame.rs`

**Arayüzler:**
- Kullanır: `own_frame`, `WindowTitleBar`, `LocalWindowFrame` (Genel kısıtlar).
- Üretir: yok.

- [ ] **Adım 1:** Bağımlılığı `rev = "6e67077b"`'ye çevir, `cargo build --offline` ile derlendiğini gör.
- [ ] **Adım 2: Başarısız testi yaz.** `app/tests/own_frame.rs`, Raf'ın mevcut arayüz testlerinin kurduğu
  biçimde:
  - `tabs_go_to_the_title_bar_with_an_own_frame`: `KOMPOZ_OWN_FRAME=1` ile (ya da testin
    `LocalWindowFrame`'i şerit gösteren bir değerle sağlamasıyla) iki sekmeli bir pencerede sekme adları
    şeridin içinde; içerik sütununda sekme satırı yok.
  - `tabs_stay_above_the_folder_without_an_own_frame`: `KOMPOZ_OWN_FRAME=0` ile sekme satırı bugünkü yerinde
    (araç çubuğunun üstünde).
  - Test altyapısı şerit kararını taklit etmeye izin vermiyorsa bunu raporda yaz ve testi ekransız çalıştırmayla
    değiştir: `KOMPOZ_HEADLESS=1 KOMPOZ_OWN_FRAME=1 KOMPOZ_SCRIPT="wait 30; shot own.png; quit"` ve
    `KOMPOZ_OWN_FRAME=0` ile aynısı; iki görüntü rapora eklenir.
- [ ] **Adım 3:** Testi çalıştır, başarısız olduğunu gör.
- [ ] **Adım 4: Uygula.**
  - `main.rs`: `Window(…)`'a `own_frame = true`.
  - `desktop.rs`, geniş düzen (compact değilken): `LocalWindowFrame.current().is_title_bar_shown()` doğruysa
    kök `Column` olur: önce `WindowTitleBar(content = Some(…TabBar…))`, altında bugünkü
    `Row(Places | VerticalDivider | shown)`. Bu durumda `shown`'ın `Column`'u `TabBar`'ı çizmez. Şerit yokken
    düzen bugünkü gibi kalır.
  - Şeritteki `TabBar`'ın başı ana alanın sol kenarına hizalanır: başına `Places`'in o anki genişliği ve ayraç
    kadar boşluk konur (`places_width` ya da ölçülen genişlik; Places sürüklenip genişleyince sekmeler de kayar).
    Görseldeki gibi kenar çubuğunun üstü boş cam kalır.
  - `TabBar` şeritte dikeyde ortalanır. Düğmeleri `WindowTitleBar` şeridin sonuna kendisi koyar; `TabBar`
    kalan genişlikte kayar ve düğmelerin altına girmez (Dikkat edilecekler 3: dar pencerede bunu dene).
  - Compact (telefon) düzenine dokunulmaz.
- [ ] **Adım 5:** Testleri ve `cargo test --workspace`, `cargo clippy --workspace -- -D warnings` çalıştır;
  hepsi geçmeli.
- [ ] **Adım 6: Commit.**
  ```bash
  git add Cargo.toml Cargo.lock app/src/main.rs app/src/desktop.rs app/tests/own_frame.rs
  git commit -m "Raf: Yurt'ta KompozR'ın kendi çerçevesi, sekmeler şeritte"
  ```
  (Raf'ın kuralı `Cargo.lock`'u commit etmemekse onu ekleme.)

### Görev 2: Tını

**Depo:** `/mnt/Data/Projects/Player`, dal `yurt-cerceve`.

**Dosyalar:**
- Değişecek: `Cargo.toml` (`kompoz`, `kompoz-json`)
- Değişecek: `app/src/main.rs`

- [ ] **Adım 1:** Bağımlılıkları `rev = "6e67077b"`'ye çevir, derle.
- [ ] **Adım 2:** `main.rs`'de `single_window_content(…)` yerine `.application(|app: &ApplicationScope| …)`
  içinde `Window(…)`. Bugünkü değerler aynen taşınır: `state` (1100×760 dp, Floating), `title = tini::TITLE`,
  `transparent = true`, `backdrop = WindowBackdrop::Blur`, `on_preview_key_event = tini::ui::shell::window_key_preview`,
  `on_key_event = tini::ui::shell::window_key`, kapatınca `exit_application()`; içerik önce
  `tini::remote::wake()`, sonra `tini::App()`. `single_window_content`'in öteki bool parametrelerinin
  (visible, resizable, enabled, focusable, always_on_top, undecorated…) bugünkü değerleri `Window`'un aynı adlı
  parametrelerine geçer. Yeni olarak `own_frame = true`.
- [ ] **Adım 3:** Tını'nın mevcut testleri, `cargo clippy --workspace -- -D warnings` geçmeli.
- [ ] **Adım 4: Elle denetim (ekransız):** `KOMPOZ_HEADLESS=1 KOMPOZ_OWN_FRAME=1 KOMPOZ_SCRIPT="wait 30; key space; wait 10; shot own.png; quit" cargo run`
  ve `KOMPOZ_OWN_FRAME=0` ile aynısı hatasız çıkmalı. İkinci bir `cargo run` tek örnek kuralıyla ilkine
  devretmeli (bugünkü gibi).
- [ ] **Adım 5: Commit.**
  ```bash
  git add Cargo.toml app/src/main.rs
  git commit -m "Tını: Yurt'ta KompozR'ın kendi çerçevesi"
  ```

### Görev 3: Sergi

**Depo:** `/mnt/Data/Projects/Gallery`, dal `yurt-cerceve`.

**Dosyalar:**
- Değişecek: `Cargo.toml`
- Değişecek: `app/src/main.rs` (`window()` içindeki `Window(…)`)

- [ ] **Adım 1:** Bağımlılıkları `rev = "6e67077b"`'ye çevir, derle. `release.yml`'deki `KOMPOZR_PACKAGER`'a
  dokunma.
- [ ] **Adım 2:** `Window(…)`'a `own_frame = true`.
- [ ] **Adım 3:** Görüntüleyicinin tam ekranı: Sergi tam ekrana `WindowPlacement::Fullscreen` ile geçiyorsa
  şerit KompozR'ca gizlenir, ek bir şey gerekmez. Başka bir yolla (ör. ayrı bir pencere ya da kendi
  büyütmesiyle) geçiyorsa bunu raporda yaz; düzeltmeye girişme.
- [ ] **Adım 4:** Sergi'nin testleri ve clippy geçmeli (bilinen `stickers::tests::unpacks_a_pack` dışında).
  Ekransız denetim Görev 2'deki gibi (`KOMPOZ_OWN_FRAME=1` ve `0`).
- [ ] **Adım 5: Commit.**
  ```bash
  git add Cargo.toml app/src/main.rs
  git commit -m "Sergi: Yurt'ta KompozR'ın kendi çerçevesi"
  ```

### Görev 4: Konrul

**Depo:** `/mnt/Data/Projects/AirLink`, dal `yurt-cerceve`.

**Dosyalar:**
- Değişecek: `app-rs/Cargo.toml` (üç KompozR bağımlılığı)
- Değişecek: `app-rs/src/app.kr` (ana pencere), `app-rs/src/devices.kr` (paylaşım penceresi),
  `app-rs/src/screen.kr` (telefon ekranı ve uygulama pencereleri)
- Dokunulmayacak: `app-rs/src/tray_panel.kr` (tepsi paneli, `popup`)

- [ ] **Adım 1:** Bağımlılıkları `rev = "6e67077b"`'ye çevir, derle.
- [ ] **Adım 2:** Dört `Window(…)` çağrısına `ownFrame = true`: `app.kr:74`, `devices.kr:775`,
  `screen.kr:62`, `screen.kr:139`. Bu pencerelerden saydam olmayanlar (`transparent` vermeyenler) olduğu gibi
  kalır; KompozR çerçeveyi yine çizer.
- [ ] **Adım 3:** `.kr` denetimi (`kompoz check` ya da Konrul'un kullandığı LSP denetimi) 0 hata; Konrul'un
  testleri, clippy ve Windows hedefi denetimi (`--target x86_64-pc-windows-gnu`) geçmeli.
- [ ] **Adım 4:** Ekransız denetim: ana pencere `KOMPOZ_OWN_FRAME=1` ve `0` ile hatasız açılıp kapanır.
- [ ] **Adım 5: Commit.**
  ```bash
  git add app-rs/Cargo.toml Cargo.lock app-rs/src/app.kr app-rs/src/devices.kr app-rs/src/screen.kr
  git commit -m "Konrul: Yurt'ta KompozR'ın kendi çerçevesi"
  ```

### Görev 5: İç içe cosmic-comp denemesi (Yurt oturumu yapar)

Ajanlar compositor başlatmaz; bunu Yurt oturumu yapar.

- [ ] **Adım 1:** Dört uygulamayı `yurt-cerceve` dallarından derle; iç içe cosmic-comp'ta
  `XDG_CURRENT_DESKTOP=Yurt` ile tasarım belgesinin §10 listesini her biri için dene (şerit, sürükleme, çift
  tıklama, düğmeler, boyutlandırma, büyütülünce köşe, Raf'ın sekmeleri, açık/koyu tema).
- [ ] **Adım 2:** Aynı dört uygulamayı Kasım'ın KDE oturumunda aç; sistem çerçevesiyle, bugünkü gibi açılmalı.
- [ ] **Adım 3:** Sonuçları tasarım belgesine "Deneme sonuçları" olarak yaz (Yurt deposu, commit yazarı Kasım,
  `Co-Authored-By` yok), Kasım'a ve KompozR liderine bildir.
