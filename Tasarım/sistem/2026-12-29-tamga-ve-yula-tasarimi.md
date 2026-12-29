# Tamga ve Yula: ilk sürüm tasarımı (Plan 2)

29 Aralık 2026. Kasım'ın onayını bekliyor. Üst belge: `2026-12-28-ilk-iso-tasarimi.md` (aynı klasörde). Bu belge
oradaki §7'nin yerine geçer.

Etiketler: işaretsiz maddeler Kasım'ın kararı. **(Claude'un kararı)** ile işaretliler önerimdir; Kasım okurken
kontrol eder. Taslaklar: `.superpowers/brainstorm/601924-1798507184/content/` (`tamga-yerlesim.html`,
`yula-gorunum.html`; git'e girmez).

## 1. Amaç

Yurt'un masaüstünde ekranda görülen her şey Yurt'un olsun. Tamga (üst panel) ile Yula (başlatıcı), COSMIC'in panel,
dock ve başlatıcısının yerini alır. İlk ISO'nun başarı ölçütünde bu ikisi var: "Üstte Tamga, Yula'dan Konrul, Sergi,
Tını ve Raf açılabilir." Plan 2 bunları cosmic-comp üzerinde çalışır hâle getirir. Paketleme, oturum ve ISO sonraki
planların işi.

## 2. Hedefler, hedef olmayanlar, karşı hedefler

**Hedefler**
- Tamga: yüzen üst şerit; Yurt simgesi, açık pencereler listesi, saat ve tarih.
- Yula: uygulama arama ve açma; üç görünüm (kutu, tam ekran, menü), biri ayar dosyasıyla seçilir.
- `yurt-kabuk`: ikisinin ortak kitaplığı. Compositor'la konuşur, `.desktop` dosyalarını okur, Yurt'un renklerini
  ve cam zeminini tek yerde tutar.
- cosmic-comp'un iç içe (winit) oturumunda ve bir TTY oturumunda elle çalıştırılabilir.

**Hedef olmayanlar (Plan 2'de yok)**
- Sistem tepsisi (StatusNotifier). Kasım'ın kararıyla sonraya kaldı.
- Ses, ağ, pil, güç menüsü, takvim açılır penceresi, bildirimler (Elçi).
- Çalışma alanı göstergesi **(Claude'un kararı)**: protokol var (`ext-workspace`) ama ilk sürüme gerekmiyor.
- Pencere listesinde sağ tık menüsü, sürükleyip sıralama, pencere önizlemesi **(Claude'un kararı)**.
- Yula'da sık kullanılanlara göre sıralama, hesap makinesi, dosya arama **(Claude'un kararı)**.
- Ayar ekranı. Yula'nın görünümü şimdilik ayar dosyasından seçilir; ileride kişiselleştirme uygulaması aynı
  dosyayı yazar.
- Birden çok ekran **(Claude'un kararı)**: Tamga yalnızca bir ekranda (compositor'ın seçtiği) açılır. Hedef sanal
  makine, orada tek ekran var.
- Açılış animasyonunun çıkışı (D'nin Tamga simgesine uçuşu): Plan 6. Ama Tamga, simgesinin ekrandaki yerini
  bilecek biçimde yazılır; Plan 6 oraya bağlanacak.
- PKGBUILD, oturum betiği, Super kısayolunun sistem ayarı olarak kurulması: Plan 4 ve 5.

**Karşı hedefler (çalışsa bile başarısızlık sayılır)**
- COSMIC'e benzemek: görünüşte COSMIC'ten bir iz (renk, simge, düzen).
- Tamga'nın ya da Yula'nın COSMIC'e özgü protokole doğrudan bağlanması. COSMIC'e özgü her şey `yurt-kabuk`'ta tek
  bir değiştirilebilir dosyanın arkasında durur. Yurt compositor'ı geldiğinde Tamga ve Yula değişmemeli.
- Yula'nın açılırken gecikmesi. Yula arka planda hazır bekler; açılış bir pencere gösterme kadar hızlı olmalı.

## 3. Yaklaşımlar

**Açık pencereleri okuma ve yönetme**
- **A. `yurt-kabuk` kendi Wayland bağlantısını açar (seçildi, Kasım).** Smithay ekibinin `wayland-client` ve
  `wayland-protocols` crate'leriyle. Liste `ext-foreign-toplevel-list-v1` ile okunur (standart). Öne getirme ve
  küçültme bugün yalnızca `zcosmic_toplevel_manager_v1` ile yapılabiliyor (cosmic-comp'ta
  `zwlr_foreign_toplevel_manager_v1` yok; üst belge §11). Bu kısım tek bir dosyada durur; Yurt compositor'ında
  standart ya da kendi protokolümüzle değiştirilir. Bedeli: KompozR'ın kendi Wayland bağlantısının yanında ikinci bir
  bağlantı. Bu bir sorun değil; panel ve görev çubukları böyle çalışır.
- B. KompozR'a "açık pencereler" API'si eklemek: Bir uygulama çatısı için yanlış yer; KompozR'ın kendi kuralları ve
  sürüm döngüsü işi yavaşlatır. Elendi.
- C. Bir yardımcı süreç (D-Bus servisi): Ek süreç ve ek arayüz, ilk sürüm için gereksiz. Elendi.

**Tamga'nın yerleşimi** (taslak: `tamga-yerlesim.html`)
- A. Tam genişlik, üst kenara yapışık.
- **B. Yüzen şerit (seçildi, Kasım).**
- C. Yüzen şerit, pencereler ortada.

**Yula'nın görünümü** (taslak: `yula-gorunum.html`)
- A. Ortada cam kutu. B. Tam ekran. C. Yurt simgesinin altından açılan menü.
- **Üçü de seçenek (Kasım).** Varsayılan A **(Claude'un kararı)**: yüzen Tamga'yla aynı dilde, masaüstünü
  kapatmıyor.

## 4. Yapı

Yurt deposu bir Rust çalışma alanı olur (üst belge §6):

```
Cargo.toml            çalışma alanı
kabuk/
  yurt-kabuk/         kitaplık
  tamga/              panel (KompozR uygulaması, ikili: tamga)
  yula/               başlatıcı (KompozR uygulaması, ikili: yula)
```

- KompozR, birleşme olana kadar `layer-window` dalının bir commit'ine (bugün `a727cc5f`) git bağımlılığı olarak
  sabitlenir; birleşince `main`'in o commit'ine ya da bir sonraki etikete geçilir **(Claude'un kararı)**.
- Wayland crate'leri: `wayland-client` 0.31, `wayland-protocols` 0.32 (içinde
  `staging/ext-foreign-toplevel-list-v1` var) ve `wayland-scanner` 0.31 yerel cargo önbelleğinde; `--offline`
  derlenir, indirme gerekmez.
- COSMIC'in iki protokolü (`zcosmic_toplevel_info_v1`, `zcosmic_toplevel_manager_v1`) hiçbir crate'te ve diskte yok.
  XML dosyaları pop-os/cosmic-protocols deposundan bir kez indirilip `kabuk/yurt-kabuk/protokoller/` altına konur ve
  `wayland-scanner` ile bağlanır (`cosmic-protocols` git crate'i kullanılmaz) **(Claude'un kararı)**. İndirme Kasım'ın
  onayıyla olur; lisansları indirmeden önce kontrol edilir ve dosyanın başına kaynağı yazılır.
  - **İndirildi (29.12.2026, Kasım'ın onayıyla):** `cosmic-toplevel-info-unstable-v1.xml` (arayüz sürümü 3) ve
    `cosmic-toplevel-management-unstable-v1.xml` (sürüm 4), pop-os/cosmic-protocols `7410f60f`. cosmic-comp 1.12.0'ın
    duyurduğu sürümlerle aynı. Lisans: XML'lerin kendi izin metni (MIT benzeri, "Permission to use, copy, modify,
    distribute…"), depo MIT. Şimdilik geçici klasörde; Plan 2'nin ilk görevi depoya koyar.
  - Bilgi protokolünde `get_cosmic_toplevel` isteği var: standart listedeki kayıt COSMIC kaydına çevrilebiliyor.
    COSMIC'in kendi eski liste olayları "deprecated"; yani COSMIC de standart listeyi önce koyuyor.
- Başka yeni crate indirmek de Kasım'ın onayıyla olur.
- Commit'ler: Tamga ve Yula görsel sistem bileşeni olduğu için `Co-Authored-By` satırı **taşımaz** (Kasım'ın kuralı).
  `yurt-kabuk`'un compositor katmanı sistem işi sayılır; ama tek commit'te ikisi karışırsa satır konmaz ya da Kasım'a
  sorulur.

## 5. yurt-kabuk

Üç parça **(Claude'un kararı: bölümleme)**:

1. **Pencereler** (`pencereler` modülü). Dışarıya compositor'dan bağımsız bir arayüz verir:
   - Bir pencere kaydı: kimlik, başlık, `app_id`, etkin mi, küçültülmüş mü.
   - Liste değişince haber veren bir akış (KompozR'ın durumuna bağlanabilecek biçimde).
   - Komutlar: öne getir (etkinleştir), küçült.
   - Arkasında iki dosya: `ext-foreign-toplevel-list` okuyucu (standart) ve `zcosmic_toplevel_info_v1` /
     `zcosmic_toplevel_manager_v1` ile durum ve komutlar (COSMIC'e özgü). "Etkin" ve "küçültülmüş" durumu standart
     listede yok; COSMIC'in bilgi protokolünden gelir (standart kaydı `get_cosmic_toplevel` ile COSMIC kaydına
     çevirerek). Yurt compositor'ında yalnızca bu ikinci dosya değişir.
   - Plan 2'nin ilk görevi bu eşleşmenin cosmic-comp 1.12.0'da çalıştığını küçük bir denemeyle gösterir. Çalışmazsa
     COSMIC dosyası tek kaynak olur (liste de oradan gelir); dışarıya verilen arayüz aynı kalır **(Claude'un kararı)**.
   - Kendi Wayland bağlantısını ayrı bir iş parçacığında tutar; bağlantı koparsa liste boşalır ve Tamga çökmez.
2. **Uygulamalar** (`uygulamalar` modülü): `.desktop` okuma ve başlatma (§7).
3. **Görünüm** (`gorunum` modülü): tasarım çizgisinin renkleri (`#2B2420`, `#F3EEE5`, `#41B4CE`, `#237386`, şeftali
   vurgu), cam zemin oranları (bulanıkken açıkta %75, koyuda %65; bulanıklık yoksa %92), köşe yarıçapları ve
   boşluklar. Tamga ile Yula bu değerleri buradan alır.

Tema: sistemin açık/koyu tercihini izler (KompozR'ın sistem teması); ISO'da varsayılan koyu **(Claude'un kararı)**.

## 6. Tamga

**Pencere:** `Window(layer = WindowLayer(anchor = Top, level = Top, keyboard = None, reserve_space = true,
margin = 8.dp))`, `transparent = true`, cam zemin (bulanıklık bölgesi yalnızca şerit). Büyütülmüş pencereler
şeridin altından başlar: cosmic-comp'ta exclusive zone kalınlık kadardır, kenar boşluğunu compositor ekler (Plan 1
bulgusu).

**Genişlik:** ekranın tamamı eksi iki yanda 8 dp (`Top` bağı şeridi yatayda gerer); Yurt simgesi en solda, saat en
sağda. İçeriğe göre daralan bir şerit değil (taslak B).

**Ölçüler (Claude'un kararı; taslağa göre):** yükseklik 36 dp, köşe yarıçapı 12 dp, iç yatay boşluk 8 dp, hafif gölge.
Yurt simgesi 22 piksel (marka paketindeki `ikon/svg/yurt-ikon-currentColor-22.svg`, açık zeminde `#F3EEE5`).

**Soldan sağa:**
1. **Yurt simgesi.** Tıklanınca `yula` komutunu çalıştırır (aç/kapa). Yula açıkken simge mavi (`#41B4CE`) olur
   **(Claude'un kararı)**. Bunun için Yula açık/kapalı durumunu yayınlar (§8, "durum kanalı"). Simgenin ekrandaki yeri
   ve boyutu dışarıdan okunabilir tutulur (Plan 6 ve Yula'nın menü görünümü için).
2. **Açık pencereler.** Her pencere bir düğme: uygulamanın simgesi (`app_id` → `.desktop` → simge) ve başlığı.
   - Etkin pencerenin düğmesi açık zeminli, altında mavi bir çizgi.
   - Küçültülmüş pencere soluk **(Claude'un kararı)**.
   - Tıklama: pencere etkin değilse öne getirir; etkinse küçültür **(Claude'un kararı)**.
   - Sıra: açılış sırası; yeni pencere sona eklenir **(Claude'un kararı)**.
   - Yer yetmezse önce başlıklar kısalır (üç nokta), sonra düğmeler yalnızca simgeye iner **(Claude'un kararı)**.
   - Tamga'nın ve Yula'nın kendi katman pencereleri listede görünmez (katman yüzeyleri toplevel değildir).
3. **Saat ve tarih**, sağda: `Sal 29 Ara · 14:32`. Türkçe kısa gün ve ay adları, 24 saat, yerel saat dilimi;
   dakika dönerken güncellenir **(Claude'un kararı)**. Tıklamak şimdilik bir şey yapmaz.

## 7. Uygulamalar (`.desktop`)

**(Claude'un kararları; ayrıntı uygulayıcıya)**
- `$XDG_DATA_HOME/applications` ve `$XDG_DATA_DIRS`'ın her birinin `applications` klasörü; aynı kimlik önce
  bulunanı kazanır (XDG kuralı).
- Gösterilmez: `NoDisplay=true`, `Hidden=true`, `Type` `Application` değilse, `OnlyShowIn` `Yurt`'u içermiyorsa,
  `NotShowIn` `Yurt`'u içeriyorsa. (Oturum `XDG_CURRENT_DESKTOP=Yurt` koyacak; üst belge §5.)
- Ad: `Name[tr]` varsa o, yoksa `Name`. Aramada `Name`, `GenericName` ve `Keywords` (Türkçe çevirileri dahil).
- Simge: `Icon` alanı; tam yolsa doğrudan, adsa simge temasından (hicolor ve ISO'nun teması). Bulunamazsa
  taslaktaki gibi renkli kare üstünde baş harf. (KompozR'da bunu çözen bir parça varsa, ör. `kompoz-file-icons`,
  önce ona bakılır.)
- Başlatma: `Exec`'teki alan kodları (`%f %F %u %U %i %c %k`) atılır, komut kabuk kullanmadan, Tamga ve Yula'dan
  bağımsız bir süreç olarak çalıştırılır (onlar kapanınca uygulama kapanmamalı). `Terminal=true` olanlar ilk sürümde
  gösterilmez.
- Klasör değişince liste yenilenir (yeni kurulan uygulama Yula'yı yeniden başlatmadan görünür).

## 8. Yula

**Süreç:** Yula arka planda açık bekleyen tek bir süreçtir (`kompoz-single-instance`). `yula` komutu:
- Yula çalışmıyorsa başlatır ve görünür yapar.
- Çalışıyorsa çalışan kopyaya "aç/kapa" iletir ve hemen çıkar.
Hem Tamga'nın simgesi hem cosmic-comp'un Super kısayolu bu komutu çalıştırır. Yula zaten çalışıyorsa `yula` komutu
KompozR'ı hiç başlatmadan iletisini gönderip çıkar (ör. `main`'in başında tek-kopya adına yalnızca bir çağrı); böylece
Super'e basmakla Yula'nın görünmesi arasında fark edilir bir gecikme olmaz **(Claude'un kararı)**. Tek ikili kalır. (Kısayolun cosmic ayarlarına
yazılması oturum paketinin işi, Plan 5; Plan 2'de nasıl elle kurulacağı BENIOKU'ya yazılır.)

**Durum kanalı (Claude'un kararı):** Yula açılıp kapandıkça bunu duyurur; Tamga dinler ve simgesini boyar. Yol
uygulayıcıya bırakıldı (`kompoz-single-instance`'ın kanalı, `$XDG_RUNTIME_DIR` altında bir soket ya da D-Bus). Yula
çalışmıyorsa Tamga simgeyi kapalı gösterir.

**Pencere (üç görünümde aynı) (Claude'un kararı):** `WindowLayer(anchor = Fill, level = Overlay, keyboard =
Exclusive)`, saydam bir pencere bütün ekranı kaplar. İçerik bu pencerenin içinde çizilir. Görünür kutunun dışındaki
saydam alana tıklamak Yula'yı kapatır. Böylece "dışarı tıklayınca kapanır" her görünümde aynı yoldan çalışır.
Bulanıklık bölgesi: kutu ve menüde yalnızca kutu, tam ekranda bütün ekran. Yula, `Overlay` düzeyinde olduğu için
açıkken Tamga'nın üstünü de örter: Yurt simgesine (ya da Tamga'nın herhangi bir yerine) tıklamak "dışarı tıklama"
sayılır ve Yula'yı kapatır. Simgeyle kapatma bu yoldan çalışır; giriş bölgesinde delik açılmaz **(Claude'un
kararı)**. Uygulamada kutu ve menü iki pencereyle yapılır: KompozR bulanıklığı bütün pencereye
uyguladığı için bulanıklıksız, tam ekran bir yakalayıcı pencere ve onun üstünde bulanık kutu penceresi; tam ekran
görünüm tek penceredir **(planın kararı)**.

**Davranış (Kasım):**
- Açılınca arama kutusu odakta (mavi çerçeve) ve boş; bütün uygulamalar alfabetik sırada (Türkçe sıralama).
- Yazdıkça liste süzülür. Eşleşme büyük/küçük harf duyarsız; I, ı, İ ve i aynı harf sayılır (İngilizce adlar ve "tini" → Tını için; sıralama ve gösterim Türkçe kurallarla) **(son denetim kararı)**. Adın başında eşleşenler
  önce, sonra adın içinde, sonra GenericName ve Keywords'te eşleşenler **(Claude'un kararı: sıralama)**.
- İlk uygulama seçili (şeftali zemin). Oklar seçimi taşır; Enter seçileni açar ve Yula'yı kapatır.
- Tıklamak da açar ve kapatır.
- Esc (KompozR'da `on_close_request`), dışarı tıklamak ya da `yula` komutu Yula'yı kapatır. Kapanınca arama temizlenir.
- Hiçbir şey eşleşmezse "Uygulama bulunamadı" yazar **(Claude'un kararı)**.

**Görünümler:**

| Ayar değeri | Görünüm | Ayrıntı (Claude'un kararı, taslağa göre) |
|---|---|---|
| `kutu` (varsayılan) | Ortada cam kutu | Ekranın ortasında; üstte arama, altta 6 sütunlu simge ızgarası (simge 48 dp). Kutu en fazla ekran yüksekliğinin %70'i; aşınca ızgara kayar |
| `tam-ekran` | Tam ekran | Bütün ekran buzlanır (koyu cam). Arama üstte ortada, altında geniş ızgara (simge 64 dp, sütun sayısı genişliğe göre) |
| `menu` | Açılır menü | Tamga'nın Yurt simgesinin hemen altında, sol üstte; dar bir liste (simge 24 dp, yanında ad). En fazla ekran yüksekliğinin %60'ı; aşınca kayar |

`menu`'nün yeri Tamga'nın ölçülerinden gelir (8 dp kenar + 36 dp şerit + 8 dp aralık); değerler `yurt-kabuk`'un
`gorunum` modülünde ortak durur, Tamga ile Yula aynı sayıyı okur.

**Ayar dosyası (Claude'un kararı):** `$XDG_CONFIG_HOME/yurt/yula.toml` (yoksa `~/.config/yurt/yula.toml`):

```toml
gorunum = "kutu"   # "kutu" | "tam-ekran" | "menu"
```

- Dosya yoksa ya da değer tanınmıyorsa `kutu` kullanılır; tanınmayan değer bir kez günlüğe yazılır.
- Yula dosyayı her açılışta okur; değişiklik bir sonraki açılışta geçerli olur, yeniden başlatmak gerekmez.
- İleride kişiselleştirme uygulaması aynı dosyayı yazar.

## 9. Kısıtlar

- cosmic-comp'ta bulanıklık iç içe oturumda çizilmiyor (üst belge §11a). Cam zemin bulanık değilse %92 opaklık
  kullanılır (tasarım çizgisi). Gerçek oturumda bulanıklık yine yoksa çözüm yamalı cosmic-comp (Plan 4).
- Katman penceresi API'si KompozR'da henüz birleşmedi; Plan 2 `layer-window` dalına sabitlenir (§4).
- KompozR kuralları: `cargo … -j3 --offline`, `timeout` altında; ajanlar masaüstü ayarlarına dokunmaz, Kasım'ın
  Wayland oturumunda pencere açmaz, compositor başlatmaz. Ekran denemelerini (iç içe cosmic-comp) yönetici yapar.
- Yeni crate indirme ve kurma yalnızca Kasım'ın onayıyla.

## 10. Nasıl denenir (başarı ölçütü)

Plan 2'nin bitti sayılması iç içe cosmic-comp denemesine bağlıdır. TTY oturumundaki deneme (bulanıklık, gerçek Super
kısayolu) yönetici ile Kasım'ın yaptığı ek bir denemedir; Plan 2'yi bekletmez, bulguları üst belgeye yazılır
**(Claude'un kararı)**.

İç içe cosmic-comp içinde (`cosmic-comp` winit, `XDG_CURRENT_DESKTOP=Yurt`):
1. Tamga üstte, kenarlardan içeride yüzer; büyütülmüş bir pencere şeridin altından başlar.
2. Sergi ve Raf açılınca listede görünür, kapanınca kaybolur; etkin olan vurgulu.
3. Listedeki bir düğme pencereyi öne getirir, etkin pencerenin düğmesi onu küçültür.
4. Yurt simgesi Yula'yı açar ve kapatır; simge açıkken mavi.
5. Yula'da "ser" yazmak Sergi'yi bırakır, Enter Sergi'yi açar, Yula kapanır.
6. Esc ve dışarı tıklama Yula'yı kapatır.
7. `yula.toml`'da üç değerin her biri, bir sonraki açılışta o görünümü getirir.
8. Saat dakika dönerken değişir.

Otomatik testler: `.desktop` okuma ve süzme, arama sıralaması, Türkçe harf eşleşmesi, ayar dosyası okuma, pencere
listesinin durum değişiklikleri (protokolden bağımsız katmanda, sahte bir kaynakla).

### Deneme sonuçları (29.12.2026)

İç içe cosmic-comp 1.12.0, `plan-2-tamga-yula` dalının release derlemesi. Sergi ve Raf derli olmadığı için kcalc ve
KWrite kullanıldı. Tıklamalar ve tuşlar KompozR'ın `KOMPOZ_SCRIPT` betiğiyle (`sleep` ile süreye göre bekleyerek)
verildi, pencere durumu `yurt-kabuk`'un kendi bağlantısıyla okundu; görünüşe Kasım baktı.

1. **Geçti.** Şerit kenarlardan içeride; büyütülmüş KWrite şeridin altından başlıyor (Kasım baktı). Köşelerde kare
   bulanıklık görünüyor: KompozR katman pencerelerinde köşe yarıçapını bulanıklık bölgesine yansıtmıyor; düzeltmesi
   KompozR'ın `s20-layer-corners` dalında.
2. **Geçti.** Açılan pencere listeye giriyor, kapanan düşüyor; başlıklar doğru, etkin olan vurgulu.
3. **Geçti.** Etkin pencerenin düğmesi küçültüyor (düğme soluklaşıyor), küçültülmüşün düğmesi geri getirip öne alıyor,
   başka bir pencerenin düğmesi onu etkin yapıyor.
4. **Geçti.** Yurt simgesi Yula'yı açıp kapatıyor; Yula açıkken simge mavi. Bir denemede simge bir kez mavi olmadı,
   üç tekrarda yeniden görülmedi.
5. **Geçti** (Sergi yerine KWrite). "kwr" yazınca K Yaz kalıyor, Enter yeni bir KWrite açıyor, Yula kapanıyor.
6. **Geçti.** Dışarı tıklama üç görünümde kapatıyor. Esc ilk denemede kapatmıyordu (odaktaki arama alanı tuşu
   kullanıyordu); Yula artık Esc'yi kendisi karşılıyor ve üç görünümde kapatıyor.
7. **Geçti.** `yula.toml`'daki üç değer bir sonraki açılışta o görünümü getiriyor; menü Yurt simgesinin hemen altında
   açılıyor (Kasım baktı), kutu ikinci açılışta da tıklanabiliyor (Kasım baktı).
8. **Geçti.** Saat dakika dönerken 07:06'dan 07:07'ye geçti.

Notlar: Super kısayolu iç içe denemede sınanamadı (Super'i ana masaüstü tutuyor). kcalc'ın simgesi yalnızca breeze
temasında olduğu için Tamga'da harfli kare çıkıyor (§7: hicolor ve ISO'nun teması). Yurt simgesi `yula`'yı PATH'te
arar; denemede `target/release` PATH'e eklendi.

## 11. Uygulayıcıya bırakılanlar

- Durum kanalının yolu (§8).
- `wayland-client` olay döngüsünün KompozR'ın iş parçacığı ve durum modeliyle nasıl buluşacağı.
- Simge teması çözümünün ayrıntısı ve önbelleği.
- Türkçe sıralama için hangi yol (küçük bir karşılaştırma işlevi ya da bir crate; crate ise Kasım'ın onayı).
- Görev sırası ve testlerin ayrıntısı (Plan 2'nin işi).

## 12. Claude'un verdiği kararlar (Kasım onaylamadı, okurken kontrol edin)

- Yula'nın varsayılan görünümü `kutu`; seçim `~/.config/yurt/yula.toml`'daki `gorunum` anahtarıyla, bir sonraki
  açılışta geçerli.
- Yula açıkken Tamga'daki Yurt simgesinin mavi olması ve bunun için durum kanalı.
- Pencere düğmesine tıklama: etkin değilse öne getir, etkinse küçült. Küçültülmüş pencere soluk. Sıra açılış sırası.
- Tamga ölçüleri: 36 dp yükseklik, 8 dp kenar, 12 dp köşe.
- Saat biçimi `Sal 29 Ara · 14:32`.
- Yula'nın üç görünümde de bütün ekranı kaplayan saydam bir katman penceresi olması.
- `Terminal=true` uygulamaların ilk sürümde gösterilmemesi.
- Tek ekran; çalışma alanı göstergesi ve sık kullanılanlar yok.
- Tema sistemin açık/koyu tercihini izler, ISO'da koyu.
- COSMIC protokollerinin XML'lerini indirip depoya koymak (crate yerine); ilk görevde eşleşme denemesi.
- Tamga tam genişlik eksi 8 dp; Yula açıkken Tamga'ya tıklamak Yula'yı kapatır.
- `yula` komutu çalışan kopyaya KompozR'ı başlatmadan iletir.
- Bitti ölçütü iç içe oturum; TTY denemesi ek.
