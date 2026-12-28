# Yurt için compositor seçenekleri (Rust)

28 Aralık 2026. Karar: Yurt Arch tabanlı olacak. Bu belge, masaüstünün altındaki Wayland compositor için
Rust ile yazılmış seçenekleri karşılaştırıyor. **Karar (Kasım, 28 Aralık 2026): önce cosmic-comp, sonra Smithay ile Yurt'un kendi compositor'ı** (aşağıdaki "Bir ara yol").

**Kasım (28 Aralık 2026): döşeme (tiling) compositor istemiyor.** Yurt'ta pencereler serbest (yüzen) olacak. Bu yüzden
niri ana seçenek olmaktan çıktı; geriye cosmic-comp ve Smithay ile kendi compositor'ımız kaldı.

## Önce: compositor ne yapar, KompozR ondan ne ister

Wayland'de pencere yöneticisi, ekran sunucusu ve bileşik çizici (compositor) tek programdır. Uygulamalar
(Konrul, Sergi, Tını, Raf, Tamga…) pencerelerinin içini kendileri çizer ve bitmiş kareyi compositor'a verir.
Compositor bu kareleri ekranda yan yana koyar, klavye ve fareyi doğru pencereye yollar, ekranları (DRM/KMS) ve
GPU'yu yönetir. Ekranın gerçek sahibi odur.

KompozR bir Wayland **istemcisi**. Compositor'dan şu protokolleri bekliyor (KompozR kaynağından):

| İhtiyaç | Protokol | Yurt'ta neye yarıyor |
|---|---|---|
| Panel, başlatıcı, bildirim, kilit ekranı | `wlr-layer-shell` | Tamga, Yula, Elçi, Eşik |
| Cam zemin | `ext-background-effect-v1` (yoksa KDE blur) | Tasarım çizgisi §2 |
| Kendi çizdiği pencere çerçevesi | `xdg-decoration` (istemci tarafı) | Tasarım çizgisi §1 |
| Pano yöneticisi | `ext-data-control` / `wlr-data-control` | Derlem |
| Giriş yöntemi, kalem, dokunmatik hareketler | `text-input-v3`, `tablet-v2`, `pointer-gestures` | Türkçe klavye, çizim tableti, dokunmatik yüzey |
| Kesirli ölçek, imleç, etkinleştirme | `fractional-scale`, `cursor-shape`, `xdg-activation` | HiDPI ekranlar |

Ekran görüntüsü (Ayna) ve ekran paylaşımı için ayrıca `xdg-desktop-portal` arka ucu (Geçit) ve
`ext-image-copy-capture` gerekiyor.

## Seçenekler

### 1. niri: kaydırmalı döşeme

- **Nasıl çalışır:** Smithay üzerine kurulu. Pencereler sonsuz yatay bir şeride sütun sütun dizilir. Yeni
  pencere açılınca diğerleri küçülmez, şerit sağa uzar. Her ekranın dikey çalışma alanları var. Yüzen pencereler
  var ama ikinci planda kalıyor. Ayarları KDL dosyasında tutuluyor ve canlı olarak yeniden yükleniyor.
- **Durum:** Çok etkin geliştiriliyor (~30 bin yıldız). Son büyük sürüm 26.04 (Nisan 2026) ve
  `ext-background-effect` ile **blur** getirdi. Layer-shell, portal ve ekran paylaşımı sağlam. Xwayland
  dışarıdan `xwayland-satellite` ile çalışıyor.
- **Artıları:** Bugün en olgun ve en çok kullanılan Rust compositor'ı. KompozR'ın istediği her protokolü
  destekliyor, blur da dahil. Arch'ta paketi hazır.
- **Eksileri:** Düzen mantığı kaydırmalı döşeme ve bu bir tercih meselesi. Klasik "masaüstünde serbest
  pencereler" görünümünü vermiyor. Tasarım çizgisindeki yuvarlak köşeli, gölgeli serbest pencereler niri'nin
  doğal hâli değil. Kendi yönünü güçlü biçimde savunan bir proje. Yurt'a özgü davranışlar için fork etmek gerekir
  ve fork'u güncel tutmak bize kalır.

### 2. cosmic-comp: COSMIC masaüstünün compositor'ı

- **Nasıl çalışır:** System76'nın COSMIC masaüstü için yazdığı compositor, Smithay üzerine kurulu. Varsayılan
  olarak serbest (yüzen) pencereler var, her çalışma alanında döşemeyi açıp kapatmak mümkün. Kendi panel ve
  başlatıcı bileşenleri ayrı programlar ve layer-shell ile bağlanıyor (Yurt'un da kuracağı yapı bu).
- **Durum:** Etkin, arkasında bir şirket var. 2026'da sık sürüm çıkıyor. Blur (`ext-background-effect`)
  geldi ama üçüncü taraf uygulamalarda ve açılır pencerelerde sorunları bildirildi (Temmuz 2026 kayıtları).
- **Artıları:** Bir **masaüstü ortamı** için yazılmış, döşeme pencere yöneticisi değil. Serbest pencere,
  döşeme, çoklu ekran, HiDPI, erişilebilirlik ve oturum yönetimi gibi Yurt'un ihtiyaçlarına en yakın davranış
  burada. Arch'ta paketli. GPL-3.
- **Eksileri:** COSMIC'in kendi ayar sistemine (`cosmic-config`) ve bileşenlerine bağlı. Tek başına
  kullanılabiliyor ama COSMIC'siz kullanım birinci öncelikleri değil. Görünüşü (pencere başlıkları, odak
  çerçeveleri, animasyonlar) COSMIC'e ait. Yurt'a uydurmak için fork ya da yama gerekir. Kod tabanı büyük.

### 3. Smithay ile kendi compositor'ımız ("Yurt compositor'ı")

- **Nasıl çalışır:** Smithay, compositor yazmak için bir Rust kitaplığı. niri, cosmic-comp, Pinnacle ve
  xfwl4'ün temeli bu. Wayland protokollerini, DRM/KMS, libinput, GBM, EGL/GLES çiziciyi ve Xwayland'i hazır parça
  olarak veriyor. Pencere düzenini, animasyonları ve efektleri biz yazıyoruz. Başlangıç noktası Smithay'in örnek
  compositor'ı `anvil` ya da niri'den alınacak parçalar olabilir.
- **Durum:** Xfce aynı yoldan gidiyor. xfwl4'ü Smithay ile sıfırdan yazıyorlar, ilk önizleme Haziran 2026'da
  çıktı ve bir yıldan uzun sürdü.
- **Artıları:** Her şey Yurt'un olur: pencere davranışı, açılış animasyonunun panele uçuşu, cam zemin, köşeler,
  kısayollar. Fork güncelleme yükü olmaz. Rust kodu KompozR ile aynı dilde ve aynı elde kalır.
- **Eksileri:** En büyük iş bu. Çoklu GPU, HiDPI, ekran paylaşımı, oyunlar, Xwayland, güç yönetimi ve donanım
  tuhaflıkları gibi işler aylarca hata ayıklama ister. Blur gibi efektleri de kendimiz yazarız (niri ve
  cosmic-comp'tan bakılabilir, ikisi de açık kaynak: niri GPL-3, cosmic-comp GPL-3).

### 4. Değerlendirilip elenenler

| Ad | Neden elendi |
|---|---|
| **Jay** | Kendi altyapısıyla yazılmış, Smithay kullanmıyor. i3 tarzı döşeme yapıyor. Sağlam ve etkin (1.12, Mart 2026) ama tek kişinin projesi, blur yok, masaüstü ortamı için değil |
| **Pinnacle** | Smithay ve AwesomeWM tarzı, Lua ya da Rust ile programlanabilir. Esnek ama küçük bir proje ve döşeme odaklı |
| **xfwl4** | Xfce'nin compositor'ı, xfwm4 davranışını taklit ediyor. Henüz deneysel aşamada ve Xfce'ye bağlı |
| MagmaWM, Strata, way-cooler | Bırakılmış ya da çok erken aşamada |

## Yan yana

| | niri | cosmic-comp | Kendi (Smithay) |
|---|---|---|---|
| Pencere düzeni | Kaydırmalı döşeme (yüzen ikinci planda) | Serbest + isteğe bağlı döşeme | Ne istersek |
| KompozR'ın protokolleri | Hepsi | Hepsi | Smithay'in verdikleri + bizim ekleyeceklerimiz |
| Blur | Var (26.04) | Var, sorunları bildirilmiş | Biz yazarız |
| Olgunluk | Yüksek | Yüksek | Sıfırdan |
| Yurt'a uydurma | Fork ya da config | Fork ya da yama | Doğrudan |
| İlk açılabilen ISO'ya süre | Kısa | Kısa | Uzun |
| Uzun vadeli bakım yükü | Fork'u güncel tutmak | Fork'u güncel tutmak | Her şey bizde |

## Bir ara yol

İlk ISO hazır bir compositor'la (serbest pencereli olduğu için cosmic-comp) çıkar. Tamga, Yula, Elçi ve uygulamalar standart
protokollerle (layer-shell, background-effect) yazıldığı için compositor'a bağlı kalmazlar. Ardından Smithay ile
Yurt'un kendi compositor'ı yazılır ve hazır olunca eskisinin yerine geçer. Masaüstü kabuğu baştan çalışır ve
compositor işi ilk ISO'yu geciktirmez.

## Kaynaklar

- niri 26.04 sürüm notları: https://github.com/niri-wm/niri/releases/tag/v26.04
- niri 26.04, blur: https://www.phoronix.com/news/Niri-26.04-Released , https://lwn.net/Articles/1069939/
- cosmic-comp blur PR'ı: https://github.com/pop-os/cosmic-comp/pull/2179
- cosmic-comp, üçüncü taraf uygulamalarda blur sorunu: https://github.com/pop-os/cosmic-comp/issues/2567
- Wayland compositor listesi: https://wiki.archlinux.org/title/Wayland
- Jay sürüm notları: https://docs.rs/crate/jay-compositor/latest/source/release-notes.md
- xfwl4 (Smithay ile sıfırdan): https://docs.xfce.org/xfce/xfwl4/start , https://wiki.xfce.org/xfwl4_faq
