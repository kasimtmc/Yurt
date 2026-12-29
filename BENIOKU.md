# Yurt

Rust ile sıfırdan yazılan bir Linux dağıtımı. Masaüstü kompozr üzerine kurulacak. Kod çalışmaları
başladı: `kabuk/` klasöründe kabuk programları (Tamga ve Yula) var. Kimlik ve planlama
çalışmaları da bu klasörde duruyor.

## Klasörler

```
kabuk/                      Kabuk programları (Rust)
  yurt-kabuk/               Ortak kitaplık: pencere listesi, .desktop okuma, tasarım değerleri,
                            Tamga–Yula durum kanalı, Yula ayarı
  tamga/                    Üst panel
  yula/                     Başlatıcı
paketler/                   Elle yazılmış Arch paketleri: yurt-oturum (oturum, cosmic ayarları), yurt-marka
betikler/                   ortam-kur (temiz Arch ortamı), paketleri-derle (paketler ve yerel depo)
depo/                       Yerel pacman deposu (derlenir, git'te yok): x86_64/yurt.db, namcap.txt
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

KompozR, `kabuk/tamga/Cargo.toml` ve `kabuk/yula/Cargo.toml` içinde GitHub'dan bir revizyonla alınır:
`window-frame` dalı, `4fa1a46a` (v0.6.0'ın üstünde; katman penceresi, köşe düzeltmesi ve Yurt pencere çerçevesi bir
arada). Raf, Tını, Sergi ve Konrul da aynı revizyonu kullanır. Bu geçici; KompozR bu işi etiketleyince o etikete geçilecek.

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

## Paketleri derlemek

Yurt'un sekiz paketi (`yurt-oturum`, `yurt-marka`, Tamga, Yula, Raf, Tını, Sergi, Konrul) temiz bir Arch ortamında
(`devtools`) derlenir ve `depo/x86_64/` altındaki yerel pacman deposuna girer. İki komut da `sudo` ister:

1. Temiz ortam, bir kez (sonra çalıştırılırsa ortamı günceller): `~/yurt-derleme/chroot`

```bash
sudo betikler/ortam-kur
```

2. Paketler: adsız hepsi sırayla, adla yalnızca onlar (örnek: `sudo betikler/paketleri-derle konrul`)

```bash
sudo betikler/paketleri-derle
```

Kaynaklar commit edilmiş hâllerinden alınır (`~/yurt-derleme/kaynak/`): Yurt'unkiler deponun o anki dalından
(`YURT_DAL` ile değiştirilir), uygulamalar `yurt-cerceve` dalından (`UYGULAMA_DAL`).
Uygulamalar KompozR'ın paketleyicisiyle (`cargo xtask package linux --aur`) paketlenir.
Paketleyicinin yazmadığı birkaç şeyi betik ekler: Tamga'ya `NoDisplay`, simgeler için `hicolor-icon-theme`,
Konrul'a `libpipewire`, Sergi'ye isteğe bağlı `mpv`. `namcap`'in hatası derlemeyi durdurur; uyarıları
`depo/namcap.txt`'ye yazılır. Günlükler: `~/yurt-derleme/gunluk/<paket>.log`.

