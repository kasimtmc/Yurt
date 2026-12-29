# Yurt pencere çerçevesi (Plan 3)

29 Aralık 2026. Kasım'ın onayını bekliyor. Üst belgeler: `2026-12-28-ilk-iso-tasarimi.md` (aynı klasör) ve
`../tasarim-cizgisi/yurt-tasarim-cizgisi.md` §1–2.

Etiketler: işaretsiz maddeler Kasım'ın kararı. **(Claude'un kararı)** ile işaretliler önerimdir; Kasım okurken
kontrol eder.

## 1. Amaç

Yurt masaüstünde açılan bir uygulama penceresi Yurt'un pencere dilinde görünsün: sistemin başlık çubuğu yerine
pencerenin kendi cam şeridi, sağ üstte pencere düğmeleri, yuvarlak köşeler, gölge. Tamga ve Yula ile aynı aileden
dursun. Bu yalnızca **pencerelerin görünümünü** belirleyen bir karar; uygulamaların iç düzeni değişmez.

Tasarım çizgisindeki `pencere-ornegi.webp` bir görsel dil örneğidir, birebir kopyalanacak bir ekran değil.

## 2. Hedefler, hedef olmayanlar, karşı hedefler

**Hedefler**
- KompozR'a, bir uygulamanın tek bir ayarla açabileceği "kendi çerçevesi" eklenir: üst şerit, pencere düğmeleri,
  köşe, gölge. Bu iş KompozR liderinden istenir.
- Konrul, Sergi, Tını ve Raf, Yurt'ta bu çerçeveyle açılır.
- Raf'ın sekmeleri şeridin içine taşınır.

**Hedef olmayanlar**
- Uygulamaların iç düzenini değiştirmek. Kenar çubukları, araç çubukları ve sayfa başlıkları olduğu gibi kalır.
- Sekmesi olmayan uygulamalara sekme eklemek. Sekme yalnızca gerçekten birden çok sekmesi olan uygulamada olur
  (Raf ve benzerleri); Tını, Sergi ve Konrul'da olmaz.
- KDE, GNOME, Windows, macOS ve Android'de bir değişiklik. Oralarda sistemin çerçevesi kalır.
- cosmic-comp'un turkuaz odak çerçevesi. Yama gerekmiyor: `active_hint = false` ayarıyla kapanır (§10).
- Uygulamaların KompozR sürümlerini birleştirmek. Her uygulama yalnızca bu bileşeni içeren sürüme geçer.

**Karşı hedefler (çalışsa bile başarısızlık sayılır)**
- Yurt dışında bir uygulamanın görünümü ya da davranışı değişirse.
- Pencerede iki başlık görünürse (compositor'ın başlığı ile Yurt şeridi üst üste).
- Kapat düğmesi uygulamanın kendi kapanma davranışını atlarsa. Örneğin Konrul pencereyi kapatınca tepside
  kalmaya devam eder; düğme `on_close_request`'ten geçmeli.
- Dört uygulamada şerit farklı görünür ya da farklı davranırsa.

## 3. Yaklaşımlar

1. **A: Her pencerede aynı şerit, KompozR çizer (seçilen).** Şerit pencerenin en üstünde ayrı bir satır olur.
   Ad ve simge yok, sağda düğmeler. Uygulamalar yalnızca açar; iç düzenleri değişmez. Tek tip
   görünür, değişiklik küçük kalır. Bedeli: içerikten yaklaşık 40 dp yükseklik gider ve sistem çubuğuna benzer
   bir şerit olur.
2. **B: Şeritsiz.** Kenar çubuğu tepeye uzanır, düğmeler her uygulamanın kendi üst satırına oturur. Daha derli
   toplu görünür, ama her uygulamanın üst satırı ve her ekranı düğmelere yer açacak biçimde değişir. Bu da "iç
   düzen değişmez" kuralına ters düşer.
3. Ortak kodu bir Yurt kitaplığına ya da her uygulamaya koymak da düşünüldü. Kasım "KompozR'da olmayanı ondan
   iste" dedi, ortak kod KompozR'a girer.

Kasım A'yı seçti.

## 4. Görünüş

Kasım'ın görselleri (29.12.2026): `ekler/yurt-pencere-bos.webp` (sekmesiz pencere) ve `ekler/yurt-pencere-raf.webp`
(sekmeli pencere, Raf).

```
╭──────────────────────────────────────────────╮
│                                   ─   ▢   ✕ │  ← şerit: ad, simge, ayraç yok; çok hafif koyu
│  uygulamanın içeriği, bugünkü düzeniyle       │
╰──────────────────────────────────────────────╯

Raf:
╭──────────────────────────────────────────────╮
│        ╭ Ev  ✕ ╮╭ Belgeler ✕ ╮ +  ─   ▢   ✕ │
│ ╭──────╮╭──────────────────────╮╭──────────╮ │
│ │kenar ││ ana alan             ││ önizleme │ │
```

- Şeritte uygulamanın adı ve simgesi **yok**. Sekmesiz pencerede şeritte yalnızca sağ üstteki küçült, büyüt/geri
  al ve kapat düğmeleri durur.
- Şerit pencerenin camıyla bütündür, içerikle arasında ayraç yok. Kasım'ın kararı: şerit camın geri kalanından
  **çok hafif koyu** olur (öneri: camın üstüne siyahın %3–5'i kadar bir katman **(Claude'un kararı)**).
- Raf'ta sekmeler şeridin içinde, düğmelerle aynı satırda. Kenar çubuğu, ana alan ve önizleme şeridin altından
  başlayan, camın üstünde biraz daha açık panellerdir (bunlar Raf'ın kendi içeriği). Sekmeler ana alanın hizasından
  başlar, kenar çubuğunun üstü boş cam kalır.
- Yükseklik yaklaşık 40 dp **(Claude'un kararı)**.
- Düğmeler ince çizgili simgeler, uygulamanın içerik rengiyle boyanır.
- Düğmenin üstüne gelince hafif bir katman çıkar (içerik renginin %10–20'si). Kapat'ta bu katman yumuşak bir kırmızı
  olur **(Claude'un kararı)**.
- Pencere etkin değilken düğmeler soluklaşır **(Claude'un kararı)**.
- Pencere: köşeler 12 dp, gölge açık, zemin bugünkü gibi saydam ve bulanık (`backdrop = Blur`, tasarım çizgisi §2),
  kenarda ince açık bir çizgi (görsellerdeki gibi). Büyütülünce köşeler 0 olur, gölge kalkar.
- Tam ekranda (Tını'nın videosu, Sergi'nin görüntüleyicisi) şerit gizlenir **(Claude'un kararı)**.
- Renkler uygulamanın kendi temasından gelir (açık/koyu, duvar kağıdı rengi). Şerit kendi rengini sabitlemez.

## 5. Davranış

- Şeridin boş yerinden sürüklenince pencere taşınır.
- Şeride çift tıklanınca pencere büyür ya da eski boyuna döner.
- Şeride sağ tıklanınca compositor'ın pencere menüsü açılır (`xdg_toplevel.show_window_menu`), compositor
  destekliyorsa **(Claude'un kararı)**. Desteklemiyorsa hiçbir şey olmaz.
- Kenarlardan ve köşelerden yeniden boyutlandırma. KompozR çerçevesiz pencerelerde bunu zaten yapıyor.
- Küçült ve büyüt düğmeleri compositor'a sorulur. Compositor desteklemiyorsa (xdg_toplevel `wm_capabilities`)
  o düğme görünmez.
- Kapat, uygulamanın `on_close_request`'ini çağırır; pencereyi kendisi kapatmaz.
- Klavye: şerit odak almaz; pencere düğmeleri ekran okuyucuya ad ve rolleriyle görünür.

## 6. Ne zaman açılır

- Yalnızca Yurt oturumunda: `XDG_CURRENT_DESKTOP` (iki nokta üst üsteyle ayrılmış liste) içinde `Yurt` varsa.
  Oturum bunu Plan 5'te koyacak; o zamana kadar deneme sırasında elle verilir.
- Deneme ve sorun ayıklama için bir ortam değişkeniyle zorla açılıp kapatılabilir **(Claude'un kararı)**. Adını
  KompozR lideri seçer.
- Yurt dışında `Window` bugün ne yapıyorsa onu yapar.
- Karar yalnızca bu değişkene bakar; compositor'ın sunucu tarafı başlık verip vermediğine bakılmaz **(Claude'un
  kararı)**. Çerçevesiz pencere compositor'dan başlık istemediği için iki başlık çıkmaz.

## 7. KompozR'dan istenecekler

KompozR lideri API'yi kendi kurallarıyla tasarlar. Yurt'un ihtiyacı şunlar:

1. `Window`'a, uygulamanın tek satırla açtığı bir seçenek: "Yurt'ta kendi çerçeveni çiz" (§6'daki koşulla).
   Seçenek açıkken pencere çerçevesiz, saydam, 12 dp köşeli ve gölgeli açılır, şeridi KompozR çizer (§4, §5).
2. Şerit için bir yuva: Raf sekmelerini buraya koyar, sekmelerin soldan nerede başlayacağını kendisi belirler.
   Yuva boşken şerit boş camdır. Yuvadaki öğelerin arasındaki boş yerler de sürüklenebilir olmalı.
3. Uygulamanın şeridin varlığını ve yüksekliğini okuyabileceği bir yol. Gerekirse içeriğin bunu bilmesi için.
4. Rust'ta ve Kotlin biçiminde (`.kr`) aynı kullanım. Konrul arayüzünü Kotlin biçiminde yazıyor; Kotlin biçimi de
   KompozR'ın içinde, yani bu da istenen işin parçası.
5. Sınırlar belgesine (`docs/limits.md`) giren her şey Yurt'a da bildirilsin.

Bunların hepsinin parçaları KompozR v0.5.0'da var: `undecorated`, `transparent`, `corner_radius`, `shadow`,
`WindowDraggableArea`, `WindowState` (küçültme, yerleşim), çerçevesiz pencerede kenarlardan boyutlandırma.
Tasarım çizgisinin "KompozR'da hazır" dediği `frameStyle = WindowFrameStyle(…)` ise KompozR'da yok; belge
düzeltilecek.

## 8. Uygulamalardaki değişiklik

Her uygulama kendi deposunda, kendi dalında değişir. Commit'lerin yazarı Kasım'dır, `Co-Authored-By` satırı
yoktur (Yurt uygulaması kuralı).

- **Hepsi:** KompozR bağımlılığı bileşeni içeren sürüme geçer. Bugün dördü de `v0.5.0` etiketine bağlı. Sürüm
  geçişi bir şey kırarsa onun düzeltmesi o uygulamanın işinin parçasıdır. Uygulamanın her normal penceresinde
  seçenek açılır **(Claude'un kararı: ana pencere ve Konrul'un telefon ekranı gibi öbür olağan pencereler; tepsi
  panelleri, açılır pencereler ve resim içinde resim hariç)**.
- **Raf:** Sekme satırı içerikten çıkıp şeridin yuvasına taşınır. Yurt dışında sekmeler bugünkü yerinde kalır.
- **Konrul, Sergi, Tını:** Seçeneği açmaktan başka değişiklik beklenmiyor.

## 9. Sıra

1. KompozR lideri bileşeni yapar ve KompozR'ın ana dalına alır. Bu iş KompozR'ın kendi oturumunda yürür; Yurt
   tarafı isteği gönderir, sonucu iç içe cosmic-comp'ta dener. Uygulamalardaki iş bu bitmeden başlamaz; v0.5.0'ın
   parçalarıyla geçici bir şerit yazılmaz **(Claude'un kararı)**.
2. Dört uygulama sırayla bileşeni kullanmaya başlar. Önce Raf (sekme yuvası en zor kısım), sonra Tını, Sergi,
   Konrul **(Claude'un kararı)**.
3. Tasarım çizgisinin §1'i ve `2026-12-28-ilk-iso-tasarimi.md` güncellenir.

## 10. Deneme

İç içe cosmic-comp'ta `XDG_CURRENT_DESKTOP=Yurt` ile her uygulama için:

1. Pencere şeritle açılıyor, cosmic başlığı yok, köşeler 12 dp ve gölgeli.
2. Şeritten sürükleme pencereyi taşıyor; çift tıklama büyütüp geri alıyor.
3. Küçült, büyüt ve kapat çalışıyor. Konrul kapatılınca tepside kalıyor.
4. Kenarlardan ve köşelerden boyutlandırma çalışıyor.
5. Büyütülünce köşeler kare ve gölge yok.
6. Raf'ta sekmeler şeritte; sekme açma, kapama ve geçiş bugünkü gibi çalışıyor.
7. Açık ve koyu temada şerit okunuyor.
8. Aynı uygulama Kasım'ın KDE oturumunda bugünkü gibi sistem çerçevesiyle açılıyor.

Bilinen eksik: cosmic-comp etkin pencerenin çevresine turkuaz odak çerçevesini çizmeye devam eder. Bu Plan 3'ün
denemesinde başarısızlık sayılmaz. (29.12.2026: yama gerekmiyor; `com.system76.CosmicComp/v1/active_hint = false` ayarı
kapatıyor, `2026-12-28-ilk-iso-tasarimi.md` §11 eki.)

### 10.1 Sonuçlar (29.12.2026)

KompozR `window-frame` dalı `cf7a2cda` (v0.6.0'ın üstünde). Uygulamaların `yurt-cerceve` dalları: Raf `843ec66`,
Tını `cecad5b`, Sergi `9309cf9`, Konrul `0cb11ad`. Hiçbiri push edilmedi, `main`'e alınmadı.

| Madde | Raf | Tını | Sergi | Konrul |
|---|---|---|---|---|
| 1. Şeritle açılıyor, cosmic başlığı yok | geçti | geçti | geçti | geçti |
| 2. Sürükleme, çift tıklama | Kasım'a | Kasım'a | Kasım'a | Kasım'a |
| 3. Küçült, büyüt, kapat | büyüt ve kapat geçti | büyüt ve kapat geçti | büyüt ve kapat geçti | kapat → tepsi Kasım'a |
| 4. Boyutlandırma | Kasım'a | Kasım'a | Kasım'a | Kasım'a |
| 5. Büyütülünce kare köşe | geçti | geçti | geçti | denenmedi |
| 6. Sekmeler şeritte | geçti (ekransız: aç, kapa, dar pencere) | – | – | – |
| 7. Açık ve koyu tema | koyu geçti | koyu geçti, açık ekransız | koyu geçti | koyu geçti, açık ekransız |
| 8. Yurt dışında sistem çerçevesi | geçti | geçti | geçti | geçti |

- Şerit dördünde de içerikten çok hafif koyu: şerit (25,24,17), içerik (29,26,20). Örnek pencerede 2. ve 4. madde
  Kasım'ın elle denemesiyle daha önce geçmişti; uygulamalarda aynı bileşen var.
- **Bulgu ve düzeltme:** Uygulama kendi zeminini (camın üstüne yarı saydam boya) yalnızca içeriğin altına
  seriyorsa, KompozR'ın kendiliğinden koyduğu şerit zeminin dışında kalıp içerikten açık görünüyordu (Tını'da
  şerit (35,37,38), içerik (29,26,20)). Kural: zemin seren uygulama `WindowTitleBar()`'ı zemini seren kutunun en
  üstüne kendisi koyar. Dört uygulama da böyle yaptı. Bu kural KompozR'ın kılavuzuna da girmeli.
- 8. madde iç içe cosmic-comp'ta `XDG_CURRENT_DESKTOP=KDE` ile denendi; dördü de cosmic'in kendi başlığıyla açıldı.
  Raf ve Sergi oturumları ekransız `KOMPOZ_OWN_FRAME=0` görüntülerinde de düzenin eskisi gibi olduğunu gördü.
- Kasım'ın elle denemesi gerekenler: şeritten sürükleme (Raf'ta sekmeler arasındaki boşluktan da), çift tıklama,
  kenardan boyutlandırma, Konrul'da kapatınca tepside kalma, Sergi'de görüntüleyicinin tam ekranında şeridin
  gizlenmesi, açık tema.

## 11. İnşaya bırakılanlar

- Düğme simgelerinin çizimi ve tam boyları.
- KompozR'daki API'nin adı ve biçimi (lider).
