# Yurt

Rust ile sıfırdan yazılan bir Linux dağıtımı. Masaüstü kompozr üzerine kurulacak. Kod çalışmaları
başladı: `kabuk/` klasöründe kabuk programları (Tamga ve Yula) var. Kimlik ve planlama
çalışmaları da bu klasörde duruyor.

Nerede kalındığı, verilen kararlar ve sıradaki işler: `DEVIR.md` (yalnızca yerelde, depoda yok)

## Klasörler

```
kabuk/                      Kabuk programları (Rust)
  yurt-kabuk/               Ortak kitaplık: pencere listesi, .desktop okuma, tasarım değerleri,
                            Tamga–Yula durum kanalı, Yula ayarı
  tamga/                    Üst panel
  yula/                     Başlatıcı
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

## Tamga ve Yula

1. Derleme. Depo kökünde:

```bash
cargo build --release -p tamga -p yula
```

KompozR'ın katman penceresi ve köşe düzeltmesi olan bir çalışma ağacı gerekir (`layer-window` dalı, `6e864650`).
Yol `kabuk/tamga/Cargo.toml` ve `kabuk/yula/Cargo.toml` içinde yazılı:
`/mnt/Data/Projects/KompozR/.claude/worktrees/s20-layer-corners`. Bu geçici; KompozR'daki iş birleşince kalkacak.

2. İç içe cosmic-comp'ta deneme. Çalışan bir Wayland oturumunda terminalden başlat; pencere olarak
açılır ve kendi soketini oluşturur (örneğin `wayland-2`):

```bash
cosmic-comp
ls $XDG_RUNTIME_DIR
```

Açılan pencerenin içinde:

```bash
export PATH="$PWD/target/release:$PATH"
WAYLAND_DISPLAY=wayland-2 XDG_CURRENT_DESKTOP=Yurt tamga &
WAYLAND_DISPLAY=wayland-2 yula
```

Tamga'daki Yurt simgesi `yula` komutunu PATH'te arar; bu yüzden `target/release` PATH'te olmalı.

İlk `yula` yerleşik başlatıcıyı başlatır ve gösterir. Sonraki her `yula` onu açıp kapatır ve hemen
döner. Not: iç içe pencereye odaklanmak için içine tıklamak dışarı tıklama sayılır ve Yula'yı
kapatır; odağı başlık çubuğundan ver.

3. Ayar. `~/.config/yurt/yula.toml` (`XDG_CONFIG_HOME` varsa orada `yurt/yula.toml`):

```toml
gorunum = "kutu"   # varsayılan; "tam-ekran" ya da "menu" da olur
```

Dosya Yula her açıldığında okunur; değişiklik bir sonraki açılışta geçerli olur. Bilinmeyen değer
günlüğe yazılır ve kutu kullanılır.

4. Super kısayolu. COSMIC Ayarlar → Klavye → Klavye kısayolları → Özel kısayollar yolundan Super
tuşunu elle `yula` komutuna bağla:

```bash
yula
```

İç içe denemede bunu deneyemedik, çünkü Super'i ana masaüstü tutuyor. Plan 5 bunu oturum paketiyle
getirecek.

5. Testler:

```bash
cargo test --workspace
```

Kompozitörsüz ekran görüntüsü için Tamga örnek pencerelerle açılabilir (`cok` yirmi pencere ve uzun bir başlık verir):

```bash
env -u WAYLAND_DISPLAY -u DISPLAY YURT_ORNEK_PENCERELER=1 KOMPOZ_HEADLESS=1 \
    KOMPOZ_SCRIPT="wait 30; shot tamga.png; quit" target/release/tamga
```

6. Bilinen eksikler: bulanıklık yapan bir kompozitörde Tamga ve Yula'nın köşeleri, KompozR'daki
layer-window köşe işi gelene kadar kare bulanık görünür. Tepsi ve çalışma alanları sonra gelecek.
