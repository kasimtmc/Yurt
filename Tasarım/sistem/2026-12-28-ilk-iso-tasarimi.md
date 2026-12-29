# Yurt: ilk ISO tasarımı

28 Aralık 2026. Kasım'ın onayını bekliyor.

## 1. Amaç

Yurt, Kasım'ın KompozR ile yazdığı uygulamaların (Konrul, Sergi, Tını, Raf ve sonra gelecekler) tek bir tasarım
çizgisiyle bütün bir masaüstü olarak birlikte yaşadığı, Rust tabanlı modern bir Linux dağıtımı. İlk ISO bunun ilk
somut hâli: açılıp Yurt'un kendi masaüstüne inen ve Yurt'un uygulamalarını taşıyan bir sistem.

**Başarı ölçütü:** ISO sanal makinede (QEMU/virt-manager) açılır. Marka animasyonu oynar ve Yurt masaüstüne inilir.
Üstte Tamga (panel), Yula'dan (başlatıcı) Konrul, Sergi, Tını ve Raf açılabilir. Pencereler serbest, cam zeminli ve
Yurt renklerinde görünür.

## 2. Verilmiş kararlar (Kasım)

| Karar | Tarih |
|---|---|
| Taban: **Arch Linux** (sıfırdan bir taban değil) | 28.12.2026 |
| Döşeme (tiling) compositor yok; pencereler **serbest** | 28.12.2026 |
| Compositor: önce **cosmic-comp**, ileride Smithay ile Yurt'un kendi compositor'ı | 28.12.2026 |
| Panel ve başlatıcı ilk ISO'dan itibaren Yurt'un: **Tamga** ve **Yula**, KompozR ile | 28.12.2026 |
| Konrul, Sergi, Tını ve Raf Yurt masaüstünde **kendi çerçevelerini** çizer (tasarım çizgisi §1); dört depoda değişiklik | 28.12.2026 |
| Ayarlar yetmezse Yurt **kendi yamalı cosmic-comp paketini** taşır (başlıklar, odak çerçevesi, blur) | 28.12.2026 |
| Plymouth'tan masaüstüne geçişte **kısa bir siyah an olabilir**; kare kare kesintisizlik aranmaz | 28.12.2026 |
| İlk ISO **yalnızca Kasım için**; yayımlanmayacak. Lisans kontrolü ve paket imzası sonraya | 28.12.2026 |
| Marka, renkler, açılış animasyonu, tasarım çizgisi, bileşen adları | önceden (DEVIR.md, Tasarım/) |

## 3. Hedefler, hedef olmayanlar, karşı hedefler

**Hedefler**
- archiso ile üretilen, canlı (live) açılan bir x86_64 ISO.
- Oturum: cosmic-comp, Tamga ve Yula. Masaüstü ilk andan Yurt'un tasarım çizgisinde görünür.
- Konrul, Sergi, Tını ve Raf, Yurt'un kendi pacman deposundan paket olarak kurulu gelir.
- Açılışta marka animasyonu oynar. Masaüstü hazır olunca animasyondaki D, Tamga'daki Yurt simgesinin yerine uçar.
- Yurt duvar kağıdı, renkler ve coolicons ikonları kullanılır.
- ISO ve paketler tek komutla yeniden üretilebilir.

**Hedef olmayanlar (ilk ISO'da yok)**
- Diske kurulum (kurucu). Yalnızca canlı sistem.
- Bekçi (giriş ekranı), Eşik (kilit ekranı), Tüzük (ayarlar) ve tablodaki diğer bileşenler. İlk ISO'da yalnızca
  Tamga ve Yula var. Elçi (bildirimler) ikinci adım.
- Gerçek donanım desteğinin garantisi (sanal makine yeter; gerçek donanımda deneme bonus).
- Yurt'un kendi compositor'ı.
- Kendi paket yöneticisi (Pazar). pacman kullanılır.

**Karşı hedefler (çalışsa bile başarısızlık sayılır)**
- Masaüstünün COSMIC'e benzemesi: COSMIC'in paneli, dock'u, başlatıcısı, pencere başlıkları ya da renkleri
  görünürse ilk izlenim Yurt olmaz.
- Döşemeli bir düzenin varsayılan gelmesi. (cosmic-comp döşemeyi her çalışma alanı için açıp kapatmaya izin veriyor;
  Yurt'ta varsayılan serbest, döşeme isteyenin açabileceği bir seçenek olarak kalır.)
- Tamga'nın ya da Yula'nın cosmic-comp'a özgü şeylere sıkı bağlanması. Yurt compositor'ı gelince yeniden
  yazılmaları gerekmemeli. Standart protokoller önce gelir; COSMIC'e özgü protokoller yalnızca standardın yetmediği
  yerde, değiştirilebilir bir katmanın arkasında kullanılır.

## 4. Yaklaşımlar

**Taban**
- **Arch'ın üstüne Yurt masaüstü (seçildi):** Çabanın hepsi kullanıcının gördüğü yere gider. Arch paketleri güncel
  ve cosmic-comp Arch'ın `extra` deposunda.
- Sıfırdan taban (LFS benzeri, kendi paket yöneticisi): Aylar sürer ve masaüstünü geciktirir. Elendi.

**Compositor** (ayrıntı: `compositor-secenekleri.md` (aynı klasörde))
- **cosmic-comp, sonra Smithay ile kendi compositor'ımız (seçildi):** Serbest pencereli, olgun, KompozR'ın istediği
  protokollerin hepsini destekliyor. ISO'yu geciktirmez.
- niri: Kaydırmalı döşeme. Kasım döşeme istemediği için elendi.
- Baştan kendi compositor'ımız: ISO'yu aylarca geciktirir. Sonraya bırakıldı.

**Kabuk**
- **Tamga ve Yula ilk günden (seçildi):** Ekranda görülen her şey Yurt'un olur.
- Geçici olarak COSMIC'in paneli ve başlatıcısı: Hızlı olurdu ama karşı hedefe çarpıyor. Elendi.

## 5. Kısıtlar ve bulgular

- **KompozR'a panel penceresi API'si eklendi (28.12.2026, stage 21).** Plan 1'de yazıldı: `Window(…, layer =
  WindowLayer(anchor, level, keyboard, reserve_space, margin))`. Kenara yapışma (göreli Start/End ve fiziksel
  Left/Right adları; yön `Window(…)`'un çağrıldığı yerdeki `LocalLayoutDirection`'dan), yer ayırma, seviye ve klavye
  seçimi var. Wayland'de wlr-layer-shell, X11'de dock + strut, Windows'ta AppBar, macOS'ta pencere seviyesiyle
  çalışıyor. Dal `layer-window`, `31fc0796` (KompozR deposu); KompozR lideri birleştirecek. Örnek:
  `examples/layer-panel`; sınırlar KompozR'ın `docs/limits.md`'sinde. Önceki durum: wlr-layer-shell yalnızca resim
  içinde resim ve tepsi açılır pencereleri için kullanılıyordu, uygulamaya açık bir API yoktu.
- KompozR'ın tepsisi (`kompoz-tray`) ve bildirimleri (`kompoz-notifications`) **istemci** tarafı. Bir
  StatusNotifier simgesi yayınlıyor ve bildirim gönderiyor. Tamga'nın tepsi alanı için **StatusNotifierWatcher ve
  host** tarafı, Elçi için `org.freedesktop.Notifications` **sunucu** tarafı yazılmalı.
- Uygulamalar KompozR'a farklı sürümlerle bağlı: Sergi ve Raf `v0.4.0` etiketine, Tını ve Konrul belirli bir
  revizyona bağlı. Paketler derlenirken her biri kendi sabitlediği sürümle derlenir. Ortak sürüme geçiş ayrı bir iş.
- Konrul'un deposu `Projects/AirLink`, Sergi'ninki `Projects/Gallery`, Tını'nınki `Projects/Player`, Raf'ınki
  `Projects/FileManager`.
- Dört uygulama bugün sistemin çerçevesini kullanıyor; hiçbiri `undecorated` değil. Yurt masaüstünde kendi
  çerçevelerini (`Window(undecorated = true, transparent = true, frameStyle = …)`) çizmeleri için her birinin Yurt'ta
  çalıştığını anlaması gerekir. Önerim: oturum `XDG_CURRENT_DESKTOP=Yurt` koyar; bunu tek yerde okuyan küçük bir
  yardımcı KompozR'a ya da ortak bir crate'e girer. Sekmeli üst şerit yalnızca Raf'ta (birden çok sekmesi olan
  uygulama); ötekilerde sekmesiz, düğmeli üst şerit. Her uygulamanın iç düzeni değişmez; değişirse Kasım'la
  ayrıca konuşulur. (29.12.2026: yerine geçen karar `2026-12-29-yurt-pencere-cercevesi-tasarimi.md`'de: her
  pencerede KompozR'ın çizdiği aynı Yurt şeridi, sekme yalnızca Raf'ta şeridin içinde.)
- cosmic-comp'un kendi çizdiği başlıklar ve odak çerçevesi önce ayarlarla kapatılır; yetmezse Yurt'un yamalı
  cosmic-comp paketi (`paketler/cosmic-comp-yurt`) kullanılır. Yamalar küçük ve ayrı tutulur ki güncellemelerde
  taşınabilsin.
- Blur `ext-background-effect-v1` ile geliyor. cosmic-comp'ta üçüncü taraf uygulamalarda ve açılır pencerelerde
  sorun bildirilmiş (pop-os/cosmic-comp#2567). İlk iş olarak KompozR'ın cam zemini cosmic-comp'ta denenmeli; çalışmazsa düzeltme yamalı pakete girer.
- Bileşen tablosunda dosya yöneticisi hâlâ "Sandık" diye geçiyor, oysa o işi Raf yapıyor. Tablo düzeltilmeli.

## 6. Yapı (önerim, Kasım değiştirebilir)

Yurt deposu (`/mnt/Data/Project Yurt`) bir Rust çalışma alanı olur:

```
kabuk/
  tamga/            Panel (KompozR uygulaması)
  yula/             Başlatıcı (KompozR uygulaması)
  yurt-kabuk/       Ortak kitaplık: compositor ile konuşan katman (açık pencereler, çalışma alanları),
                    .desktop dosyası okuma, tasarım çizgisinin renkleri ve cam zemini
paketler/           Her paket için PKGBUILD: tamga, yula, konrul, sergi, tini, raf, yurt-marka (duvar kağıdı,
                    logo, animasyon), yurt-oturum (oturum betiği, cosmic-comp ayarları), yurt-ikonlar
iso/                archiso profili (releng'den türetilmiş): paket listesi, canlı kullanıcı, otomatik giriş
betikler/           paketleri-derle, iso-uret, qemu-ac
```

- **Paket deposu:** Paketler yerel bir pacman deposunda toplanır (`repo-add`) ve archiso bu depoyu `file://` ile
  kullanır. ISO yayımlanmayacağı için paketler yerel klasörlerden derlenir, imzalanmaz.
- **Oturum:** greetd canlı kullanıcıyı otomatik olarak oturuma sokar. `yurt-oturum` cosmic-comp'u Tamga'yı ve
  Yula'yı başlatan bir betik ve bir `.desktop` oturum dosyası kurar (Tamga ve Yula ayrı süreçler, cosmic-comp'un
  layer-shell'iyle bağlanır). COSMIC'in paneli, dock'u ve başlatıcısı ISO'ya girmez.
- **Açılış animasyonu:** İki parçaya ayrılır.
  1. Önyükleme sırasında Plymouth: `acilis.py`'nin karelerinden (PNG) bir Plymouth teması. Açılış bir kez oynar,
     ardından bekleme döngüsü masaüstü hazır olana kadar döner.
  2. Oturum açılırken Tamga, siyah zeminde son kareden başlayıp çıkışı (D'nin panel simgesine uçuşu) kendi
     çizer. Hedef konum Tamga'nın Yurt simgesinin gerçek yeri olur. Bu sayede `yurtHazir({x, y, boyut})`
     sözleşmesi korunur.
  Arada kısa bir siyah an kabul (Kasım). Plymouth'un kareleri sabit çözünürlükte üretilir, ortalanır ve siyah zeminle
  çevrelenir; çıkış animasyonu Tamga'da ekranın gerçek boyutuna göre çizildiği için çözünürlük sorunu yok.

## 7. Tamga ve Yula: ilk sürümde ne var (önerim)

**Tamga (üst panel)**
- Solda Yurt simgesi (22 piksellik panel ikonu). Tıklanınca Yula açılır.
- Ortada ya da solda açık pencerelerin listesi. Tıklanınca pencere öne gelir.
- Sağda tepsi alanı (StatusNotifier host), saat ve tarih.
- Cam zeminli ve Yurt renkli. Ekranın üst kenarına yapışır ve yer ayırır.

**Yula (başlatıcı)**
- Ortada açılan, cam zeminli bir arama kutusu ve uygulama ızgarası.
- `.desktop` dosyalarından uygulamaları okur, yazarken süzer, Enter ile açar.
- Esc ya da dışarı tıklamayla kapanır. Tamga'dan ve bir kısayoldan (Super) açılır.

Ses, ağ, pil ve güç menüsü ilk sürümde yok. Bunlar Tüzük ve hızlı ayarlarla gelecek.

## 8. Sıra (önerim)

1. cosmic-comp'u Arch'ta tek başına çalıştırıp KompozR uygulamalarının cam zeminini, çerçevelerini ve
   layer-shell'i denemek (bulguları bu belgeye yazmak).
2. KompozR'a katman yüzeyi (panel) API'si eklemek.
3. Tamga ve Yula'nın ilk sürümleri.
4. Konrul, Sergi, Tını ve Raf'a Yurt'ta kendi çerçeveleri.
5. PKGBUILD'ler ve yerel depo (gerekirse yamalı cosmic-comp).
6. archiso profili, otomatik giriş, oturum.
7. Plymouth teması ve çıkış animasyonunun Tamga'ya bağlanması.

## 9. Claude'un verdiği kararlar (Kasım onaylamadı, okurken kontrol edin)

- Depo yapısı (§6): Tamga, Yula ve `yurt-kabuk` Yurt deposunda bir Rust çalışma alanı.
- Tamga ve Yula'nın ilk sürüm içeriği (§7) ve iş sırası (§8).
- Yurt'u tanıma yolu: `XDG_CURRENT_DESKTOP=Yurt`.
- Canlı sistemde greetd ile otomatik giriş.
- Açılış animasyonunun Plymouth ve Tamga arasında ikiye bölünmesi.

## 10. Uygulayıcıya bırakılanlar

- Hangi COSMIC'e özgü protokollerin (açık pencere listesi, pencereyi öne getirme) `yurt-kabuk`'un arkasında
  kullanılacağı ve bunların hangi standart protokollerle (`ext-foreign-toplevel-list`, `wlr-foreign-toplevel-management`)
  değiştirilebilir tutulacağı.
- PKGBUILD'lerin kaynağı: yerel klasör mü, git etiketi mi.
- archiso profilinin paket listesinin ayrıntısı, canlı kullanıcının adı.
- Betiklerin dili (bash ya da Rust `xtask`).

## 11. cosmic-comp denemesi: bulgular (28.12.2026)

cosmic-comp 1.12.0, KDE Plasma 6.8 oturumunda iç içe (winit) çalıştırıldı. İçinde Sergi ve Raf açıldı.
Görüntü: `ekler/cosmic-ic-ice-sergi-raf.png`.

| Madde | Sonuç |
|---|---|
| a. Cam zemin | `ext_background_effect_manager_v1` v1 duyuruluyor. Sergi ve Raf `set_blur_region` istiyor. Pencereler yarı saydam ama **arkası bulanık değil**: Raf'ın klasörleri Sergi'nin arkasından net görünüyor. İç içe (winit) arka uçta blur çizilmiyor olabilir. **Gerçek oturumda (TTY'den, DRM arka ucu) yeniden denenmeli.** Orada da yoksa yamalı cosmic-comp paketine girer |
| b. layer-shell | `zwlr_layer_shell_v1` v5 var |
| c. Serbest pencereler | Evet. Varsayılan serbest |
| d. Çerçeve | Uygulamalar bugün sunucu tarafı çerçeve istiyor (`set_mode(2)`) ve cosmic-comp kendi başlığını çiziyor (koyu şerit, ortada ad). Etkin pencerenin çevresinde cosmic-comp'un **turkuaz odak çerçevesi** var. Kendi çerçevesini isteyen (`undecorated`) bir KompozR penceresi henüz denenmedi. Plan 1'in 8. görevindeki örnekte denenecek. Odak çerçevesini kapatan bir ayar dosyası bulunamadı (`~/.config/cosmic/` altındaki tema anahtarları boş, varsayılanlar ikili dosyada). Büyük ihtimalle yama gerekecek |
| e. Tepsi açılır penceresi | Denenmedi. Katman penceresinin gerçek ekran testi (Plan 1, 4. görev) iç içe cosmic-comp'ta da çalıştırılacak |
| f. Açık pencereler ve çalışma alanları | `ext_foreign_toplevel_list_v1` (liste), `zcosmic_toplevel_info_v1` v3 ve `zcosmic_toplevel_manager_v1` v4 (öne getirme, küçültme, kapatma) var. **`zwlr_foreign_toplevel_manager_v1` yok.** Çalışma alanları için `ext_workspace_manager_v1` ve `zcosmic_workspace_manager_v2` var. Kilit için `ext_session_lock_manager_v1` var |

**Sonuçlar:**
- Tamga'nın açık pencereler listesi `ext-foreign-toplevel-list` ile okunur. Öne getirme ve küçültme bugün yalnızca `zcosmic_toplevel_manager_v1` ile yapılabiliyor. Bu protokol `yurt-kabuk`'ta değiştirilebilir bir katmanın arkasına konur.
- Çalışma alanları için standart `ext-workspace` yeterli.
- Odak çerçevesi ve (gerçek oturumda da yoksa) blur için yamalı cosmic-comp paketi büyük ihtimalle gerekecek.

**Ek (29.12.2026): odak çerçevesi ayarla kapanıyor.** cosmic-comp'un `com.system76.CosmicComp` ayarında `active_hint`
anahtarı var. `~/.config/cosmic/com.system76.CosmicComp/v1/active_hint` dosyasına `false` yazılınca turkuaz odak
çerçevesi çizilmiyor (iç içe cosmic-comp 1.12.0'da Tını ile denendi, görüntü: `ekler/cosmic-odak-cizgisi-kapali.webp`).
Yama gerekmez; ayar `yurt-oturum` paketine girer. Başlıkları zaten uygulamalar kendi çiziyor (Yurt pencere çerçevesi).
Yamalı cosmic-comp ancak gerçek oturumda bulanıklık çalışmazsa gündeme gelir.
