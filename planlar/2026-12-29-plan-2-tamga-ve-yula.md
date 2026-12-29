# Plan 2: Tamga ve Yula ilk sürüm

> **Ajanlar için:** Görev görev uygulamak için superpowers:subagent-driven-development ya da
> superpowers:executing-plans kullanın. Adımlar onay kutusuyla (`- [ ]`) izlenir.

**Amaç:** Yurt'un üst paneli Tamga'yı, başlatıcısı Yula'yı ve ikisinin ortak kitaplığı `yurt-kabuk`'u cosmic-comp
üzerinde çalışır hâle getirmek.

**Mimari:** Yurt deposu bir Rust çalışma alanı olur (`kabuk/yurt-kabuk`, `kabuk/tamga`, `kabuk/yula`).
`yurt-kabuk` kendi Wayland bağlantısıyla açık pencereleri okur ve yönetir (standart `ext-foreign-toplevel-list` +
COSMIC'in iki protokolü, tek bir dosyanın arkasında); `.desktop` dosyalarını okur; tasarım çizgisinin değerlerini,
Tamga ile Yula arasındaki durum kanalını ve Yula'nın ayarını tutar. Tamga ve Yula, KompozR'ın katman pencereleriyle
(`Window(layer = WindowLayer(…))`) çizilen iki ayrı programdır.

**Teknoloji:** Rust, KompozR (`layer-window` dalı, `a727cc5f`), `wayland-client` 0.31 / `wayland-protocols` 0.32 /
`wayland-scanner` 0.31, `toml`, `serde`, `jiff`, cosmic-comp 1.12.0.

**Tasarım belgesi (bağlayıcı):** `Tasarım/sistem/2026-12-29-tamga-ve-yula-tasarimi.md`. Plan bu belgeden yola çıkar;
çelişkide belge kazanır. Taslaklar: `.superpowers/brainstorm/601924-1798507184/content/tamga-yerlesim.html` (B) ve
`yula-gorunum.html`.

## Genel kısıtlar

- Dal: Yurt deposunda `marka-ve-acilis`'ten açılan `plan-2-tamga-yula` dalı. Kasım planın yürütülmesini onaylayınca
  bu daldaki görev commit'leri onaylanmış sayılır. **Push yok.** `main`'e birleştirme Kasım'ın kararı.
- Commit'ler Türkçe, yazarı Kasım (git'in ayarlı kullanıcısı), **`Co-Authored-By` satırı yok** (Tamga ve Yula görsel
  sistem bileşeni; Kasım'ın kuralı). Dosyalar adıyla stage edilir; `.superpowers/`, `.claude/`, `target/` commit'lenmez.
- cargo her zaman şöyle çalışır: `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=line-tables-only timeout 1800 cargo
  <komut> -j3 --offline`, depo kökünden (`/mnt/Data/Project Yurt`). `/tmp` RAM'dedir; büyük çıktı oraya yazılmaz.
- İndirme ve kurulum yok. Bir crate önbellekte yoksa (`--offline` derleme "no matching package" ya da "failed to
  download" derse) iş durur ve yöneticiye bildirilir; yönetici Kasım'a sorar.
- İzinli yeni bağımlılıklar yalnızca şunlar (önbellekte var): `wayland-client = "0.31"`, `wayland-backend = "0.3"`,
  `wayland-protocols = { version = "0.32", features = ["client", "staging"] }`, `wayland-scanner = "0.31"`,
  `toml = "1"`, `serde = { version = "1", features = ["derive"] }`, `jiff = "0.2"`. Türkçe sıralama, `.desktop`
  okuma ve simge teması çözümü elle yazılır (crate yok).
- KompozR bağımlılığı geçici olarak yol bağımlılığıdır:
  `kompoz = { path = "/mnt/Data/Projects/KompozR/.claude/worktrees/s20-layer-window/crates/core/kompoz", features = [...] }`.
  KompozR'ın o çalışma ağacında **hiçbir dosya değiştirilmez**; orada bir şey eksikse iş durur ve yöneticiye yazılır
  (yönetici KompozR liderine iletir).
- Ajanlar masaüstü ayarlarına dokunmaz, Kasım'ın Wayland oturumunda (`WAYLAND_DISPLAY`, `DISPLAY=:0`) pencere açmaz,
  compositor başlatmaz. Ekran denemelerini (iç içe cosmic-comp) yönetici yapar. Ajanların ekran görüntüsü yolu
  KompozR'ın başsız kipidir: `KOMPOZ_HEADLESS=1 KOMPOZ_SCRIPT="wait 30; shot <yol>.png; quit"`, ve çalışırken
  `WAYLAND_DISPLAY` ile `DISPLAY` boşaltılır (`env -u WAYLAND_DISPLAY -u DISPLAY …`).
- En fazla 3 ajan aynı anda; arka planda bırakılan süreç yok.
- Görev sonu kapısı: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test
  --workspace` (hepsi yukarıdaki ayarlarla).
- Kod içi adlar Türkçe (ASCII: `pencereler`, `gorunum`, `uygulama_kimligi`); kullanıcıya görünen metin Türkçe ve
  doğru harflerle ("Uygulama ara…", "Uygulama bulunamadı").
- Renkler ve oranlar (belge §5): koyu `#2B2420`, açık `#F3EEE5`, mavi `#41B4CE`, koyu mavi `#237386`, şeftali vurgu;
  cam bulanıkken açıkta %75, koyuda %65, bulanıklık yoksa %92. Tamga: 36 dp yükseklik, 8 dp kenar, 12 dp köşe, 8 dp
  iç boşluk, simge 22 px.

## Gözden geçirmenin odakları

1. **Compositor yok ya da protokol eksik:** Tamga COSMIC dışında (KDE, başsız, `WAYLAND_DISPLAY` yok) açılınca
   çökmeden, boş pencere listesiyle görünmeli; bağlantı sonradan koparsa liste boşalmalı. (Görev 2'nin testi.)
2. **Bozuk ya da tuhaf `.desktop` dosyaları:** `Name` ya da `Exec` yok, geçersiz UTF-8, yalnızca `Name[tr_TR]`,
   `[Desktop Action …]` grubundaki `Name=` satırları, yorumlar ve boş satırlar: dosya ya doğru okunmalı ya atlanmalı,
   asla panik yok. (Görev 3.)
3. **Tırnaklı `Exec` ve olmayan program:** `Exec="/opt/a b/prog" --x "%u"` doğru argümanlara bölünmeli; `%%` `%`
   olmalı; program yoksa hata günlüğe yazılmalı, Yula kullanılabilir kalmalı. (Görev 3.)
4. **Çok pencere ve uzun başlık:** 20 pencere ya da 200 harflik başlık şeridin dışına taşmamalı; önce başlık kısalır,
   sonra düğme yalnızca simgeye iner. (Görev 5.)
5. **Super'e art arda basmak, Yula'nın çökmesi:** iki Yula olmamalı; Yula çökerse Tamga'daki simge mavi kalmamalı.
   (Görev 4 ve 6.)

---

### Task 1 (Görev 1): Çalışma alanı, protokol bağları ve eşleşme denemesi

**Dosyalar:**
- Oluştur: `Cargo.toml` (çalışma alanı: `members = ["kabuk/*"]`, `resolver = "3"`, `edition = "2024"`,
  ortak `[workspace.dependencies]`)
- Oluştur: `kabuk/yurt-kabuk/Cargo.toml`, `kabuk/yurt-kabuk/src/lib.rs`
- Oluştur: `kabuk/yurt-kabuk/protokoller/cosmic-toplevel-info-unstable-v1.xml`,
  `kabuk/yurt-kabuk/protokoller/cosmic-toplevel-management-unstable-v1.xml`,
  `kabuk/yurt-kabuk/protokoller/KAYNAK.md`
- Oluştur: `kabuk/yurt-kabuk/src/pencereler/cosmic_baglari.rs` (wayland-scanner ile üretilen bağlar)
- Oluştur: `kabuk/yurt-kabuk/examples/pencere-dokumu.rs`
- Değiştir: `.gitignore` (`.superpowers/` zaten var; `target/` eklenir)

**Arayüzler:**
- Üretir: `yurt_kabuk::pencereler::cosmic_baglari` modülü: `zcosmic_toplevel_info_v1`,
  `zcosmic_toplevel_handle_v1`, `zcosmic_toplevel_manager_v1` istemci türleri (wayland-scanner'ın
  `generate_client_code!` düzeni; `ext_foreign_toplevel_*` türleri `wayland_protocols::ext::foreign_toplevel_list`
  modülünden).
- Üretir: `pencere-dokumu` örneği: compositor'a bağlanır, her pencere için bir satır yazar:
  `<ext kimliği> | <app_id> | <başlık> | etkin=<e/h> küçük=<e/h>` ve her değişiklikte satırı yeniden yazar.
  Bağlanamazsa ya da bir global yoksa hangisinin eksik olduğunu yazıp 2 ile çıkar.

- [ ] **Adım 1:** XML'leri `/tmp/claude-1000/s/707336260142/scratchpad/cosmic-protocols-indirme/` klasöründen
  `kabuk/yurt-kabuk/protokoller/`'e kopyala. sha256 değerleri şunlar olmalı:
  `f1e9db30d1b69b7e9db1ff5401b1ae9bb13a13b089ad02c05c9163182fa83d91` (info),
  `a625174bbf82304405c919bebcc43af7bf8720bb87243893e94707708fd0b224` (management). Klasör yoksa ya da değerler
  tutmuyorsa dur ve yöneticiye yaz (yeniden indirmek onay ister). `KAYNAK.md`'ye kaynağı yaz: pop-os/cosmic-protocols,
  commit `7410f60f26c711ee4b69e42453cb913fbfeb1922`, `unstable/` klasörü, lisans: XML'lerin kendi izin metni
  (MIT benzeri), indirme tarihi 29.12.2026.
- [ ] **Adım 2:** Çalışma alanını ve `yurt-kabuk` crate'ini oluştur; bağları `cosmic_baglari.rs`'te
  `wayland_scanner::generate_interfaces!` / `generate_client_code!` ile üret. `ext-foreign-toplevel-list` bağımlılık
  olarak `wayland-protocols`'tan gelir (`staging` özelliği).
- [ ] **Adım 3:** Derle: `cargo build -p yurt-kabuk --examples` (genel ayarlarla). Beklenen: başarı. Bir crate
  önbellekte yoksa dur (Genel kısıtlar).
- [ ] **Adım 4:** `pencere-dokumu`'nu yaz. Akış: `ext_foreign_toplevel_list_v1`'e bağlan; her yeni
  `ext_foreign_toplevel_handle_v1` için `zcosmic_toplevel_info_v1.get_cosmic_toplevel(handle)` ile COSMIC kaydını al;
  `title`/`app_id` ext kaydından, `state` (`activated`, `minimized`) COSMIC kaydından; `done` olaylarında satırı yaz.
- [ ] **Adım 5:** Başsız deneme: `env -u WAYLAND_DISPLAY -u DISPLAY cargo run -p yurt-kabuk --example pencere-dokumu`.
  Beklenen: "compositor'a bağlanılamadı" benzeri bir satır ve çıkış kodu 2, panik yok.
- [ ] **Adım 6:** Commit: `git add -- Cargo.toml Cargo.lock .gitignore kabuk/yurt-kabuk && git commit -m "yurt-kabuk:
  çalışma alanı, COSMIC protokol bağları ve pencere dökümü örneği"`.
- [ ] **Adım 7 (yönetici):** İç içe cosmic-comp'ta (`cosmic-comp` winit, içinde Sergi ve Raf açık) örneği çalıştır.
  Sonucu deftere yaz: eşleşme çalışıyor mu (her pencerede etkin/küçük bilgisi geliyor mu). Çalışmıyorsa Görev 2'nin
  "tek kaynak" yolu seçilir (Görev 2, Adım 4).

### Task 2 (Görev 2): Pencereler: model, örnek kaynak ve Wayland arka ucu

**Dosyalar:**
- Oluştur: `kabuk/yurt-kabuk/src/pencereler/mod.rs` (model ve dış arayüz)
- Oluştur: `kabuk/yurt-kabuk/src/pencereler/ext_liste.rs` (standart liste)
- Oluştur: `kabuk/yurt-kabuk/src/pencereler/cosmic.rs` (COSMIC durum ve komutları)
- Oluştur: `kabuk/yurt-kabuk/src/pencereler/ornek.rs` (sahte kaynak)
- Test: `kabuk/yurt-kabuk/src/pencereler/mod.rs` içinde `#[cfg(test)] mod testler`

**Arayüzler:**
- Tüketir: Görev 1'in `cosmic_baglari`'sı.
- Üretir:
  ```rust
  pub struct PencereKimligi(pub u64);                       // Clone, Copy, PartialEq, Eq, Hash, Debug
  pub struct Pencere { pub kimlik: PencereKimligi, pub baslik: String, pub uygulama_kimligi: String,
                       pub etkin: bool, pub kucultulmus: bool }   // Clone, PartialEq, Debug
  pub enum Olay { Eklendi(Pencere), Degisti(Pencere), Kapandi(PencereKimligi), Koptu }
  pub enum Komut { OneGetir(PencereKimligi), Kucult(PencereKimligi) }
  pub struct PencereListesi { … }   // Default
  impl PencereListesi {
      pub fn uygula(&mut self, olay: Olay);
      pub fn pencereler(&self) -> &[Pencere];               // açılış sırası
      pub fn tiklama_komutu(&self, kimlik: PencereKimligi) -> Option<Komut>;
  }
  pub struct Baglanti { pub olaylar: std::sync::mpsc::Receiver<Olay>, pub komutlar: std::sync::mpsc::Sender<Komut> }
  pub fn baglan() -> Baglanti;   // YURT_ORNEK_PENCERELER=1 ise örnek kaynak, değilse Wayland; kendi iş parçacığında
  ```

- [ ] **Adım 1: Başarısız testleri yaz** (`pencereler::testler`):
  - `eklenen_pencere_sona_girer`: A, B, C eklenince sıra A, B, C; `Degisti(B')` sırayı değiştirmez, B'yi günceller.
  - `kapanan_pencere_cikar`: `Kapandi(B)` sonrası A, C.
  - `koptu_listeyi_bosaltir`: `Koptu` sonrası `pencereler()` boş.
  - `bilinmeyen_kimlik_yok_sayilir`: listede olmayan kimlikle `Degisti` ve `Kapandi` paniğe yol açmaz, liste aynı.
  - `etkin_olmayan_tiklaninca_one_gelir`: `tiklama_komutu(A)` (A etkin değil) == `Some(Komut::OneGetir(A))`.
  - `etkin_olan_tiklaninca_kuculur`: A etkinse == `Some(Komut::Kucult(A))`.
  - `kucultulmus_tiklaninca_one_gelir`: A küçültülmüşse (etkin bayrağı ne olursa olsun) `OneGetir(A)`.
  - `olmayan_kimligin_komutu_yok`: `None`.
- [ ] **Adım 2:** Çalıştır: `cargo test -p yurt-kabuk pencereler`. Beklenen: derleme hatası ya da FAIL.
- [ ] **Adım 3:** Modeli yaz; testler geçsin.
- [ ] **Adım 4:** Wayland arka ucunu yaz. `ext_liste.rs` kimlik, başlık ve `app_id`'yi; `cosmic.rs` etkin ve
  küçültülmüş durumunu ve komutları (`activate(handle, seat)`, `set_minimized(handle)`) verir. `PencereKimligi` ext
  kaydının sırayla verilen sayısıdır. Görev 1'in Adım 7'si eşleşmenin çalışmadığını yazdıysa liste de
  `zcosmic_toplevel_info_v1`'in kendi olaylarından gelir ve `ext_liste.rs` yazılmaz; dış arayüz aynı kalır.
  `activate` için seat, bağlantının ilk `wl_seat`'idir. Komut kanalını okumak için iş parçacığı Wayland olay
  döngüsünü bloklamadan bekler (ör. `wayland_backend`'in okuma koruyucusu ile `poll` üzerinde Wayland soketi ve bir
  uyandırma borusu).
- [ ] **Adım 5:** Bağlantı yoksa ya da gerekli global yoksa `baglan()` tek bir `Olay::Koptu` gönderir, bir satır
  günlüğe yazar ve iş parçacığı biter; çağıran tarafta panik yok. Test: `baglan_compositor_yoksa_koptu_der`
  (`WAYLAND_DISPLAY`'i var olmayan bir sokete ayarlayıp ilk olayın 2 saniye içinde `Koptu` olduğunu doğrular; ortam
  değişkeni testleri tek iş parçacıklı kilit altında).
- [ ] **Adım 6:** Örnek kaynak (`ornek.rs`): `YURT_ORNEK_PENCERELER=1` iken sırasıyla Raf (etkin), Tını, Sergi
  (küçültülmüş) ekler; `YURT_ORNEK_PENCERELER=cok` iken 20 pencere, biri 200 harflik başlıklı. Komutları uygular
  (öne getir → o etkin, öbürleri değil; küçült → küçültülmüş). Test: `ornek_kaynak_komutlari_uygular`.
- [ ] **Adım 7:** Görev sonu kapısı; commit: `yurt-kabuk: açık pencereler modeli ve Wayland arka ucu`.

### Task 3 (Görev 3): Uygulamalar: `.desktop` okuma, arama ve başlatma

**Dosyalar:**
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/mod.rs` (`Uygulama`, `uygulamalari_oku`)
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/girdi.rs` (`.desktop` ayrıştırma)
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/turkce.rs` (küçük harf ve sıralama)
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/arama.rs`
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/baslat.rs`
- Oluştur: `kabuk/yurt-kabuk/src/uygulamalar/simge.rs`
- Test: her dosyada `#[cfg(test)] mod testler`; örnek dosyalar `kabuk/yurt-kabuk/testdata/applications/`

**Arayüzler:**
- Üretir:
  ```rust
  pub struct Uygulama { pub kimlik: String /* "com.kasim.Raf" (.desktop'sız dosya kimliği) */, pub ad: String,
      pub genel_ad: Option<String>, pub anahtar_sozcukler: Vec<String>, pub komut: Vec<String> /* alan kodları atılmış argv */,
      pub simge: Option<String>, pub pencere_sinifi: Option<String> /* StartupWMClass */ }
  pub fn uygulamalari_oku(klasorler: &[std::path::PathBuf]) -> Vec<Uygulama>;   // Türkçe alfabetik sırada
  pub fn uygulama_klasorleri() -> Vec<std::path::PathBuf>;   // $XDG_DATA_HOME, sonra $XDG_DATA_DIRS; her birinin applications/
  pub fn turkce_kucuk(s: &str) -> String;
  pub fn turkce_karsilastir(a: &str, b: &str) -> std::cmp::Ordering;
  pub fn ara<'a>(uygulamalar: &'a [Uygulama], sorgu: &str) -> Vec<&'a Uygulama>;
  pub fn exec_ayir(exec: &str) -> Option<Vec<String>>;
  pub fn baslat(uygulama: &Uygulama) -> std::io::Result<()>;
  pub fn pencerenin_uygulamasi<'a>(uygulamalar: &'a [Uygulama], uygulama_kimligi: &str) -> Option<&'a Uygulama>;
  pub fn simge_yolu(simge: &str, boyut_px: u32) -> Option<std::path::PathBuf>;
  ```

- [ ] **Adım 1: Başarısız testleri yaz.**
  - `girdi`: `ad_once_turkce_cevirisi`: `Name=Files` ve `Name[tr]=Dosyalar` → `ad == "Dosyalar"`; yalnızca
    `Name[tr_TR]=X` varsa ve `Name` yoksa → atlanır (Name zorunlu); `Name[tr_TR]` ve `Name` varsa `Name[tr_TR]` kazanır
    (önce `tr_TR`, sonra `tr`, sonra düz). `eylem_grubu_karistirilmaz`: `[Desktop Action yeni]` altındaki `Name=Yeni
    pencere` adı ezmez. `gizliler_atlanir`: `NoDisplay=true`, `Hidden=true`, `Type=Link`, `Terminal=true`,
    `OnlyShowIn=GNOME;`, `NotShowIn=Yurt;` olanlar listede yok; `OnlyShowIn=Yurt;GNOME;` olan var.
    `bozuk_dosya_panik_yapmaz`: geçersiz UTF-8, `Exec` yok, boş dosya → atlanır. `yorum_ve_bosluk`: `#` satırları ve
    `Name = Raf` (eşittir çevresinde boşluk) doğru okunur.
  - `uygulamalari_oku`: `once_bulunan_kazanir`: iki klasörde aynı `com.kasim.Raf.desktop` varsa ilk klasördeki.
    Alt klasördeki `kde/x.desktop`'un kimliği `kde-x` (XDG kuralı).
  - `turkce`: `turkce_kucuk("İSTANBUL") == "istanbul"`, `turkce_kucuk("IRMAK") == "ırmak"`;
    sıralama: `["Zil", "Çay", "Ilık", "İnce", "Cam", "Şal", "Öykü", "Ses"]` → `["Cam", "Çay", "Ilık", "İnce", "Öykü",
    "Ses", "Şal", "Zil"]`; büyük/küçük harf sırayı değiştirmez (`"raf"` ile `"Raf"` yan yana).
  - `arama`: uygulamalar Raf (`GenericName[tr]=Dosya Yöneticisi`), Sergi, Tını, Konrul, Ayarlar
    (`Keywords[tr]=sistem;tercihler;`), "Yeni Sergi Aracı":
    `ara(.., "ser")` → `["Sergi", "Yeni Sergi Aracı"]` (ad başı önce, sonra ad içi);
    `ara(.., "dosya")` → `["Raf"]`; `ara(.., "TINI")` → `["Tını"]`; `ara(.., "tercih")` → `["Ayarlar"]`;
    `ara(.., "")` → hepsi alfabetik; `ara(.., "   ")` → hepsi; `ara(.., "xyz")` → boş.
    Sıra: katman 0 adın başı, katman 1 adın içinde bir sözcük başı ya da herhangi bir yer, katman 2 genel ad ya da anahtar
    sözcük; katman içinde Türkçe alfabetik.
  - `exec_ayir`: `"raf %U"` → `["raf"]`; `"\"/opt/a b/prog\" --x \"%u\""` → `["/opt/a b/prog", "--x"]`
    (alan kodu tek başına bir argümansa argüman düşer); `"prog --oran=100%%"` → `["prog", "--oran=100%"]`;
    `"prog %f %F %i %c %k %d %D %n %N %v %m"` → `["prog"]`; `"\"kapanmamış"` → `None`; `""` → `None`.
  - `pencerenin_uygulamasi`: `"com.kasim.Raf"` dosya kimliğiyle eşleşir; `"raf"` `StartupWMClass=Raf` ile
    (büyük/küçük harf duyarsız) eşleşir; eşleşme yoksa `None`.
  - `simge_yolu`: testdata'da `icons/hicolor/48x48/apps/raf.png` ve `icons/hicolor/scalable/apps/sergi.svg` var
    (`XDG_DATA_DIRS` testte bu klasöre ayarlanır, kilit altında): `simge_yolu("raf", 48)` bulur, `simge_yolu("sergi",
    48)` svg'yi bulur, `simge_yolu("/mutlak/yol.png", 48)` dosya varsa onu verir, `simge_yolu("yok", 48)` → `None`.
    Arama sırası: tam boyut, sonra `scalable`, sonra en yakın boyut; temalar: `$YURT_SIMGE_TEMASI` (varsa), sonra
    `hicolor`; son çare `/usr/share/pixmaps`.
  - `baslat`: `olmayan_program_hata_dondurur`: `komut = ["/yok/boyle/bir/program"]` → `Err`, panik yok.
    `program_bagimsiz_baslar`: `komut = ["true"]` → `Ok(())`.
- [ ] **Adım 2:** Çalıştır: `cargo test -p yurt-kabuk uygulamalar`. Beklenen: FAIL.
- [ ] **Adım 3:** Uygula. `baslat`: `std::process::Command`, `process_group(0)`, stdin/stdout/stderr null;
  çocuğu bekleyip toplayan küçük bir iş parçacığı (zombi kalmasın); kabuk kullanılmaz. Türkçe sıralama tablo
  temelli elle yazılır (a b c ç d e f g ğ h ı i j k l m n o ö p r s ş t u ü v y z; tablo dışı harfler kod noktasıyla
  sona). `OnlyShowIn`/`NotShowIn` karşılaştırması `XDG_CURRENT_DESKTOP` değil, sabit `"Yurt"` iledir.
- [ ] **Adım 4:** Testler geçsin; görev sonu kapısı; commit: `yurt-kabuk: .desktop okuma, Türkçe arama ve başlatma`.

### Task 4 (Görev 4): Görünüm değerleri, durum kanalı ve Yula ayarı

**Dosyalar:**
- Oluştur: `kabuk/yurt-kabuk/src/gorunum.rs`
- Oluştur: `kabuk/yurt-kabuk/src/durum.rs`
- Oluştur: `kabuk/yurt-kabuk/src/ayar.rs`

**Arayüzler:**
- Üretir:
  ```rust
  // gorunum
  pub const TAMGA_YUKSEKLIK_DP: f32 = 36.0; pub const TAMGA_KENAR_DP: f32 = 8.0; pub const TAMGA_KOSE_DP: f32 = 12.0;
  pub const TAMGA_IC_BOSLUK_DP: f32 = 8.0; pub const YURT_SIMGESI_PX: f32 = 22.0; pub const MENU_ARALIK_DP: f32 = 8.0;
  pub struct Renkler { pub zemin: u32, pub yazi: u32, pub mavi: u32, pub koyu_mavi: u32, pub seftali: u32 }
  pub fn renkler(koyu: bool) -> Renkler;
  pub fn cam_opakligi(koyu: bool, bulanik: bool) -> f32;   // 0.65 / 0.75 / 0.92
  pub fn yurt_simgesi_yeri() -> (f32, f32, f32);           // (x, y, boyut) dp, ekranın sol üstünden
  pub fn menu_yeri() -> (f32, f32);                        // Yula menüsünün sol üst köşesi, dp
  // durum
  pub enum YulaDurumu { Acik, Kapali }
  pub fn soket_yolu() -> std::path::PathBuf;               // $XDG_RUNTIME_DIR/yurt/tamga.sock
  pub struct DurumDinleyici { … }   // Tamga tarafı
  impl DurumDinleyici { pub fn dinle(yol: &std::path::Path) -> std::io::Result<(DurumDinleyici, std::sync::mpsc::Receiver<YulaDurumu>)>; }
  pub struct DurumYayini { … }      // Yula tarafı
  impl DurumYayini { pub fn yeni(yol: std::path::PathBuf) -> DurumYayini; pub fn bildir(&mut self, durum: YulaDurumu); }
  // ayar
  pub enum Gorunum { Kutu, TamEkran, Menu }                // Default: Kutu
  pub fn ayar_yolu() -> std::path::PathBuf;                // $XDG_CONFIG_HOME/yurt/yula.toml, yoksa ~/.config/yurt/yula.toml
  pub fn gorunumu_oku(yol: &std::path::Path) -> (Gorunum, Option<String>);   // ikincisi günlüğe yazılacak uyarı
  ```
- Kanal sözleşmesi: Tamga soketi dinler (eski soket dosyası varsa ve kimse dinlemiyorsa silip yeniden açar). Yula
  bağlanır ve her değişiklikte bir satır yazar: `acik\n` ya da `kapali\n`; bağlanınca önce o anki durumu yazar.
  Bağlantı koparsa (Yula çöktü) Tamga `Kapali` yayar. Tamga yoksa Yula sessizce devam eder ve bir sonraki
  `bildir`'de yeniden bağlanmayı dener.
- `yurt_simgesi_yeri()` = `(TAMGA_KENAR_DP + TAMGA_IC_BOSLUK_DP, TAMGA_KENAR_DP + (TAMGA_YUKSEKLIK_DP - YURT_SIMGESI_PX) / 2, YURT_SIMGESI_PX)`
  (22 px simge 1x ölçekte 22 dp sayılır); `menu_yeri()` = `(TAMGA_KENAR_DP, TAMGA_KENAR_DP + TAMGA_YUKSEKLIK_DP + MENU_ARALIK_DP)` = `(8, 52)`.

- [ ] **Adım 1: Başarısız testleri yaz.**
  - `gorunum`: `cam_opakligi(true, true) == 0.65`, `(false, true) == 0.75`, `(true, false) == 0.92`;
    `menu_yeri() == (8.0, 52.0)`; `renkler(true).zemin == 0x2B2420`, `renkler(true).mavi == 0x41B4CE`.
  - `durum` (geçici klasörde soket): `yayin_dinleyiciye_ulasir` (`Acik` sonra `Kapali` sırayla gelir);
    `baglanan_once_su_anki_durumu_yazar`; `yula_kopunca_kapali_gelir` (yayın düşürülünce 1 sn içinde `Kapali`);
    `tamga_yokken_bildir_panik_yapmaz`; `eski_soket_dosyasi_temizlenir`; `tamga_sonradan_gelince_yeniden_baglanir`.
  - `ayar`: dosya yok → `(Kutu, None)`; `gorunum = "tam-ekran"` → `TamEkran`; `"menu"` → `Menu`; `"kutu"` → `Kutu`;
    `gorunum = "yuvarlak"` → `(Kutu, Some(uyarı))`, uyarı `"yuvarlak"`ı içerir; bozuk TOML → `(Kutu, Some(_))`;
    `gorunum` anahtarı yok → `(Kutu, None)`.
- [ ] **Adım 2:** Çalıştır: `cargo test -p yurt-kabuk gorunum durum ayar`. Beklenen: FAIL.
- [ ] **Adım 3:** Uygula; testler geçsin. Şeftali vurgunun değeri tasarım çizgisinde sayıyla yoksa
  `Tasarım/tasarim-cizgisi/` içinde ara; bulunamazsa `0xE8A27C` kullan ve deftere "Ruling" olarak yaz.
- [ ] **Adım 4:** Görev sonu kapısı; commit: `yurt-kabuk: görünüm değerleri, Yula durum kanalı ve ayar dosyası`.

### Task 5 (Görev 5): Tamga

**Dosyalar:**
- Oluştur: `kabuk/tamga/Cargo.toml` (ikili `tamga`; `kompoz` özellikleri en az `resources`), `kabuk/tamga/src/main.rs`,
  `kabuk/tamga/src/lib.rs`, `kabuk/tamga/src/saat.rs`, `kabuk/tamga/src/liste.rs`
- Kopyala: `Tasarım/marka/ikon/svg/yurt-ikon-currentColor-22.svg` → `kabuk/tamga/varliklar/yurt-ikon.svg`

**Arayüzler:**
- Tüketir: Görev 2 (`baglan`, `PencereListesi`, `Komut`), Görev 3 (`uygulamalari_oku`, `pencerenin_uygulamasi`,
  `simge_yolu`), Görev 4 (`gorunum`, `DurumDinleyici`).
- Üretir: `pub fn saat_metni(t: &jiff::civil::DateTime) -> String`;
  `pub enum DugmeBicimi { Tam { baslik_genisligi_dp: f32 }, YalnizSimge }`;
  `pub fn dugme_bicimi(kullanilabilir_dp: f32, pencere_sayisi: usize) -> DugmeBicimi`.

- [ ] **Adım 1: Başarısız testleri yaz.**
  - `saat_metni`: 2026-12-29 14:32 → `"Sal 29 Ara · 14:32"`; 2027-01-03 09:05 → `"Paz 3 Oca · 09:05"`. Gün adları
    Paz Pzt Sal Çar Per Cum Cmt; ay adları Oca Şub Mar Nis May Haz Tem Ağu Eyl Eki Kas Ara.
  - `dugme_bicimi`: düğme başına en geniş başlık 160 dp, en dar başlıklı düğme 48 dp başlık, simge + boşluklar 36 dp,
    düğmeler arası 4 dp: `dugme_bicimi(1000.0, 3)` → `Tam { 160.0 }`; `dugme_bicimi(300.0, 3)` → `Tam` ve başlık
    genişliği 160'tan küçük, 48'den büyük ya da eşit (≈61); `dugme_bicimi(400.0, 20)` → `YalnizSimge`;
    `dugme_bicimi(0.0, 0)` panik yapmaz.
- [ ] **Adım 2:** Çalıştır: `cargo test -p tamga`. Beklenen: FAIL. Sonra uygula; geçsin.
- [ ] **Adım 3: Pencere.** `main.rs`: `App::new("Tamga").id("org.yurt.Tamga")`. Tek pencere:
  `Window(undecorated = true, transparent = true, backdrop = WindowBackdrop::Blur, layer = Some(WindowLayer(anchor =
  LayerAnchor::Top, level = LayerLevel::Top, keyboard = LayerKeyboard::None, reserve_space = true, margin =
  TAMGA_KENAR_DP.dp())), state = remember_window_state(size = DpSize(1280.dp(), TAMGA_YUKSEKLIK_DP.dp())))`. Genişliği `Top` bağı
  belirler (compositor şeridi ekran eksi iki yandaki 8 dp kadar gerer); 1280 dp yalnızca layer-shell'siz düz pencerede
  kullanılır.
  Köşe yarıçapı 12 dp (pencerenin `cornerRadius`'u), zemin `renkler(koyu).zemin` ile `cam_opakligi(koyu,
  LocalWindowBackdrop.current().is_blurred())`. Tema sistemin açık/koyu tercihinden; okunamazsa koyu.
- [ ] **Adım 4: İçerik** (soldan sağa, iç boşluk 8 dp): Yurt simgesi (22 px, `SvgPainter`, rengi `yazi`, Yula açıkken
  `mavi`); tıklanınca `yula` komutunu bağımsız süreç olarak çalıştırır (`yurt_kabuk::uygulamalar::baslat` ile aynı
  yol; `PATH`'te yoksa yanındaki `target` ikilisini değil, `PATH`'i kullanır ve hatayı günlüğe yazar). Pencere
  düğmeleri: simge (uygulamanın simgesi, yoksa uygulamanın renkli karesi üstünde baş harf; renk `uygulama_kimligi`'nden
  sabit bir karma ile tasarım renklerinden seçilir), başlık (`dugme_bicimi`'ne göre kısaltılmış, üç nokta); etkin
  düğme açık zeminli (`yazi` %16) ve altında 2 dp mavi çizgi; küçültülmüş düğme %55 opak. Tıklama `tiklama_komutu`.
  En sağda `saat_metni`, bir sonraki dakika başında güncellenir (zamanlayıcı dakikada bir, saniye başına değil).
- [ ] **Adım 5: Olayların arayüze akışı.** `baglan()`'ın `Receiver<Olay>`'ı ve `DurumDinleyici`'nin alıcısı
  `LaunchedEffect` içinde döngüyle okunur: her tur `with_context_background(Dispatchers::IO, …)` içinde bloklayarak
  bir olay alır, arayüz iş parçacığında `PencereListesi::uygula` ile duruma işler (Raf'ın `desktop.rs`'indeki düzen).
  Zamanlayıcıyla yoklama yok. Uygulama listesi açılışta bir kez ve pencere listesinde tanınmayan bir `app_id` görülünce
  arka planda yeniden okunur.
- [ ] **Adım 6: Başsız ekran görüntüsü.** `env -u WAYLAND_DISPLAY -u DISPLAY YURT_ORNEK_PENCERELER=1 KOMPOZ_HEADLESS=1
  KOMPOZ_SCRIPT="wait 30; shot /tmp/claude-1000/s/707336260142/scratchpad/tamga-ornek.png; quit" cargo run -p tamga`;
  aynısı `YURT_ORNEK_PENCERELER=cok` ile `tamga-cok.png`. Beklenen: ikisi de oluşur; ilkinde Raf vurgulu, Sergi soluk;
  ikincisinde şerit dışına taşma yok. Görüntü yolları rapora yazılır (yönetici bakar).
- [ ] **Adım 7:** Görev sonu kapısı; commit: `Tamga: yüzen üst panel, pencere listesi ve saat`.

### Task 6 (Görev 6): Yula

**Dosyalar:**
- Oluştur: `kabuk/yula/Cargo.toml` (ikili `yula`; `kompoz` özellikleri en az `resources`, `single-instance`),
  `kabuk/yula/src/main.rs`, `kabuk/yula/src/lib.rs`, `kabuk/yula/src/secim.rs`, `kabuk/yula/src/gorunumler.rs`

**Arayüzler:**
- Tüketir: Görev 3 (`uygulamalari_oku`, `uygulama_klasorleri`, `ara`, `baslat`, `simge_yolu`), Görev 4
  (`gorunum`, `DurumYayini`, `gorunumu_oku`, `ayar_yolu`).
- Üretir: `pub struct Secim { … }` (arama metni ve seçili sıra):
  `pub fn yaz(&mut self, metin: String)`, `pub fn asagi(&mut self, sayi: usize)`, `pub fn yukari(&mut self)`,
  `pub fn secili(&self, sayi: usize) -> Option<usize>`, `pub fn temizle(&mut self)`.

- [ ] **Adım 1: Başarısız testleri yaz** (`secim`): yazınca seçim 0'a döner; `asagi` son elemanda durur (sarmaz);
  `yukari` 0'da durur; liste boşsa `secili` `None`; `temizle` metni ve seçimi sıfırlar; 3 elemanlıyken seçim 2'deyken
  liste 1 elemana inerse `secili(1) == Some(0)`.
- [ ] **Adım 2:** Çalıştır: `cargo test -p yula`; FAIL; uygula; geçsin.
- [ ] **Adım 3: Tek kopya ve hızlı yol.** `main.rs`'in ilk işi `kompoz_single_instance::claim("org.yurt.Yula",
  …)` çağrısıdır, KompozR uygulaması kurulmadan önce. `Claim::HandedOver` ise süreç hemen 0 ile çıkar.
  `Claim::First` ise uygulama `App::new("Yula").id("org.yurt.Yula")` ile kurulur (aynı kimliği ikinci kez talep
  etmeyecek biçimde; `single_instance(true)` ilk talebi tekrarlıyorsa kullanılmaz, gelen ikinci kopyalar
  `SecondInstanceHandler` ile dinlenir). İlk başlatmada Yula görünür açılır; her ikinci kopya iletisi aç/kapa yapar.
  Ölçüm: Yula açıkken `time yula` 100 ms'nin altında dönmeli; rapora süre yazılır.
- [ ] **Adım 4: Pencereler (Ruling, aşağıda).** Kapalıyken Yula'nın hiç penceresi yoktur; açılınca:
  - `Kutu` ve `Menu`: önce bir "yakalayıcı" pencere: `layer = WindowLayer(anchor = Fill, level = Overlay, keyboard =
    None)`, `transparent = true`, backdrop yok, içerik saydam ve tıklanınca Yula kapanır. Sonra kutu penceresi:
    `transparent = true`, `backdrop = Blur`, köşe 14 dp, `keyboard = Exclusive`, `level = Overlay`;
    `Kutu`'da `anchor = Center`, genişlik ekranın %52'si (en az 520 dp), yükseklik içerik kadar en fazla ekranın %70'i;
    `Menu`'de `anchor = TopLeft`, `margin` ile `menu_yeri()` (8, 52) konumunda, genişlik 320 dp, en fazla ekranın %60'ı.
  - `TamEkran`: tek pencere, `anchor = Fill`, `level = Overlay`, `keyboard = Exclusive`, `backdrop = Blur`,
    zemin koyu cam; arama üstte ortada (genişlik %44), altında ızgara; ızgaranın boş alanına tıklamak kapatır.
  - Layer'ın `margin`'i her kenara uygulandığı için `Menu`'nün sol ve üst boşluğunun ikisi de 8 dp olamaz; KompozR'ın
    `WindowLayer`'ında kenara göre ayrı boşluk yoksa `Menu` kutusu `TopLeft`'e `margin = 8 dp` ile yerleşir ve üstten ek
    44 dp boşluğu kutunun kendi içinde saydam bir dolgu olarak taşır (dolgu tıklanınca kapatır). Hangisi yapıldıysa
    rapora yazılır.
- [ ] **Adım 5: İçerik ve davranış** (belge §8): arama kutusu odakta, mavi 1.5 dp çerçeve, yer tutucu
  "Uygulama ara…"; `ara()` sonucu; ilk sonuç seçili (şeftali zemin %28); oklar `Secim`'i taşır (`Kutu`/`TamEkran`'da
  sağ/sol bir, aşağı/yukarı bir satır; `Menu`'de aşağı/yukarı); Enter ya da tıklama `baslat` ve kapatır; Esc
  (`on_close_request`) kapatır; boş sonuçta "Uygulama bulunamadı". Izgara: `Kutu` 6 sütun, simge 48 dp; `TamEkran`
  simge 64 dp, sütun sayısı genişlik / 120 dp (en az 4); `Menu` satır başına simge 24 dp ve ad. Kapanınca `Secim::temizle`.
  `baslat` hata verirse Yula açık kalır ve hata günlüğe yazılır.
- [ ] **Adım 6: Ayar ve durum.** Her açılışta `gorunumu_oku(&ayar_yolu())`; uyarı varsa günlüğe bir kez. Uygulama
  listesi her açılışta arka planda yeniden okunur (klasörlerin değişiklik zamanı aynıysa önceki liste kullanılır);
  böylece yeni kurulan uygulama Yula yeniden başlatılmadan görünür. Açılıp kapandıkça `DurumYayini::bildir`.
- [ ] **Adım 7: Başsız ekran görüntüleri.** Testdata'daki uygulamalarla (`XDG_DATA_DIRS=kabuk/yurt-kabuk/testdata`),
  `XDG_CONFIG_HOME` geçici bir klasöre ve `yula.toml` sırayla üç değere ayarlanarak: `env -u WAYLAND_DISPLAY -u
  DISPLAY KOMPOZ_HEADLESS=1 KOMPOZ_SCRIPT="wait 30; shot /tmp/claude-1000/s/707336260142/scratchpad/yula-<değer>.png;
  quit" cargo run -p yula`. Beklenen: üç görüntü; rapora yolları.
- [ ] **Adım 8:** Görev sonu kapısı; commit: `Yula: üç görünümlü başlatıcı`.

**Ruling (plan yazarı):** Belge §8 "tek, tam ekran saydam pencere, bulanıklık yalnızca kutuda" diyor. KompozR'ın
bulanıklığı her zaman pencerenin tamamına uygulanıyor (`kompoz-ui/src/window/backdrop.rs`); tek pencereyle kutu
görünümünde bütün ekran bulanırdı. Bu yüzden `Kutu` ve `Menu` iki pencereyle yapılır: bulanıklıksız tam ekran bir
yakalayıcı ve onun üstünde bulanık kutu. Belgenin istediği iki şey korunur: dışarı tıklamak her görünümde kapatır,
bulanıklık yalnızca kutuda. Yanlışsa bedeli: yakalayıcının kutunun üstüne çıktığı bir compositor'da kutu
tıklanamaz; Görev 7'nin denemesi bunu yakalar.

### Task 7 (Görev 7): Belgeler ve iç içe cosmic-comp denemesi

**Dosyalar:**
- Değiştir: `BENIOKU.md` (Tamga ve Yula'yı derleme ve çalıştırma, `yula.toml`, Super kısayolunun elle kurulması)
- Değiştir: `Tasarım/sistem/2026-12-29-tamga-ve-yula-tasarimi.md` (yalnızca §10'un altına "Deneme sonuçları" bölümü)

- [ ] **Adım 1:** BENIOKU'ya ekle: `cargo build --release -p tamga -p yula`; iç içe cosmic-comp'ta `XDG_CURRENT_DESKTOP=Yurt
  tamga &` ve `yula`; `~/.config/yurt/yula.toml` ve üç değeri; Super kısayolunun cosmic ayarlarında `yula` komutuna
  bağlanması (yolu yöneticinin denemesinden; Plan 5 bunu oturum paketine taşıyacak).
- [ ] **Adım 2 (yönetici):** İç içe cosmic-comp'ta belge §10'daki sekiz maddeyi dene; her birinin sonucunu "Deneme
  sonuçları"na yaz (geçti / kaldı ve ne gördün). Kalan madde varsa ilgili görevin uygulayıcısına düzeltme turu açılır.
- [ ] **Adım 3:** Commit: `Tamga ve Yula: BENIOKU ve deneme sonuçları`.
