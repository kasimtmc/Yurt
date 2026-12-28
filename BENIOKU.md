# Yurt

Rust ile sıfırdan yazılan bir Linux dağıtımı. Masaüstü kompozr üzerine kurulacak; kod çalışmaları
kompozr tamamlanınca başlayacak. Şimdilik bu klasörde kimlik ve planlama çalışmaları var.

Nerede kalındığı, verilen kararlar ve sıradaki işler: [DEVIR.md](DEVIR.md)

## Klasörler

```
planlar/                    Uygulama planları
Tasarım/
  sistem/                   İlk ISO tasarım belgesi (+ ekler), compositor seçenekleri ve
                            Yurt bileşenleri.xlsx (Tamga, Yula, Ocak, Sandık... adları ve durumları)
  tasarim-cizgisi/          Yurt tasarım çizgisi: bütün uygulamaların ortak tasarım dili
                            (yurt-tasarim-cizgisi.md), örnek penceresi ve Android zeminleri (gorseller/)
  marka/                    Seçilen logo (gerili yay) ve tüm kullanım dosyaları; açılış animasyonu
                            (siyah zemin: açılış, bekleme döngüsü, D'nin panel simgesine uçtuğu
                            çıkış) ve onu üreten betikler. Ayrıntılar: BENIOKU.txt
  yurt-marka.zip            marka/ klasörünün paylaşılabilir arşivi
  alternatif/               Seçilmeyen logo fikirleri, taslakların tasarım projesi ve
                            bozkır sahneli "Kurulum" açılış animasyonu (mürekkep sürümü)
  duvar-kagitlari/          Bozkır ve göl temalı 2560x1440 duvar kağıtları
  ilham/                    Görsel ilham ve referans kaynakları
  ikonlar/                  Ortak ikonlar: coolicons bulk-round (MIT), her uygulama gerekenini kopyalar
```

## Renkler

| Ad | Kod | Kullanım |
|---|---|---|
| Koyu | `#2B2420` | Logo, metin |
| Açık | `#F3EEE5` | Zemin, koyu zeminde logo |
| Turkuaz | `#41B4CE` | Yalnızca koyu zeminde |
| Koyu turkuaz | `#237386` | Açık zeminde turkuaz yerine |
