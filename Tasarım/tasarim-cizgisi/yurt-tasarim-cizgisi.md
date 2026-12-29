# Yurt tasarım çizgisi

Kasım'ın kararı (2026-12-26/27): Yurt projesinde kullanılacak bütün uygulamaların (Konrul, Sergi, Tını, Raf ve
gelecektekiler) ortak tasarım dili. Her uygulama bu çizgiyi paylaşır; uygulamaya özel iç düzenler Kasım'la ayrıca
kararlaştırılır. Görseller: `gorseller/`, ikonlar: `../ikonlar/coolicons-bulk-round/`.

## 1. Pencere (masaüstü)
- **Üst çubuk sistemin:** Windows'ta ve Linux masaüstlerinde (KDE, GNOME vb.) uygulamalar o ortamın kendi başlık
  çubuğunu ve pencere düğmelerini kullanır. Kendi çizilen başlık çubuğu, kendi küçült/büyüt/kapat düğmeleri,
  undecorated pencere yok.
- **Üst çubuk dahil tamamen kendi penceresi** yalnızca Yurt masaüstünde (`XDG_CURRENT_DESKTOP` içinde `Yurt`).
  Kasım'ın kararı (2026-12-29): her pencerenin en üstünde KompozR'ın çizdiği aynı cam şerit (camdan çok hafif
  koyu); ad, simge ve ayraç yok, sağ üstte küçült/büyüt/kapat; köşeler 12 dp, gölgeli (görseller: `../sistem/ekler/yurt-pencere-*.webp`). Uygulamaların iç düzeni değişmez.
  `pencere-ornegi.webp` bir görsel dil örneğidir (sol üstteki macOS düğmeleri yok sayılır), birebir ekran değil.
  Ayrıntılar: `../sistem/2026-12-29-yurt-pencere-cercevesi-tasarimi.md`. KompozR'daki bileşen yapılıyor
  (`window-frame` dalı); adı ve kullanımı orada belli olacak.
- Sekme, uygulamada gerçekten birden çok sekme varsa (Raf gibi) şeridin içinde durur; yoksa konmaz (Tını, Sergi,
  Konrul gibi uygulamalarda sekme yok).

## 2. Cam zemin
- Pencere saydamdır ve arkasındaki masaüstü sistemce bulanıklaştırılır:
  `Window(transparent = true, backdrop = WindowBackdrop.Blur)` (KompozR stage20).
- Bulanık zemine bir renk **yedirilir**:
  - açık temada biraz beyaz,
  - koyu temada biraz siyah,
  - tema renklerini duvar kağıdından alıyorsa (dinamik renk açıkken) duvar kağıdından gelen renk
    (temanın `background`'u).
  Oranlar (Kasım, 2026-12-27): bulanıkken açıkta %75, koyuda %65; sistem bulanıklaştırmıyorsa (GNOME/Mutter, Windows 10:
  `LocalWindowBackdrop.current.isBlurred` false) %92, okunurluk için.
- Pencerenin ve ekranların kendi zeminleri saydam bırakılır (Surface/Scaffold `containerColor` saydam ya da yarı
  saydam); içerik panelleri ve kenar çubukları aynı rengin çok hafif katmanlarıdır (%10-20).

## 3. Android zemini
- Uygulamanın arkasında bulanık bir zemin resmi, ekranı kırparak (`ContentScale.Crop`) doldurur, üstünde temanın
  `background` renginde %30 saydam bir tül.
  - koyu tema: `android-zemin-gece.webp` (koyu, sağda camgöbeği, sol altta sıcak ışıma),
  - açık tema: `android-zemin-gunduz.png` (soluk gök mavisi, deniz yeşili, kum; uygulamada küçültülüp
    bulanıklaştırılmış hâli kullanılır).
- Masaüstünde resim yok; onun yerine sistemin buzlu camı.

## 4. İkonlar
- coolicons'un **bulk-round** stili (MIT, Kryston Schwarze): gövde rengin %40'ı, ayrıntılar tam renk; temanın
  rengiyle boyanır (Icon tint / LocalContentColor), renk sabitlenmez. Masaüstü ve Android'de aynı.
- Kalıcı kopya: `../ikonlar/coolicons-bulk-round/` (2.084 SVG, `LICENSE`, `OKU.md`). Her uygulama lazım
  olanları kendi deposuna kopyalar (ya da `ImageVector`'e aktarır) ve MIT lisans metnini deposunda ve paketinin
  lisansları arasında saklar.

## 5. Genel
- Bol boşluk, yuvarlak köşeler, ince ayraçlar, hafif gölgeler.
- Başlıklar kalın, ayrıntılar küçük ve gri; Türkçe karakterler tam.
- Vurgu: seçimde sıcak şeftali tonu, onay ve odakta mavi.

## Uygulamaya özel: üç sütun düzeni (yalnızca Raf)
`pencere-ornegi.webp`'teki üç sütun (Kasım: yalnızca Raf'ın kuralı):
1. Sol kenar çubuğu: biraz daha koyu cam; gezinme öğeleri, seçili öğe şeftali tonlu yuvarlak zeminde; ince
   çizgiyle ayrılmış küçük başlıklı gruplar; en altta Ayarlar.
2. Orta: araç çubuğu (geri, ileri, üst, tıklanabilir yol, geniş yuvarlak arama kutusu, ızgara/liste geçişi);
   kalın başlık ve sıralama seçici; büyük yuvarlak köşeli önizlemeli kart ızgarası, seçili kartta vurgulu kenar ve
   mavi onay.
3. Sağ ayrıntı paneli: büyük önizleme, kalın ad, gri ayrıntı, yuvarlak simge düğmeleri, "Bilgiler" etiket/değer
   listesi, "Etiketler" hapları.
