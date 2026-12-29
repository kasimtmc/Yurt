# Yurt: paketler ve yerel depo (Plan 4)

29 Aralık 2026. Kasım'ın onayını bekliyor. Üst belge: `2026-12-28-ilk-iso-tasarimi.md` (§6, §8, §10, §11).

## 1. Amaç

İlk ISO'ya girecek her şey pacman paketi olur ve tek bir yerel pacman deposunda toplanır. Plan 5'in archiso profili
bu depoyu `file://` ile kullanır. Paketler tek komutla yeniden üretilebilir olmalı.

## 2. Verilmiş kararlar

| Karar | Kim, ne zaman |
|---|---|
| Paketler bu bilgisayarın CachyOS ortamında değil, **temiz bir Arch ortamında** derlenir (Arch'ın `devtools`'u, `extra-x86_64-build` / `makechrootpkg`). Böylece paketler ISO'nun Arch kitaplıklarına uyar ve `target-cpu=native` gibi bu makineye özgü ayarlar paketlere girmez | Kasım, 29.12.2026 |
| cosmic-comp yamasız kalır. Turkuaz odak çerçevesi `active_hint = false` ayarıyla kapanıyor (üst belge §11 eki) | Deneme, 29.12.2026 |
| Paketler imzalanmaz, depo yayımlanmaz (ISO yalnızca Kasım için) | Kasım, 28.12.2026 |

## 3. Hedefler, hedef olmayanlar, karşı hedefler

**Hedefler**
- Paketler: `tamga`, `yula`, `konrul`, `sergi`, `tini`, `raf`, `yurt-oturum`, `yurt-marka`.
- Yerel depo: `depo/x86_64/yurt.db` (`repo-add`), Yurt deposunun içinde ama git'e girmez (`.gitignore`).
- Tek betik: `betikler/paketleri-derle` her paketi temiz ortamda derler ve depoya ekler; tek paket adıyla
  çağrılınca yalnızca onu.
- Her paket Arch'ın `namcap` denetiminden hatasız geçer (uyarılar rapora yazılır, derlemeyi durdurmaz).

**Hedef olmayanlar**
- archiso profili, otomatik giriş, ISO üretimi (Plan 5). Plymouth teması (Plan 6).
- Yamalı cosmic-comp. cosmic-comp Arch'ın `extra` deposundan olduğu gibi gelir.
- AUR'a yükleme, paket imzası.
- `yurt-ikonlar` ayrı paket olarak (coolicons hangi uygulamada nasıl kullanılıyor belli olunca; şimdilik simgeler
  uygulamaların içinde).

**Karşı hedefler**
- Paketlerin bu makineye bağlı kalması: CachyOS kitaplıklarına ya da bu işlemciye göre derlenmiş bir ikili.
- Paketlerin uygulamaların kendi yayın paketlerinden (KompozR paketleyicisinin .deb, .rpm, AUR çıktısı) farklı bir
  dosya düzeni kurması: masaüstü girdisi, simge yolları ve MIME türleri aynı kalmalı.

## 4. Yaklaşımlar

**Derleme yeri** (Kasım seçti)
- **Temiz Arch ortamı (seçildi):** Paketler ISO ile aynı kitaplıklara karşı ve genel x86-64 için derlenir. `devtools`
  kurulumu ve Arch temel paketlerinin bir kez indirilmesi gerekir; ortamı kurmak `sudo` ister, Kasım yapar.
- Bu bilgisayarda, derleme ayarları genel x86-64'e çevrilerek: hiçbir şey kurulmaz, ama paketler CachyOS
  kitaplıklarına göre derlenmiş olur.

**Uygulama paketlerinin PKGBUILD'i** (Claude'un önerisi)
- **Uygulamaların kendi yayın akışı, temiz ortamın içinde (önerilen):** Uygulamaların CI'ı bugün iki adımda Arch
  paketi yapıyor (örnek: Sergi `.github/workflows/release.yml`, `linux` ve `arch` işleri): KompozR'ın paketleyicisi
  (`cargo xtask tool install`, sonra `cargo xtask package linux --manifest-path … --aur`) derler, `.tar.gz`'yi ve
  yanında AUR PKGBUILD'ini (`<ad>-<sürüm>-linux-x86_64-aur/PKGBUILD`, kaynağı o `.tar.gz`) yazar; sonra Arch'ta
  `makepkg` bundan `<ad>-bin` paketini yapar. Yurt aynısını temiz Arch ortamında yapar: paketleyici ortamın içinde
  (`arch-nspawn`, root olmayan kullanıcı) çalışır, paket `makechrootpkg` ile o klasörden yapılır. Masaüstü girdisi,
  simgeler, MIME, lisans ve sistem bağımlılıkları (`depends`) uygulamanın kendi yayın paketiyle birebir aynı olur.
- Elle PKGBUILD (`cargo build` + `install`): paketleyiciden bağımsız, ama masaüstü girdisi, simgeler, lisans ve
  bağımlılıklar Yurt'ta ayrıca yazılır ve uygulamalarla zamanla ayrışır.
- Paketleyicinin bu makinede ürettiği AUR paketini temiz ortamda yalnızca paketlemek: ikili CachyOS'ta derlenmiş
  olur, temiz ortam seçiminin amacına ters. Elendi.

## 5. Paketler

| Paket | Kaynak | İçerik |
|---|---|---|
| `tamga`, `yula` | Yurt deposu (`kabuk/`) | İkili, masaüstü girdisi (Yula'nın), simge. KompozR paketleyicisiyle, uygulamalar gibi |
| `konrul`, `sergi`, `tini`, `raf` | Her uygulamanın yerel deposu, `yurt-cerceve` dalı | KompozR paketleyicisinin AUR düzeni |
| `yurt-oturum` | Yurt deposu (`paketler/yurt-oturum/`) | `yurt-oturum` betiği (cosmic-comp'u, Tamga'yı ve Yula'yı başlatır), Wayland oturum dosyası (`/usr/share/wayland-sessions/yurt.desktop`, `DesktopNames=Yurt`), cosmic-comp ayarları (`active_hint = false`, serbest pencere, Yula kısayolu) |
| `yurt-marka` | Yurt deposu (`Tasarım/marka/`, `Tasarım/duvar-kagitlari/`) | Logo, duvar kağıtları (`/usr/share/backgrounds/yurt/`), açılış animasyonunun kareleri (Plan 6 kullanacak) |

- Uygulamalar `yurt-cerceve` dallarından paketlenir, çünkü Yurt çerçevesi orada. Dallar `main`'e girince (KompozR
  21. aşama etiketi) PKGBUILD'ler `main`'e ya da sürüm etiketine döner.
- Kaynak her zaman commit edilmiş hâldir: betik her depoyu (Yurt dahil, `marka-ve-acilis` dalı) dalından boşluksuz
  sabit bir derleme klasörüne klonlar (`~/yurt-derleme/kaynak/<ad>`); çalışma ağacındaki commit edilmemiş değişiklik
  pakete girmez. Paketleyici o klondan, temiz ortamın içinde çalışır.
- Paket adları paketleyicinin verdiği gibi kalır (`konrul-bin`, `sergi-bin`, …; Tamga ve Yula için de aynı yol)
  **(Claude'un kararı: uygulamaların kendi Arch paketiyle aynı ad)**. `yurt-oturum` ve `yurt-marka` elle yazılmış
  PKGBUILD'ler (`paketler/`), derleme yok.
- `yurt-oturum` çalışırken `tamga-bin`, `yula-bin` ve `cosmic-comp`'a bağlıdır. Yurt paketleri önce derlenir ve
  `makechrootpkg -I` ile ortama verilir; derleme sırası §7'deki gibi.
- cosmic-comp ayarları `/etc/skel/.config/cosmic/` altına mı, cosmic-comp'un sistem genelinde okuduğu bir yere mi
  gider: inşacı bakar, ikisinden çalışanı seçer (§8).

## 6. Ağ

- Temiz ortamın kurulumu Arch'ın temel paketlerini indirir (Kasım onayladı, 29.12.2026).
- Derleme sırasında cargo crate'leri, KompozR'ı (GitHub, `cf7a2cda`) ve paketleyicinin `kompoz` aracını
  (`cargo xtask tool install`) indirir; temiz ortamın ağı açıktır. Bu da temiz ortam seçiminin parçası; ilk
  derlemeden sonra cargo önbelleği derleme klasöründe kalır.

## 7. Sıra

1. Kasım `devtools`'u kurar ve temiz ortamı oluşturur (komutları plan verir; `sudo` ister).
2. `yurt-oturum` ve `yurt-marka` (derleme yok, en kolay).
3. `tamga` ve `yula`.
4. Dört uygulama.
5. `betikler/paketleri-derle` hepsini baştan üretir; `namcap` denetimi; depo oluşur.
6. Deneme: depo bu makinede geçici bir pacman ayarıyla okunabiliyor (`pacman -Sl yurt`), paketlerin dosya listeleri
   beklenen yerlerde. Kurulum denemesi Plan 5'in ISO'sunda.

## 8. İnşaya bırakılanlar

- Paketleyicinin hangi KompozR revizyonundan çalışacağı: uygulamaların bağlı olduğu `cf7a2cda` (v0.6.0'ın
  paketleyicisini içerir). Her uygulamanın `--manifest-path`'i (Sergi `app/Cargo.toml`, Konrul `app-rs/Cargo.toml`,
  ötekiler depolarında bakılır) ve Tamga ile Yula'nın paketleyici bildirimleri (`[package.metadata.kompoz]`)
  eksikse eklenmesi.
- cosmic-comp ayarlarının kurulduğu yer (§5).
- Betiğin dili: bash (Claude'un kararı; archiso ve devtools da bash).
- Paket sürümleri: uygulamalarda `VERSION` dosyası, Yurt paketlerinde çalışma alanının sürümü (`0.1.0`), `pkgrel` 1.

## 9. Sonuç (29 Aralık 2026)

Sekiz paket temiz Arch ortamında derlendi, `namcap`'ten hatasız geçti ve `depo/x86_64/yurt.db`'ye girdi. Betik iki kez
üst üste baştan çalıştı; ikincisinden sonra depoda her paketten tek dosya var. Depo bu makinede geçici bir pacman
ayarıyla okunuyor (`pacman -Sl yurt` sekizini listeliyor).

| Paket | Kaynak | Boyut |
|---|---|---|
| `yurt-marka` 0.1.0 | Yurt `marka-ve-acilis` | 16 MB |
| `yurt-oturum` 0.1.0 | Yurt `marka-ve-acilis` | 8 KB |
| `tamga-bin` 0.1.0 | Yurt `marka-ve-acilis` | 6,6 MB |
| `yula-bin` 0.1.0 | Yurt `marka-ve-acilis` | 7,0 MB |
| `raf-bin` 0.2.0 | FileManager `yurt-cerceve` 843ec66 | 13 MB |
| `tini-bin` 0.3.1 | Player `yurt-cerceve` cecad5b | 12 MB |
| `sergi-bin` 0.1.1 | Gallery `yurt-cerceve` 9309cf9 | 24 MB |
| `konrul-bin` 0.6.2 | AirLink `yurt-cerceve` af9ef5d | 20 MB |

Yolda çıkanlar:

- **Paketleyicinin yazmadıkları.** Betik ekliyor: Tamga'nın masaüstü girdisine `NoDisplay=true`; bütün uygulamalara
  `hicolor-icon-theme` (simgeler orada; `namcap` hata sayıyor); Konrul'a `libpipewire` (programın bağlı olduğu
  kütüphane); Sergi'ye isteğe bağlı `mpv` (videoları sistemdeki libmpv ile oynatıyor). KompozR liderine bildirilecek.
- **Tını mpv'ye bağlı değil.** KompozR'ın kendi çözücüleri ve GStreamer'la oynatıyor. mpv'yi Sergi kullanıyor; ISO
  kurmazsa Sergi video oynatamaz: Plan 5'in paket listesine.
- **Bildirimler.** Tamga ve Yula'ya paketleyici bilgileri (kimlik `org.yurt.*`, uygulamaların `App::id`'si), Yurt'un
  `Cargo.toml`'una depo adresi (paketleyicinin AppStream denetimi istiyor), Konrul'a simge (kendi Linux sürümünün
  `airlink.png`'si).
- **Ortamın kullanıcısı `builduser`.** `makechrootpkg` kopyada bu adı Kasım'ın uid'iyle açıyor; aynı uid'de başka bir
  ad olunca kopyadaki `sudo` parola istiyordu.
- **Dışarıdan kapatılan derleyiciler.** Büyük derlemelerde `rustc` süreçleri `SIGTERM` ile kapatıldı (derleme hatası
  yok, günlükte iz yok, `cargo` ayakta kalıyor). Ad taraması değil (`rustc` adlı boş bir süreç bir saat yaşadı); bellek
  baskısı en olası sebep (zram'da 12 GB takas, aynı anda başka KompozR derlemeleri). Betik aynı anda 6 derleyici
  çalıştırıyor (`YURT_DERLEME_ISI`) ve böyle biten bir paketlemeyi iki kez daha deniyor; son turda üç paket birer
  yeniden denemeyle geçti. Sebep bulunmadı.
- **Depo adresinde boşluk.** `file:///mnt/Data/Project Yurt/...`: okuma çalışıyor; ISO depoyu kendi içine kopyalayacak
  (Plan 5).
