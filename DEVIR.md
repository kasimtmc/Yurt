# Yurt: devir belgesi

Son güncelleme: 20 Aralık 2026

Bu belge, projeyi devralacak kişinin (ya da yeni bir Claude oturumunun) nerede kalındığını,
hangi kararların neden verildiğini ve sırada ne olduğunu tek yerden görmesi için yazıldı.
Dosyaların ayrıntılı açıklamaları ilgili klasörlerdeki BENIOKU dosyalarındadır; burada tekrar
edilmez, gösterilir.

## 1. Proje ne, durum ne

Yurt, Rust ile sıfırdan yazılacak bir Linux dağıtımı. Masaüstü, kullanıcının ayrı projesi
**kompozr** üzerine kurulacak. **Dağıtımın kodu henüz yazılmadı**: kompozr tamamlanınca başlanacak.
O zamana kadar bu klasörde yalnızca kimlik (marka) ve planlama çalışmaları var.

| Alan | Durum |
|---|---|
| Logo, ikonlar, yazı, yatay kilitler | Bitti (`Tasarım/marka/`) |
| Açılış animasyonu (açılış + bekleme döngüsü + panele çıkış) | Bitti; panelin asıl konumu bekleniyor |
| Mürekkep/suluboya sahneli "Kurulum" animasyonu | Bitti, alternatif olarak saklanıyor |
| Duvar kağıtları | Birkaç aday var (`Tasarım/duvar-kagitlari/`) |
| Masaüstü bileşen adları | Tabloda (`Tasarım/sistem/Yurt bileşenleri.xlsx`) |
| Compositor | cosmic-comp seçildi (serbest pencereli; sonra Smithay ile kendi compositor'ımız). Deneme bulguları tasarım belgesinin §11'inde |
| Plan 1 (cosmic denemesi + KompozR katman penceresi) | Bitti: KompozR'a `Window(…, layer)` API'si eklendi, `layer-window` dalı `31fc0796`, KompozR liderinin birleştirmesini bekliyor |
| Dağıtım kodu | Başlamadı; sıradaki plan 2: Tamga ve Yula ilk sürüm |
| Git | Depo var (`origin`: github.com/kasimtmc/Yurt). `main` yalnızca ilk commit'te (README.md); tüm çalışmalar `marka-ve-acilis` dalında commit edildi, henüz push edilmedi ve `main`'e birleştirilmedi |

## 2. Klasör haritası

```
BENIOKU.md                  Projeye genel bakış, renk tablosu
DEVIR.md                    Bu belge
README.md                   GitHub için tek satırlık başlık
planlar/                    Uygulama planları (ajanların görev görev izlediği belgeler)
Tasarım/                    Bütün tasarım işleri ve tasarım belgeleri
  sistem/                   Dağıtımın tasarımı: ilk ISO tasarım belgesi (+ ekler/ ekran görüntüleri),
                            compositor seçenekleri, Yurt bileşenleri.xlsx (Tamga, Yula, Ocak, Sandık...)
  tasarim-cizgisi/          Uygulamaların ortak tasarım dili (yurt-tasarim-cizgisi.md) ve örnek
                            görseller (gorseller/)
  marka/                    SEÇİLEN marka: logo, ikon, yazı, yatay, animasyon, kaynak betikler
                            -> marka/BENIOKU.txt
  yurt-marka.zip            marka/ klasörünün arşivi (marka/ her değiştiğinde yeniden üretilmeli)
  ikonlar/                  Ortak ikonlar: coolicons bulk-round (MIT), her uygulama gerekenini kopyalar
  alternatif/               Seçilmeyen logo fikirleri, tasarım tuvali, mürekkep sahneli animasyon
                            -> alternatif/BENIOKU.txt, alternatif/acilis-murekkep/BENIOKU.txt
  duvar-kagitlari/          Bozkır ve göl temalı görseller
  ilham/                    Referans görseller
```

## 3. Verilmiş kararlar (değiştirmeden önce kullanıcıya sorun)

**Marka**
- Ana logo **gerili yay**: Göktürk kalın y harfi (𐰖) kirişi geriye çekilmiş bir yay olarak.
  Elenenler: yurt silüeti, şanırak, Göktürk damgası (`alternatif/`).
- Yazı: "Yurt" Oxanium Bold; Göktürk harfleri ve yay kavisi Noto Sans Old Turkic (ikisi de OFL).
- **Göktürk yazısı sağdan sola.** "yurt" = y (𐰖) u (𐰆) r (𐰺) t (𐱃). Ekranda soldan sağa bakınca
  t r u y görünür; animasyonda da harfler sağdan sola (y önce) belirir.
- Renkler: koyu `#2B2420`, açık `#F3EEE5`, turkuaz `#41B4CE`, koyu turkuaz `#237386`.
  **Turkuaz `#41B4CE` yalnızca koyu zeminde**, açık zeminde her zaman `#237386`.
- 16/22/24 piksellik ikonlar elle piksele oturtulmuş ayrı çizimlerdir; küçük boylarda büyük
  SVG'yi küçültmeyin.

**Animasyon**
- Kullanıcı kodla çizilmiş illüstrasyonu ("çöp adam") beğenmedi. Kural: **sanat yapay zekâ
  görsellerinden** (Figma / Canva bağlayıcıları, gravür / mürekkep çizimi, hafif turkuaz suluboya),
  **hareket ve kod Claude'dan**. Yurt Türk (Kazak–Kırgız) yurdu olmalı, Moğol ger'i değil.
- Marka animasyonu **sahnesizdir**: siyah zemin, ekranın ortasında yay, ok ve yazılar.
  Mürekkep sahneli sürüm (`alternatif/acilis-murekkep/`) beğenildi ama markaya sahnesiz sürüm girdi.

**Çalışma biçimi**
- Kullanıcı Türkçe yazar; belgeler Türkçe.
- Silinecek dosyalar **çöp kutusuna** taşınır (`gio trash`), kalıcı silme yapılmaz.
- Kullanıcı istemeden commit / push yapılmaz.

## 4. Açılış animasyonu (marka): nasıl çalışır, nasıl bağlanır

Dosyalar `Tasarım/marka/animasyon/`, kaynak `Tasarım/marka/kaynak/acilis.py`.
Tek kaynak bu betik: SVG'yi ve onu saran HTML'i o üretir. Elle SVG düzenlemeyin, betiği değiştirip
yeniden üretin.

Üç bölüm:

1. **Açılış (3,8 sn, bir kez):** yay çizilir (0,3–0,95), ip takılır ve gerilir, ok bırakılır
   (1,95). Ok "Yurt"un üstünden geçerken harfler belirir (2,0–2,35), ardından Göktürk sağdan
   sola gelir. Ip titreşip logodaki gergin hâline döner.
2. **Bekleme döngüsü (3,2 sn'lik tur, sistem hazır olana kadar):** ip hafifçe gerilip bırakılır,
   okun yolundan turkuaz ışık geçer, harfler ışığı yakalar, Göktürk harfleri sağdan sola parıldar.
   Turun ilk ve son karesi piksel piksel aynıdır (ek yeri görünmez).
3. **Çıkış (1,5 sn):** yazılar söner, D küçülerek panel simgesinin yerine kavisle uçar, çizgileri
   panel simgesinin kalınlığına varır, sonunda 22 piksellik keskin panel simgesine
   (`ikon/svg/yurt-ikon-panel-acik-22.svg`) geçer. Panel/tepsi çizilmez.

Bağlantı noktaları (`yurt-acilis.html` içinde):

| Ne | Nasıl |
|---|---|
| Sistem hazır | `yurtHazir()` çağrılır. Açılış ya da süren bekleme turu bitince çıkış başlar. Promise döner. |
| Hedef konum | `yurtHazir({x, y, boyut})`: panel simgesi kutusunun sol üst köşesi ve kenarı, sayfa pikseli |
| Varsayılan hedef | `acilis.py` içinde `TRAY = dict(x=1878, y=5, boyut=22)` (şimdilik sağ üst köşe) |
| Bitti | Sayfa `document` üzerinde `yurt-bitti` olayını yayar; siyah zemin kalır |
| Deneme | `yurt-acilis.html?hazir=9` (9. sn'de hazır), `&tepsi=20,6,24` (hedef) |
| Hareketi azalt | Animasyon oynamaz, doğrudan son kare (logo) görünür |

Üretilmiş dosyalar: `yurt-acilis.svg`, `yurt-acilis.html`, `yurt-acilis.mp4` (açılış, 3,8 sn),
`yurt-bekleme.mp4` (bir tur, döngüyle oynatılır), `yurt-cikis.mp4` (çıkış, 2,6 sn). Hepsi
1920x1080, 30 kare/sn.

### Yeniden üretme

Gerekenler: Python 3 (ek paket yok), Node.js, Google Chrome (`/usr/bin/google-chrome-stable`
yolu `acilis-video.js` içinde sabit), ffmpeg, npm paketi puppeteer-core.

puppeteer-core'u marka klasörünün dışına kurun (zip'e `node_modules` girmesin). Betik onu
`~/yurt-araclar` içinde arar; başka yere kurduysanız yolu `YURT_ARACLAR` ortam değişkeniyle verin.
(`NODE_PATH` bu Node sürümünde işe yaramadı, kullanmayın.)

```bash
mkdir -p ~/yurt-araclar && cd ~/yurt-araclar && npm install puppeteer-core
```

```bash
cd "/mnt/Data/Project Yurt/Tasarım/marka/kaynak"
python3 acilis.py ../animasyon
node acilis-video.js ../animasyon/yurt-acilis.svg --video ../animasyon/yurt-acilis.mp4 3.8 30
node acilis-video.js ../animasyon/yurt-acilis.svg --video ../animasyon/yurt-bekleme.mp4 3.2 30 3.8
node acilis-video.js ../animasyon/yurt-acilis.svg --cikis ../animasyon/yurt-cikis.mp4 30
node acilis-video.js ../animasyon/yurt-acilis.svg /tmp/kareler 2.2 5.0   # tek tek PNG kareler
```

Sonra zip'i yeniden üretin (sistemde `zip` komutu yok, Python kullanılır):

```bash
cd "/mnt/Data/Project Yurt/Tasarım" && python3 -c "
import zipfile, os
with zipfile.ZipFile('yurt-marka.zip', 'w', zipfile.ZIP_DEFLATED) as z:
    for r, d, f in os.walk('marka'):
        d.sort(); z.write(r, r + '/')
        for n in sorted(f): z.write(os.path.join(r, n))
"
```

Ayarlanabilir değerler `acilis.py`'nin başında: zaman çizelgesi (`INTRO`, `LOOP`, `EXIT`, `T`, `L`),
okun hızı (`V0`, `ACC`; yazının belirme zamanı bundan hesaplanır), yerleşim, renkler, `TRAY`.

## 5. Açık işler ve sıradaki adımlar

1. **Panel simgesinin asıl konumu.** kompozr/panel tasarımı netleşince `TRAY` ya da
   `yurtHazir({x, y, boyut})` ile verilecek. 22 dışındaki boylarda şimdilik 22'lik piksel çizim
   ölçekleniyor; 16 ve 24 piksellik özel çizimler (`ikon/svg/yurt-ikon-panel-acik-16/24.svg`)
   bağlanmadı.
2. **Animasyonun gerçek açılışta nasıl oynatılacağı belli değil.** Şu an tarayıcıda çalışan
   SVG/HTML ve MP4 var. Önyükleme ekranı (Plymouth benzeri), kompozr içinde bir Rust çizici ya da
   bir web görünümü olabilir; karar kompozr'a bağlı. Hareket tamamen `acilis.py`'deki fonksiyonlardan
   (nock, tip, nock_loop, pulse_x...) geldiği için başka bir çiziciye taşınabilir.
3. **Çıkıştan masaüstüne geçiş** (siyah zeminin sönmesi, masaüstünün belirmesi) yapılmadı;
   şimdilik `yurt-bitti` olayıyla kurulum tarafına bırakıldı.
4. **Git:** her şey `marka-ve-acilis` dalında commit edildi; dal push edilmedi ve `main`'e
   birleştirilmedi. Büyük ikili dosyalar (mp4, png, zip, webp; toplam ~35 MB) şimdilik doğrudan
   depoda; ileride Git LFS ya da `.gitignore` kararı verilebilir.
5. **Lisans:** mürekkep sahnesindeki ve duvar kağıtlarındaki görseller yapay zekâ ürünü (Figma
   gpt-image-2.5, Canva). Marka kullanımı öncesi lisans koşulları kontrol edilmeli.
6. **Denenmemiş ortamlar:** animasyonlar yalnızca Chrome'da (headless dahil) denendi; Firefox ve
   gerçek donanımda denenmedi.

7. **cosmic-comp yaması:** KompozR uygulamaları çerçevesiz açılınca cosmic başlık çizmiyor ama turkuaz odak
   çizgisini yine çiziyor (bkz. `Tasarım/sistem/ekler/cosmic-ic-ice-katman-paneli.png`). Kapatan bir ayar
   bulunamadı; plan 4'teki yamalı cosmic-comp paketine girecek. Bulanıklık (ext-background-effect) iç içe
   oturumda görünmedi; gerçek bir TTY oturumunda yeniden denenmeli.
8. **Sıradaki planlar:** plan 2 Tamga ve Yula ilk sürüm (`yurt-kabuk` ile), plan 3 dört uygulamaya Yurt'ta kendi
   çerçeveleri, plan 4 PKGBUILD'ler ve yerel depo, plan 5 archiso profili, plan 6 Plymouth teması
   (`planlar/2026-12-28-plan-1-…md` sonundaki liste).

## 6. Diğer notlar

- Mürekkep sahneli animasyonun yeniden üretimi için ek gerekenler (numpy, scipy, Pillow) ve
  adımlar: `Tasarım/alternatif/acilis-murekkep/BENIOKU.txt`.
- Tasarım tuvali (`alternatif/taslaklar/*.dc.html`) doğrudan açılınca betikler engellenebilir;
  klasörde `python3 -I -m http.server` ile açın.
- Claude'un kalıcı belleği `~/.claude/projects/-mnt-Data-Project-Yurt/memory/` altında; proje
  hedefi ve animasyon kararları orada da kayıtlı.
