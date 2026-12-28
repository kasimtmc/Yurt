# coolicons, bulk-round stili

plyGround uygulamalarının (Konrul, Sergi, Tını, Raf ve gelecektekiler) ortak ikonları. Kasım'ın kararı, 2026-12-26.

- Kaynak: coolicons, Kryston Schwarze (https://github.com/krystonschwarze/coolicons), Iconify API'sinden
  2026-12-26'da indirildi. Bulk-round stilindeki 2.084 ikonun hepsi.
- Lisans: MIT (`LICENSE`). Ekranda kaynak göstermek gerekmez. Ama ikonu kullanan her uygulama bu lisans metnini
  (telif satırıyla) deposunda ve dağıttığı paketin lisansları arasında saklamalıdır.
- `svg/<ad>.svg`: 24×24, adlar Iconify'daki `-bulk-round` eki atılmış hâli (`bell.svg` = `coolicons:bell-bulk-round`).
  `iconify-collection.json`: kategoriler ve adlar (ad aramak için).

## Çizim
Her ikon yalnızca `<path>`lerden oluşur ve tek renkle (`currentColor`) çizilir:
- gövde: `fill-opacity=".4"` olan yol(lar), rengin %40'ı;
- ayrıntılar: tam renk.

Temanın rengiyle boyanmalıdır (Icon'un tint'i / LocalContentColor); renk sabitlenmez. KompozR'da en temizi, yolları
`ImageVector` olarak tanımlamak (`path(fill = SolidColor(Color.Black), fillAlpha = 0.4f) { … }` gövde için, ayrıntılar
alfa 1) ve `Icon(...)` ile çizmektir; böylece koyu ve açık temada kendiliğinden doğru renkte olur.

## Kullanım
Bu klasördeki dosyaları değiştirmeyin. Uygulamanıza lazım olan ikonları kendi deponuza kopyalayın (ya da yollarını
`ImageVector`'e aktarın) ve `LICENSE`'ı yanına koyun.
