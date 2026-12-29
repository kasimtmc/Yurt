# Plan 4: paketler ve yerel depo — uygulama planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Amaç:** İlk ISO'ya girecek sekiz paket temiz bir Arch ortamında derlenir ve `depo/x86_64/yurt.db` yerel pacman
deposunda toplanır.

**Mimari:** `devtools`'un temiz ortamı (`~/yurt-derleme/chroot`) bir kez kurulur. Uygulamalar (Tamga ve Yula dahil)
uygulamaların kendi yayın akışıyla paketlenir: KompozR paketleyicisi ortamın içinde `.tar.gz` ve AUR PKGBUILD'ini
üretir, `makechrootpkg` o klasörden `<ad>-bin` paketini yapar. `yurt-oturum` ve `yurt-marka` elle yazılmış
PKGBUILD'ler. Hepsini `betikler/paketleri-derle` sürer.

**Araçlar:** bash, devtools (`mkarchroot`, `arch-nspawn`, `makechrootpkg`), `repo-add`, `namcap`, KompozR
paketleyicisi (`cargo xtask tool install`, `cargo xtask package linux --aur`).

**Tasarım belgesi:** `Tasarım/sistem/2026-12-29-paketler-ve-yerel-depo-tasarimi.md` (üst belge:
`Tasarım/sistem/2026-12-28-ilk-iso-tasarimi.md`).

## Genel kısıtlar

- Derleme yalnızca temiz Arch ortamında. Bu makinenin `makepkg.conf`'u (`-march=native`, `target-cpu=native`) hiçbir
  pakete girmez.
- `sudo` gerektiren her komutu **Kasım çalıştırır** (ortam kurulumu, `arch-nspawn`, `makechrootpkg`). Uygulayıcı
  komutu hazırlar, Kasım'a verir, çıktıyı günlükten okur. Uygulayıcı `sudo` yapılandırmasına dokunmaz.
- Kaynak commit edilmiş hâlidir: her depo dalından `~/yurt-derleme/kaynak/<ad>` altına klonlanır.
  - Yurt: `/mnt/Data/Project Yurt`, dal `marka-ve-acilis`.
  - Raf: `/mnt/Data/Projects/FileManager`, dal `yurt-cerceve`, `app/Cargo.toml`.
  - Tını: `/mnt/Data/Projects/Player`, dal `yurt-cerceve`, `app/Cargo.toml`.
  - Sergi: `/mnt/Data/Projects/Gallery`, dal `yurt-cerceve`, `app/Cargo.toml`.
  - Konrul: `/mnt/Data/Projects/AirLink`, dal `yurt-cerceve`, `app-rs/Cargo.toml`.
- KompozR paketleyicisi KompozR `cf7a2cda6a7c06d68b2d2f839972f95b9dbb33f8`'den çalışır (GitHub'dan klonlanır).
- Ağ açık: Arch paketleri, crate'ler, KompozR ve paketleyicinin aracı indirilebilir (Kasım onayladı, 29.12.2026).
  Bunların dışında bir şey indirilecekse önce Kasım'a sorulur.
- Paket adları: `tamga-bin`, `yula-bin`, `konrul-bin`, `sergi-bin`, `tini-bin`, `raf-bin` (paketleyicinin
  verdiği), `yurt-oturum`, `yurt-marka`. Yurt paketlerinin sürümü `0.1.0`, `pkgrel=1`.
- Depo `depo/x86_64/` (Yurt deposunun kökünde) ve derleme klasörü git'e girmez.
- `namcap`: hata derlemeyi durdurur; uyarılar `depo/namcap.txt`'ye yazılır.
- Commit kuralı: `betikler/` ve `paketler/` sistem işi, `Co-Authored-By: Claude` satırı olabilir. `kabuk/`
  (Tamga, Yula) görsel sistem bileşeni, satır yok. Push yok; uygulama depolarına commit yok.
- Silmek gerekirse `gio trash`.

## Dikkat edilecekler

1. Bir uygulamanın `yurt-cerceve` dalında commit edilmemiş değişiklik varken derleme: pakete girmemeli. Betik
   kaynağın hangi commit'ten alındığını günlüğe yazar (Görev 5).
2. Aynı sürümle ikinci derleme: `repo-add` eskisinin yerine yenisini koymalı, depoda iki kopya kalmamalı
   (`repo-add -R`, Görev 6).
3. Tını'nın libmpv'si ve Raf'ın dosya simgeleri: AUR paketinin `depends`'i sistemden ister. ISO'da kurulu olmaları
   için bu bağımlılıklar paketin bilgisinde görünmeli (Görev 5 denetimi).
4. Tamga panel; masaüstü girdisi Yula'nın listesinde görünmemeli (Görev 4).
5. cosmic-comp ayarı yeni kullanıcıda da geçerli olmalı: kullanıcının `~/.config`'i boşken odak çizgisi kapalı
   (Görev 2'nin denemesi).

---

### Görev 1: Temiz ortam ve betik iskeleti

**Dosyalar:**
- Oluştur: `betikler/ortam-kur` (çalıştırılabilir), `betikler/paketleri-derle` (çalıştırılabilir, iskelet)
- Değiştir: `.gitignore` (`depo/` satırı)

**Arayüz:**
- `betikler/ortam-kur`: `~/yurt-derleme/chroot/root` yoksa `mkarchroot` ile kurar (`base-devel git rust namcap`);
  varsa `arch-nspawn … pacman -Syu`. Kasım `sudo` ile çalıştırır. Önce `devtools` kurulu mu bakar, değilse
  `sudo pacman -S devtools` demesini söyleyip çıkar.
- `betikler/paketleri-derle [ad…]`: ad yoksa hepsi, sırası: `yurt-marka tamga yula yurt-oturum raf tini sergi konrul`.
  Ortak değişkenler: `YURT=<Yurt deposu kökü>`, `DERLEME=$HOME/yurt-derleme`, `DEPO=$YURT/depo/x86_64`,
  günlük `$DERLEME/gunluk/<ad>.log`.

- [ ] **Adım 1:** `bash -n` ve `shellcheck` (kuruluysa) iki betikte temiz.
- [ ] **Adım 2:** Kasım çalıştırır: `sudo pacman -S devtools`, sonra `sudo betikler/ortam-kur`. Beklenen:
  `~/yurt-derleme/chroot/root/usr/bin/makepkg` var; `sudo arch-nspawn ~/yurt-derleme/chroot/root cargo --version`
  bir sürüm basar.
- [ ] **Adım 3:** Commit.

### Görev 2: yurt-oturum

**Dosyalar:**
- Oluştur: `paketler/yurt-oturum/PKGBUILD`, `paketler/yurt-oturum/yurt-oturum` (betik),
  `paketler/yurt-oturum/yurt.desktop`, `paketler/yurt-oturum/cosmic/` (cosmic-comp ayar dosyaları)

**Arayüz:**
- `/usr/bin/yurt-oturum`: `XDG_CURRENT_DESKTOP=Yurt`, `XDG_SESSION_DESKTOP=yurt` koyar, cosmic-comp'u başlatır;
  Wayland soketi hazır olunca `tamga` ve `yula`'yı (arka planda bekleyen hâliyle) başlatır.
- `/usr/share/wayland-sessions/yurt.desktop`: `Exec=yurt-oturum`, `DesktopNames=Yurt`.
- cosmic-comp ayarları: `com.system76.CosmicComp/v1/active_hint` = `false`, döşeme kapalı (`autotile` = `false`),
  Super tuşu `yula`'yı açar (cosmic kısayol ayarı). Yeri: cosmic-config'in sistem varsayılanlarını okuduğu
  `/usr/share/cosmic/<kimlik>/v1/<anahtar>`. Uygulayıcı önce iç içe cosmic-comp'ta `XDG_DATA_DIRS` ile bu yerin
  okunduğunu dener; okunmuyorsa `/etc/skel/.config/cosmic/` kullanır ve tasarım belgesi §5'e hangisini seçtiğini
  yazar.
- `depends=(cosmic-comp tamga-bin yula-bin)`, `arch=(any)`.

- [ ] **Adım 1:** Deneme (Dikkat 5): boş bir `XDG_CONFIG_HOME` ile, ayarlar seçilen yerden okunarak iç içe
  cosmic-comp başlatılır, içinde bir pencere açılır. Odak çizgisi yok, pencere döşenmiyor (iki pencere üst üste
  binebiliyor). Önce ayar dosyaları yokken çizginin göründüğünü gör (kırmızı), sonra dosyalarla kaybolduğunu (yeşil).
- [ ] **Adım 2:** `paketleri-derle yurt-oturum` için `makechrootpkg` yolu (Kasım `sudo` ile). `yurt-oturum`, Tamga
  ile Yula'ya bağlı olduğundan bu adım Görev 4'ten sonra yapılır; o zamana kadar `namcap PKGBUILD` ve `makepkg
  --printsrcinfo` temiz.
- [ ] **Adım 3:** Commit.

### Görev 3: yurt-marka

**Dosyalar:**
- Oluştur: `paketler/yurt-marka/PKGBUILD`

**Arayüz:**
- Kaynak: Yurt klonu. Kurduğu yerler:
  - `Tasarım/marka/logo/svg/*.svg` ve `png/*` → `/usr/share/yurt/logo/`
  - `Tasarım/marka/ikon/` → `/usr/share/icons/hicolor/<boy>/apps/yurt.png` ve `scalable/apps/yurt.svg`
  - `Tasarım/duvar-kagitlari/` içindeki görseller → `/usr/share/backgrounds/yurt/` (dosya adları ASCII'ye çevrilir,
    boşluksuz)
- Animasyon kareleri: depoda PNG kare dizisi yok (yalnızca HTML, SVG, MP4). Plan 6 üretecek; bu pakete girmez
  (tasarım belgesi §5'e not).
- `arch=(any)`, `license=` Kasım seçene kadar `custom` (tasarım belgesinde lisans açık işi, DEVIR madde 5 ve 11).

- [ ] **Adım 1:** `paketleri-derle yurt-marka` (Kasım `sudo` ile). Beklenen: `depo/x86_64/yurt-marka-0.1.0-1-any.pkg.tar.zst`,
  `namcap` hatasız, `tar -tf` listesinde `usr/share/backgrounds/yurt/` ve `usr/share/icons/hicolor/scalable/apps/yurt.svg`.
- [ ] **Adım 2:** Commit.

### Görev 4: Uygulama paketleme yolu, Tamga ve Yula

**Dosyalar:**
- Değiştir: `betikler/paketleri-derle` (`uygulama_paketle` işlevi)
- Değiştir: `kabuk/tamga/Cargo.toml`, `kabuk/yula/Cargo.toml` (`[package.metadata.kompoz]`)

**Arayüz:**
- `uygulama_paketle <ad> <kaynak-depo> <dal> <manifest-yolu>`:
  1. `$DERLEME/kaynak/<ad>`'a `git clone --branch <dal> --single-branch` (varsa `fetch` + `reset --hard origin/<dal>`);
     commit kimliği günlüğe.
  2. `$DERLEME/kompozr`'a KompozR, `cf7a2cda6a7c06d68b2d2f839972f95b9dbb33f8`.
  3. `arch-nspawn` içinde root olmayan kullanıcıyla, `$DERLEME` bağlanarak: `cargo xtask tool install`, sonra
     `cargo xtask package linux --manifest-path <kaynak>/<manifest> --aur --out $DERLEME/cikti/<ad>`
     (yalnızca AUR; öbür biçimler `--no-…` ile kapalı).
  4. `makechrootpkg -c -r $DERLEME/chroot` `cikti/<ad>/<ad>-<sürüm>-linux-x86_64-aur/` içinde; paket `$DEPO`'ya.
- Tamga ve Yula bildirimleri Sergi'ninkine benzer (`app/Cargo.toml` örneği): `name`, `id` (`dev.yurt.tamga`,
  `dev.yurt.yula`), `summary`, `maintainer` (uygulamalardakiyle aynı), `icons`, `categories`. Tamga'nın masaüstü
  girdisi gizli (paketleyici destekliyorsa `NoDisplay=true`; desteklemiyorsa uygulayıcı yazar ve not eder).

- [ ] **Adım 1:** `paketleri-derle tamga yula` (Kasım `sudo` ile). Beklenen: `tamga-bin-0.1.0-1-x86_64.pkg.tar.zst`,
  `yula-bin-…`; `namcap` hatasız.
- [ ] **Adım 2:** Denetim: `readelf -A` ya da `objdump` ile ikilide AVX-512/`native`'e özgü bir şey yok; daha basit
  denetim: `strings usr/bin/tamga | grep -c target-cpu=native` 0. `tar -tf` listesinde `usr/bin/tamga`,
  `usr/share/applications/dev.yurt.yula.desktop`; Tamga'nın girdisinde `NoDisplay=true` (Dikkat 4).
- [ ] **Adım 3:** Görev 2'nin Adım 2'si: `paketleri-derle yurt-oturum`.
- [ ] **Adım 4:** Commit (iki commit: `betikler/` satırlı, `kabuk/` satırsız).

### Görev 5: Dört uygulama

**Dosyalar:**
- Değiştir: `betikler/paketleri-derle` (dört uygulamanın satırları, Genel kısıtlardaki depo, dal ve manifest)

- [ ] **Adım 1:** `paketleri-derle raf tini sergi konrul` (Kasım `sudo` ile). Beklenen dört `-bin` paketi, `namcap`
  hatasız.
- [ ] **Adım 2:** Denetim (Dikkat 1, 3): günlükte her uygulamanın commit'i `yurt-cerceve`'nin ucuyla aynı
  (Raf `843ec66`, Tını `cecad5b`, Sergi `9309cf9`, Konrul `0cb11ad` ya da sonrası); `pacman -Qip` çıktısında
  Tını'nın bağımlılıklarında `mpv`; her paketin masaüstü girdisi uygulamanın yayın paketindekiyle aynı adda.
- [ ] **Adım 3:** Commit.

### Görev 6: Depo, tam derleme ve belgeler

**Dosyalar:**
- Değiştir: `betikler/paketleri-derle` (`repo-add -R $DEPO/yurt.db.tar.zst`, namcap uyarıları `depo/namcap.txt`)
- Değiştir: `BENIOKU.md` (paketleri derleme bölümü), tasarım belgesi §7'ye sonuç

- [ ] **Adım 1:** `paketleri-derle` (hepsi, Kasım `sudo` ile) iki kez üst üste. Beklenen: ikinci çalıştırmadan sonra
  depoda her paketten tek dosya (Dikkat 2).
- [ ] **Adım 2:** Depo okunuyor: geçici bir pacman ayarıyla (`[yurt] Server = file://$YURT/depo/x86_64`, kendi
  `--dbpath`'i, root gerekmez) `pacman -Sl yurt` sekiz paketi listeler.
- [ ] **Adım 3:** BENIOKU'ya "Paketleri derlemek" bölümü (iki komut: `ortam-kur`, `paketleri-derle`); tasarım
  belgesine sonuç; Kasım'a bildirim. Commit.
