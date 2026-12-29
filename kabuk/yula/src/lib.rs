//! Yula: Yurt'un başlatıcısı. Arka planda bekleyen tek bir süreçtir; `yula` komutu onu
//! açar ya da kapatır (`main.rs`). Uygulamaları arar ve açar; üç görünümü var (`kutu`,
//! `tam-ekran`, `menu`; `~/.config/yurt/yula.toml`).
//!
//! Kapalıyken hiç penceresi yoktur; uygulama bir `keep_alive` tutarak açık kalır.
//! Açılınca:
//! - `Kutu` ve `Menu`: bütün ekranı kaplayan, bulanıklıksız, saydam bir yakalayıcı pencere
//!   (tıklanınca kapatır; ekranın boyunu da o ölçer) ve onun üstünde bulanık kutu penceresi.
//! - `TamEkran`: tek, bulanık, tam ekran pencere.
//!
//! İkinci kopyaların iletisi KompozR'ın `SecondInstanceHandler`'ıyla arayüz iş parçacığında
//! gelir; Yula'nın sürekli bekleyen bir arka plan işi yoktur. Uygulama listesi ve simgeler
//! biten birer arka plan işiyle okunur.

#![allow(non_snake_case)]

pub mod gorunumler;
pub mod secim;

pub use secim::Secim;

use gorunumler::*;
use kompoz::prelude::*;
use kompoz::resources::SvgPainter;
use kompoz::ui::platform::SystemTheme;
use kompoz::ui::window::LocalWindowRegistry;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{self, Sender};
use std::time::SystemTime;
use yurt_kabuk::ayar::{Gorunum, ayar_yolu, gorunumu_oku};
use yurt_kabuk::durum::{DurumYayini, YulaDurumu, soket_yolu};
use yurt_kabuk::gorunum::{bas_harf, cam_opakligi, kare_renkleri, menu_yeri, renkler};
use yurt_kabuk::uygulamalar::{
    Uygulama, ara, baslat, simge_yolu, uygulama_klasorleri, uygulamalari_oku,
};

/// Tek kopya adı ve uygulama kimliği.
pub const KIMLIK: &str = "org.yurt.Yula";

/// Kutu penceresinin başlığı (`KOMPOZ_SCRIPT`'te `@Yula: shot …`).
pub const PENCERE_ADI: &str = "Yula";
/// Yakalayıcı pencerenin başlığı.
pub const YAKALAYICI_ADI: &str = "Yula yakalayıcı";

/// Pencere yokken uygulamayı açık tutan kaydın kimliği.
const TUTMA_KIMLIGI: u64 = 0x5955_4C41;
/// Seçili öğenin zemini: şeftali, %28 (taslaktaki `rgba(232,162,124,.28)`).
const SECIM_RENGI: u32 = 0xE8A27C;
const SECIM_OPAKLIGI: f32 = 0.28;
/// Tam ekran pencerenin ve yakalayıcının açılış boyutu (compositor bütün ekrana gerer;
/// başsız kipte ekran budur).
const ACILIS_EKRANI: (f32, f32) = (1920.0, 1080.0);

/// Klasörlerin değişiklik zamanları (olmayan ya da okunamayan klasör `None`). Aynıysa
/// uygulama listesi yeniden okunmaz.
pub fn klasor_zamanlari(klasorler: &[PathBuf]) -> Vec<Option<SystemTime>> {
    klasorler
        .iter()
        .map(|k| std::fs::metadata(k).and_then(|m| m.modified()).ok())
        .collect()
}

/// Durum kanalına yazan iş parçacığı. Yazma (en çok 500 ms bekleyebilir) arayüzü durdurmaz.
pub fn durum_yayincisi(yol: PathBuf) -> Sender<YulaDurumu> {
    let (gonder, al) = mpsc::channel::<YulaDurumu>();
    let sonuc = std::thread::Builder::new()
        .name("yula-durum".into())
        .spawn(move || {
            let mut yayin = DurumYayini::yeni(yol);
            while let Ok(d) = al.recv() {
                yayin.bildir(d);
            }
        });
    if let Err(hata) = sonuc {
        eprintln!("yula: durum iş parçacığı başlatılamadı: {hata}");
    }
    gonder
}

/// Ayardaki görünüm; her farklı uyarı günlüğe bir kez yazılır.
fn gorunumu_yukle(yol: &Path, yazilanlar: &RefCell<HashSet<String>>) -> Gorunum {
    let (gorunum, uyari) = gorunumu_oku(yol);
    if let Some(u) = uyari
        && yazilanlar.borrow_mut().insert(u.clone())
    {
        eprintln!("yula: {u}");
    }
    gorunum
}

/// `0xRRGGBB` ve opaklık.
fn renk(rgb: u32, opaklik: f32) -> Color {
    Color::new(
        ((rgb >> 16) & 0xFF) as f32 / 255.0,
        ((rgb >> 8) & 0xFF) as f32 / 255.0,
        (rgb & 0xFF) as f32 / 255.0,
        opaklik,
    )
}

/// Sistemin tercihi koyu mu; bilinmiyorsa koyu.
#[kompozable]
fn koyu_mu() -> bool {
    LocalSystemTheme.current() != SystemTheme::Light
}

/// Açma, kapama ve başlatma; arayüz iş parçacığında.
#[derive(Clone)]
struct Denetim {
    acik: MutableState<bool>,
    gorunum: MutableState<Gorunum>,
    /// Her açılışta artar (uygulama listesi o an yeniden okunur).
    acilis: MutableState<u64>,
    secim: Rc<RefCell<Secim>>,
    /// Seçim oklarla değişince artar.
    surum: MutableState<u64>,
    alan: TextFieldState,
    durum: Sender<YulaDurumu>,
    uyarilar: Rc<RefCell<HashSet<String>>>,
}

impl Denetim {
    fn ac(&self) {
        self.gorunum
            .set(gorunumu_yukle(&ayar_yolu(), &self.uyarilar));
        self.acilis.set(self.acilis.peek() + 1);
        self.acik.set(true);
        let _ = self.durum.send(YulaDurumu::Acik);
    }

    fn kapat(&self) {
        if !self.acik.peek() {
            return;
        }
        self.acik.set(false);
        self.secim.borrow_mut().temizle();
        self.alan.clear_text();
        self.surum.set(self.surum.peek() + 1);
        let _ = self.durum.send(YulaDurumu::Kapali);
    }

    fn degistir(&self) {
        if self.acik.peek() {
            self.kapat();
        } else {
            self.ac();
        }
    }

    /// Uygulamayı açar ve Yula'yı kapatır; açılamazsa (hata günlükte) Yula açık kalır.
    fn baslat(&self, u: &Uygulama) {
        if baslat(u).is_ok() {
            self.kapat();
        }
    }

    fn secimi_bildir(&self) {
        self.surum.set(self.surum.peek() + 1);
    }
}

/// Bir pencerenin içeriğinin, pencere düzeyindeki tuş işleyiciyle paylaştığı son durum.
#[derive(Clone, Default)]
struct Paylasilan {
    sonuclar: Rc<RefCell<Vec<Uygulama>>>,
    sutun: Rc<Cell<usize>>,
}

/// Bir uygulama simgesinin durumu.
#[derive(Clone)]
enum Simge {
    Yukleniyor,
    Var(Rc<dyn Painter>),
    Yok,
}

/// Okunan simgeler (açılışlar arasında saklanır) ve onları okuyan kapsam.
#[derive(Clone)]
struct Simgeler {
    depo: Rc<RefCell<HashMap<String, Simge>>>,
    surum: MutableState<u64>,
    kapsam: CoroutineScope,
}

impl Simgeler {
    /// `u`'nun `boyut_dp` simgesi; ilk soruluşta arka planda okunur (o zamana dek `None`).
    fn bul(&self, u: &Uygulama, boyut_dp: f32, yogunluk: Density) -> Option<Rc<dyn Painter>> {
        let ad = u.simge.clone()?;
        let px = (boyut_dp * yogunluk.density).ceil() as u32;
        let anahtar = format!("{}@{px}", u.kimlik);
        if let Some(s) = self.depo.borrow().get(&anahtar) {
            return match s {
                Simge::Var(p) => Some(p.clone()),
                _ => None,
            };
        }
        self.depo
            .borrow_mut()
            .insert(anahtar.clone(), Simge::Yukleniyor);
        let (depo, surum) = (self.depo.clone(), self.surum.clone());
        self.kapsam.launch(async move {
            let okunan = with_context_background(Dispatchers::IO, move || async move {
                let yol: PathBuf = simge_yolu(&ad, px)?;
                let bayt = std::fs::read(&yol).ok()?;
                Some((yol, bayt))
            })
            .await;
            let s = match okunan.and_then(|(yol, bayt)| simge_coz(&yol, &bayt, yogunluk)) {
                Some(p) => Simge::Var(p),
                None => Simge::Yok,
            };
            depo.borrow_mut().insert(anahtar, s);
            surum.set(surum.peek() + 1);
        });
        None
    }
}

/// Simge dosyasının baytlarından ressam: SVG ya da PNG (XPM desteklenmez: renkli kare).
fn simge_coz(yol: &Path, bayt: &[u8], yogunluk: Density) -> Option<Rc<dyn Painter>> {
    match yol.extension().and_then(|e| e.to_str()) {
        Some("svg") => SvgPainter::decode(bayt, yogunluk)
            .ok()
            .map(|p| Rc::new(p) as Rc<dyn Painter>),
        Some("png") => kompoz::resources::decode_to_image_bitmap(bayt)
            .ok()
            .map(|b| Rc::new(BitmapPainter(b)) as Rc<dyn Painter>),
        _ => None,
    }
}

/// Yula'nın bütünü: uygulamanın (penceresiz) kökünde çağrılır.
#[kompozable]
pub fn Yula() {
    // Pencere yokken de uygulama açık kalsın.
    let kayit = LocalWindowRegistry.current();
    DisposableEffect((), move || {
        if let Some(k) = kayit.clone() {
            k.hold_keep_alive(TUTMA_KIMLIGI);
        }
        let kayit = kayit.clone();
        on_dispose(move || {
            if let Some(k) = kayit {
                k.release_keep_alive(TUTMA_KIMLIGI);
            }
        })
    });

    let denetim = remember(|| {
        let uyarilar = Rc::new(RefCell::new(HashSet::new()));
        let durum = durum_yayincisi(soket_yolu());
        // İlk başlatmada Yula görünür açılır.
        let _ = durum.send(YulaDurumu::Acik);
        Denetim {
            acik: mutable_state_of(true),
            gorunum: mutable_state_of(gorunumu_yukle(&ayar_yolu(), &uyarilar)),
            acilis: mutable_state_of(1u64),
            secim: Rc::new(RefCell::new(Secim::default())),
            surum: mutable_state_of(0u64),
            alan: TextFieldState::new(""),
            durum,
            uyarilar,
        }
    });
    let ekran = remember(|| mutable_state_of(None::<(f32, f32)>));
    let uygulamalar = remember(|| mutable_state_of(Arc::new(Vec::<Uygulama>::new())));
    let yuklendi = remember(|| mutable_state_of(false));
    let zamanlar = remember(|| Rc::new(RefCell::new(None::<Vec<Option<SystemTime>>>)));
    let kapsam = remember_coroutine_scope();
    let simgeler = remember(move || Simgeler {
        depo: Rc::new(RefCell::new(HashMap::new())),
        surum: mutable_state_of(0u64),
        kapsam,
    });

    // Her açılışta uygulama listesi arka planda yeniden okunur; klasörler değişmediyse
    // önceki liste kalır.
    let acilis_no = denetim.acilis.get();
    LaunchedEffect(acilis_no, {
        let (uygulamalar, yuklendi, zamanlar) =
            (uygulamalar.clone(), yuklendi.clone(), zamanlar.clone());
        async move {
            let onceki = zamanlar.borrow().clone();
            let okunan = with_context_background(Dispatchers::IO, move || async move {
                let klasorler = uygulama_klasorleri();
                let simdi = klasor_zamanlari(&klasorler);
                if onceki.as_ref() == Some(&simdi) {
                    None
                } else {
                    Some((simdi, uygulamalari_oku(&klasorler)))
                }
            })
            .await;
            if let Some((z, liste)) = okunan {
                *zamanlar.borrow_mut() = Some(z);
                uygulamalar.set(Arc::new(liste));
            }
            yuklendi.set(true);
        }
    });

    // `yula` yeniden çalıştırıldı: aç/kapa.
    {
        let d = denetim.clone();
        SecondInstanceHandler(on_second_instance = move |_: SecondInstance| d.degistir());
    }

    if !denetim.acik.get() {
        return;
    }
    let icerik = IcerikVerisi {
        denetim: denetim.clone(),
        uygulamalar: uygulamalar.get(),
        yuklendi: yuklendi.get(),
        simgeler: simgeler.clone(),
        paylasilan: remember(Paylasilan::default),
    };
    match denetim.gorunum.get() {
        Gorunum::TamEkran => TamEkranPenceresi(icerik),
        gorunum => {
            YakalayiciPencere(denetim.clone(), ekran.clone());
            // Kutu, yakalayıcı ekranı ölçtükten sonra (ve onun üstünde) açılır.
            if let Some(e) = ekran.get() {
                KutuPenceresi(icerik, gorunum, e);
            }
        }
    }
}

/// Pencerelerin içeriğine gidenler.
#[derive(Clone)]
struct IcerikVerisi {
    denetim: Denetim,
    uygulamalar: Arc<Vec<Uygulama>>,
    yuklendi: bool,
    simgeler: Simgeler,
    paylasilan: Paylasilan,
}

/// Bir tuşun Yula'daki karşılığı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Eylem {
    /// Yula'yı kapat (Esc basıldı).
    Kapat,
    /// Seçili uygulamayı başlat (Enter basıldı).
    Baslat,
    /// Seçimi taşı.
    Tasi(Yon),
    /// Tuş Yula'nın, ama bu olayda yapılacak bir şey yok (bırakılan Esc, Enter ya da ok).
    Yut,
    /// Tuş Yula'nın değil (arama kutusuna gider).
    Birak,
}

/// Tuşun eylemi. Esc burada açıkça kapatır: arama kutusu odaktayken KompozR'ın "kullanılmamış
/// Esc `on_close_request`'i çağırır" kuralına güvenilemez (alan Esc'i kullanıyor).
fn tus_eylemi(tus: Key, tur: KeyEventType, gorunum: Gorunum) -> Eylem {
    let basildi = tur == KeyEventType::KeyDown;
    let yon = if tus == Key::Escape {
        return if basildi { Eylem::Kapat } else { Eylem::Yut };
    } else if tus == Key::Enter || tus == Key::NumPadEnter {
        return if basildi { Eylem::Baslat } else { Eylem::Yut };
    } else if tus == Key::DirectionDown {
        Yon::Asagi
    } else if tus == Key::DirectionUp {
        Yon::Yukari
    } else if tus == Key::DirectionRight {
        Yon::Sag
    } else if tus == Key::DirectionLeft {
        Yon::Sol
    } else {
        return Eylem::Birak;
    };
    // Menüde sağ/sol arama kutusunda imleci taşır.
    if gorunum == Gorunum::Menu && matches!(yon, Yon::Sag | Yon::Sol) {
        return Eylem::Birak;
    }
    if basildi {
        Eylem::Tasi(yon)
    } else {
        Eylem::Yut
    }
}

/// Enter'da başlatılacak uygulama. Alan metni son çizimdekinden (`secim.metin()`) farklıysa
/// (aynı karede yazılıp Enter'a basıldı) eski sonuçlar değil, güncel metnin ilk sonucu alınır.
fn baslatilacak(
    uygulamalar: &[Uygulama],
    alan_metni: &str,
    secim: &Secim,
    sonuclar: &[Uygulama],
) -> Option<Uygulama> {
    if alan_metni != secim.metin() {
        return ara(uygulamalar, alan_metni).first().map(|u| (*u).clone());
    }
    secim
        .secili(sonuclar.len())
        .and_then(|i| sonuclar.get(i).cloned())
}

/// Esc, Enter ve oklar (pencere düzeyinde, arama kutusundan önce). Kullanıldıysa `true`.
fn tus(icerik: &IcerikVerisi, gorunum: Gorunum, olay: &KeyEvent) -> bool {
    match tus_eylemi(olay.key, olay.r#type, gorunum) {
        Eylem::Kapat => {
            icerik.denetim.kapat();
            true
        }
        Eylem::Baslat => {
            let secilen = baslatilacak(
                &icerik.uygulamalar,
                &icerik.denetim.alan.text(),
                &icerik.denetim.secim.borrow(),
                &icerik.paylasilan.sonuclar.borrow(),
            );
            if let Some(u) = secilen {
                icerik.denetim.baslat(&u);
            }
            true
        }
        Eylem::Tasi(yon) => {
            let sayi = icerik.paylasilan.sonuclar.borrow().len();
            let sutun = icerik.paylasilan.sutun.get();
            let kullanildi = tasi(
                &mut icerik.denetim.secim.borrow_mut(),
                gorunum,
                yon,
                sutun,
                sayi,
            );
            if kullanildi {
                icerik.denetim.secimi_bildir();
            }
            kullanildi
        }
        Eylem::Yut => true,
        Eylem::Birak => false,
    }
}

/// Bütün ekranı kaplayan saydam pencere: tıklanınca Yula'yı kapatır; ekranın boyunu ölçer.
#[kompozable]
fn YakalayiciPencere(denetim: Denetim, ekran: MutableState<Option<(f32, f32)>>) {
    let kapat = denetim.clone();
    Window(
        on_close_request = move || kapat.kapat(),
        title = YAKALAYICI_ADI.to_string(),
        undecorated = true,
        transparent = true,
        resizable = false,
        layer = Some(named_args!(WindowLayer(
            anchor = LayerAnchor::Fill,
            level = LayerLevel::Overlay,
            keyboard = LayerKeyboard::None
        ))),
        state = remember_window_state(size = DpSize(ACILIS_EKRANI.0.dp(), ACILIS_EKRANI.1.dp())),
        content = move |_: &FrameWindowScope| {
            let (denetim, ekran) = (denetim.clone(), ekran.clone());
            BoxWithConstraints(
                modifier = Modifier.fill_max_size().clickable_indication_with(
                    None,
                    None,
                    true,
                    None,
                    None,
                    {
                        let d = denetim.clone();
                        move || d.kapat()
                    },
                ),
                content = move |k: &BoxWithConstraintsScope| {
                    let boyut = (k.max_width().0, k.max_height().0);
                    let ekran = ekran.clone();
                    SideEffect(move || {
                        if boyut.0.is_finite() && boyut.1.is_finite() && ekran.peek() != Some(boyut)
                        {
                            ekran.set(Some(boyut));
                        }
                    });
                },
            );
        },
    );
}

/// `Kutu` ya da `Menu`'nün bulanık penceresi.
#[kompozable]
fn KutuPenceresi(icerik: IcerikVerisi, gorunum: Gorunum, ekran: (f32, f32)) {
    let sayi = icerik.uygulamalar.len();
    let (genislik, yukseklik, anchor, margin) = if gorunum == Gorunum::Menu {
        // `TopLeft` + 8 dp boşluk: wlr-layer-shell, `exclusive_zone` 0 olan yüzeyi başka
        // yüzeylerin ayırdığı alanın (Tamga'nın 36 + 8 dp'si) dışına yerleştirir; kutu
        // böylece Tamga'nın hemen altına, `menu_yeri()` (8, 52) konumuna düşer. (İç içe
        // cosmic-comp denemesi, Görev 7, bunu doğrular.)
        let (g, y) = menu_kutusu_boyutu(ekran, sayi);
        (g, y, LayerAnchor::TopLeft, menu_yeri().0)
    } else {
        let (g, y) = kutu_boyutu(ekran, sayi);
        (g, y, LayerAnchor::Center, 0.0)
    };
    let boyut = DpSize(genislik.dp(), yukseklik.dp());
    let durum = remember_window_state(size = boyut);
    {
        let durum = durum.clone();
        SideEffect(move || {
            if durum.size() != boyut {
                durum.set_size(boyut);
            }
        });
    }
    let (kapat, tus_icerik) = (icerik.denetim.clone(), icerik.clone());
    Window(
        on_close_request = move || kapat.kapat(),
        title = PENCERE_ADI.to_string(),
        undecorated = true,
        transparent = true,
        resizable = false,
        corner_radius = KUTU_KOSE_DP.dp(),
        backdrop = WindowBackdrop::Blur,
        layer = Some(named_args!(WindowLayer(
            anchor = anchor,
            level = LayerLevel::Overlay,
            keyboard = LayerKeyboard::Exclusive,
            margin = margin.dp()
        ))),
        state = durum,
        on_preview_key_event = move |olay: &KeyEvent| tus(&tus_icerik, gorunum, olay),
        content = move |_: &FrameWindowScope| {
            let icerik = icerik.clone();
            if gorunum == Gorunum::Menu {
                MenuIcerigi(icerik);
            } else {
                KutuIcerigi(icerik);
            }
        },
    );
}

/// Camın zemini: kutuda temaya göre, bulanıklığa göre opak.
#[kompozable]
fn cam_rengi(koyu: bool) -> Color {
    let bulanik = LocalWindowBackdrop.current().is_blurred();
    renk(renkler(koyu).zemin, cam_opakligi(koyu, bulanik))
}

/// `Kutu`: üstte arama, altta 6 sütunlu ızgara. Köşeler içerikte yuvarlanır (katman
/// pencerelerinde KompozR `corner_radius` uygulamaz).
#[kompozable]
fn KutuIcerigi(icerik: IcerikVerisi) {
    let koyu = koyu_mu();
    let zemin = cam_rengi(koyu);
    let kose: Arc<dyn Shape> = Arc::new(RoundedCornerShape(KUTU_KOSE_DP.dp()));
    Column(
        modifier = Modifier
            .fill_max_size()
            .clip(RoundedCornerShape(KUTU_KOSE_DP.dp()))
            .background(zemin, kose)
            .padding(KUTU_IC_BOSLUK_DP.dp()),
        vertical_arrangement = Arrangement::spaced_by(BOLUM_ARASI_DP.dp()),
        content = move || {
            AramaKutusu(icerik.denetim.alan.clone(), koyu, Modifier.fill_max_width());
            Izgara(
                icerik.clone(),
                Gorunum::Kutu,
                KUTU_SUTUN,
                KUTU_SIMGE_DP,
                koyu,
            );
        },
    );
}

/// `Menu`: arama ve satır listesi.
#[kompozable]
fn MenuIcerigi(icerik: IcerikVerisi) {
    let koyu = koyu_mu();
    let zemin = cam_rengi(koyu);
    let kose: Arc<dyn Shape> = Arc::new(RoundedCornerShape(KUTU_KOSE_DP.dp()));
    Column(
        modifier = Modifier
            .fill_max_size()
            .clip(RoundedCornerShape(KUTU_KOSE_DP.dp()))
            .background(zemin, kose)
            .padding(MENU_IC_BOSLUK_DP.dp()),
        vertical_arrangement = Arrangement::spaced_by(BOLUM_ARASI_DP.dp()),
        content = move || {
            AramaKutusu(icerik.denetim.alan.clone(), koyu, Modifier.fill_max_width());
            Izgara(icerik.clone(), Gorunum::Menu, 1, MENU_SIMGE_DP, koyu);
        },
    );
}

/// `TamEkran`: tek, bulanık pencere; koyu cam zemin, üstte ortada arama, altında geniş ızgara.
#[kompozable]
fn TamEkranPenceresi(icerik: IcerikVerisi) {
    let (kapat, tus_icerik) = (icerik.denetim.clone(), icerik.clone());
    Window(
        on_close_request = move || kapat.kapat(),
        title = PENCERE_ADI.to_string(),
        undecorated = true,
        transparent = true,
        resizable = false,
        backdrop = WindowBackdrop::Blur,
        layer = Some(named_args!(WindowLayer(
            anchor = LayerAnchor::Fill,
            level = LayerLevel::Overlay,
            keyboard = LayerKeyboard::Exclusive
        ))),
        state = remember_window_state(size = DpSize(ACILIS_EKRANI.0.dp(), ACILIS_EKRANI.1.dp())),
        on_preview_key_event = move |olay: &KeyEvent| tus(&tus_icerik, Gorunum::TamEkran, olay),
        content = move |_: &FrameWindowScope| {
            let icerik = icerik.clone();
            // Tam ekran her zaman koyu cam.
            let zemin = cam_rengi(true);
            let d = icerik.denetim.clone();
            BoxWithConstraints(
                modifier = Modifier
                    .fill_max_size()
                    .background(zemin, Arc::new(RectangleShape) as Arc<dyn Shape>)
                    .clickable_indication_with(None, None, true, None, None, move || d.kapat()),
                content_alignment = Alignment::TopCenter,
                content = move |k: &BoxWithConstraintsScope| {
                    let genislik = k.max_width().0;
                    let (izgara_genisligi, sutun) = tam_ekran_izgarasi(genislik);
                    let icerik = icerik.clone();
                    Column(
                        modifier = Modifier
                            .fill_max_height()
                            .width(izgara_genisligi.dp())
                            .padding_sides(top = TAM_UST_BOSLUK_DP.dp(), bottom = 16.dp()),
                        horizontal_alignment = Alignment::CenterHorizontally,
                        vertical_arrangement = Arrangement::spaced_by(TAM_BOLUM_ARASI_DP.dp()),
                        content = move || {
                            AramaKutusu(
                                icerik.denetim.alan.clone(),
                                true,
                                Modifier.width((genislik * TAM_ARAMA_ORANI).dp()),
                            );
                            Izgara(icerik.clone(), Gorunum::TamEkran, sutun, TAM_SIMGE_DP, true);
                        },
                    );
                },
            );
        },
    );
}

/// Arama kutusu: odakta, mavi 1.5 dp çerçeve, boşken "Uygulama ara…".
#[kompozable]
fn AramaKutusu(alan: TextFieldState, koyu: bool, modifier: Modifier) {
    let r = renkler(koyu);
    let odak = remember(FocusRequester::new);
    {
        let odak = odak.clone();
        LaunchedEffect((), async move {
            odak.request_focus();
        });
    }
    let kose: Arc<dyn Shape> = Arc::new(RoundedCornerShape(ARAMA_KOSE_DP.dp()));
    let bos = alan.text().is_empty();
    let yazi = renk(r.yazi, 1.0);
    let silik = renk(r.yazi, 0.7);
    let decorator: Rc<dyn TextFieldDecorator> = Rc::new(move |ic: &dyn Fn()| {
        Box(
            modifier = Modifier.fill_max_width(),
            content_alignment = Alignment::CenterStart,
            content = move || {
                if bos {
                    BasicText(
                        "Uygulama ara…".to_string(),
                        style = TextStyle(color = silik, font_size = 15.sp()),
                        max_lines = 1,
                        soft_wrap = false,
                    );
                }
            },
        );
        ic();
    });
    Box(
        modifier = modifier
            .height(ARAMA_YUKSEKLIK_DP.dp())
            .clip(RoundedCornerShape(ARAMA_KOSE_DP.dp()))
            .background(renk(r.yazi, 0.12), kose.clone())
            .border(ARAMA_CERCEVE_DP.dp(), renk(r.mavi, 1.0), kose)
            // Kutunun boşluğuna ya da çerçevesine tıklamak kapatmaz (tam ekranda kök
            // tıklanınca kapanır): tıklamayı tutar, alanı odaklar.
            .clickable_indication_with(None, None, true, None, None, {
                let odak = odak.clone();
                move || {
                    odak.request_focus();
                }
            })
            .padding_hv(12.dp(), 0.dp()),
        content_alignment = Alignment::CenterStart,
        content = move || {
            BasicTextField(
                alan.clone(),
                modifier = Modifier.fill_max_width().focus_requester(&odak),
                text_style = TextStyle(color = yazi, font_size = 15.sp()),
                line_limits = TextFieldLineLimits::SingleLine,
                cursor_brush = SolidColor(renk(r.mavi, 1.0)),
                decorator = Some(decorator.clone()),
            );
        },
    );
}

/// Sonuçlar: ızgara (`sutun` sütun) ya da menüde satır listesi; kayar, seçili öğe görünür tutulur.
#[kompozable]
fn Izgara(icerik: IcerikVerisi, gorunum: Gorunum, sutun: usize, simge_dp: f32, koyu: bool) {
    let denetim = icerik.denetim.clone();
    let metin = denetim.alan.text();
    {
        let mut s = denetim.secim.borrow_mut();
        if s.metin() != metin {
            s.yaz(metin.clone());
        }
    }
    denetim.surum.get();
    icerik.simgeler.surum.get();
    let sonuclar: Vec<Uygulama> = ara(&icerik.uygulamalar, &metin)
        .into_iter()
        .cloned()
        .collect();
    let secili = denetim.secim.borrow().secili(sonuclar.len());
    *icerik.paylasilan.sonuclar.borrow_mut() = sonuclar.clone();
    icerik.paylasilan.sutun.set(sutun);

    let r = renkler(koyu);
    let yogunluk = LocalDensity.current();
    let kaydirma = remember_scroll_state();
    let menu = gorunum == Gorunum::Menu;
    let (satir_dp, ara_dp) = if menu {
        (MENU_SATIR_DP, MENU_SATIR_ARASI_DP)
    } else {
        (hucre_yuksekligi(simge_dp), SATIR_ARASI_DP)
    };
    // Seçili satırı görünür tut.
    {
        let kaydirma = kaydirma.clone();
        LaunchedEffect((secili, sutun), async move {
            let Some(i) = secili else { return };
            let satir = (i / sutun.max(1)) as f32;
            let ust = (satir * (satir_dp + ara_dp) * yogunluk.density) as i32;
            let alt = ust + (satir_dp * yogunluk.density) as i32;
            let (deger, pencere) = (kaydirma.value(), kaydirma.viewport_size());
            if ust < deger {
                kaydirma.scroll_to(ust).await;
            } else if pencere > 0 && alt > deger + pencere {
                kaydirma.scroll_to(alt - pencere).await;
            }
        });
    }

    if sonuclar.is_empty() {
        if icerik.yuklendi {
            Box(
                modifier = Modifier.fill_max_width().height(BOS_SONUC_DP.dp()),
                content_alignment = Alignment::Center,
                content = move || {
                    BasicText(
                        "Uygulama bulunamadı".to_string(),
                        style = TextStyle(color = renk(r.yazi, 0.7), font_size = 14.sp()),
                        max_lines = 1,
                    );
                },
            );
        }
        return;
    }

    let satirlar: Vec<Vec<(usize, Uygulama)>> = sonuclar
        .into_iter()
        .enumerate()
        .collect::<Vec<_>>()
        .chunks(sutun.max(1))
        .map(|p| p.to_vec())
        .collect();
    // Tam ekranda ızgara bir blok olarak ortalanır (hücreler 120 dp); diğerlerinde kutuyu doldurur.
    let tam = gorunum == Gorunum::TamEkran;
    let hucre_genisligi = tam.then_some(TAM_SUTUN_DP);
    let genislik = if tam {
        Modifier.width(tam_ekran_blogu(satirlar.iter().map(Vec::len).sum(), sutun).dp())
    } else {
        Modifier.fill_max_width()
    };
    Column(
        modifier = genislik.vertical_scroll(&kaydirma),
        vertical_arrangement = Arrangement::spaced_by(ara_dp.dp()),
        content = move || {
            for satir in satirlar.iter() {
                let satir = satir.clone();
                let icerik = icerik.clone();
                if menu {
                    let (i, u) = satir[0].clone();
                    let ressam = icerik.simgeler.bul(&u, simge_dp, yogunluk);
                    MenuSatiri(icerik.denetim.clone(), u, ressam, secili == Some(i), koyu);
                    continue;
                }
                Row(
                    modifier = Modifier.fill_max_width(),
                    content = move || {
                        for (i, u) in satir.iter() {
                            let ressam = icerik.simgeler.bul(u, simge_dp, yogunluk);
                            Hucre(
                                icerik.denetim.clone(),
                                u.clone(),
                                ressam,
                                secili == Some(*i),
                                simge_dp,
                                hucre_genisligi,
                                koyu,
                            );
                        }
                        if hucre_genisligi.is_none() {
                            for _ in satir.len()..sutun {
                                Spacer(modifier = Modifier.weight(1.0));
                            }
                        }
                    },
                );
            }
        },
    );
}

/// Seçili öğenin zemini.
fn secim_zemini(secili: bool) -> Color {
    if secili {
        renk(SECIM_RENGI, SECIM_OPAKLIGI)
    } else {
        Color::Transparent
    }
}

/// Izgarada bir uygulama: simge ve altında ad.
#[kompozable]
fn Hucre(
    denetim: Denetim,
    u: Uygulama,
    ressam: Option<Rc<dyn Painter>>,
    secili: bool,
    simge_dp: f32,
    genislik_dp: Option<f32>,
    koyu: bool,
) {
    let r = renkler(koyu);
    let sekil: Arc<dyn Shape> = Arc::new(RoundedCornerShape(SECIM_KOSE_DP.dp()));
    let ad = u.ad.clone();
    let tikla = u.clone();
    // Sabit genişlik (tam ekran) ya da satırı eşit paylaşan genişlik (kutu).
    let genislik = match genislik_dp {
        Some(g) => Modifier.width(g.dp()),
        None => Modifier.weight(1.0),
    };
    Column(
        modifier = genislik
            .height(hucre_yuksekligi(simge_dp).dp())
            .clip(RoundedCornerShape(SECIM_KOSE_DP.dp()))
            .background(secim_zemini(secili), sekil)
            .clickable(
                on_click_label = Some(ad.clone()),
                on_click = move || denetim.baslat(&tikla),
            )
            .padding_hv(4.dp(), HUCRE_IC_DP.dp()),
        horizontal_alignment = Alignment::CenterHorizontally,
        vertical_arrangement = Arrangement::spaced_by(SIMGE_ETIKET_ARASI_DP.dp()),
        content = move || {
            UygulamaSimgesi(ressam.clone(), u.kimlik.clone(), u.ad.clone(), simge_dp);
            BasicText(
                ad.clone(),
                style = TextStyle(color = renk(r.yazi, 1.0), font_size = 12.sp()),
                overflow = TextOverflow::Ellipsis,
                max_lines = 1,
                soft_wrap = false,
            );
        },
    );
}

/// Menüde bir uygulama: simge ve yanında ad.
#[kompozable]
fn MenuSatiri(
    denetim: Denetim,
    u: Uygulama,
    ressam: Option<Rc<dyn Painter>>,
    secili: bool,
    koyu: bool,
) {
    let r = renkler(koyu);
    let sekil: Arc<dyn Shape> = Arc::new(RoundedCornerShape(SECIM_KOSE_DP.dp()));
    let ad = u.ad.clone();
    let tikla = u.clone();
    Row(
        modifier = Modifier
            .fill_max_width()
            .height(MENU_SATIR_DP.dp())
            .clip(RoundedCornerShape(SECIM_KOSE_DP.dp()))
            .background(secim_zemini(secili), sekil)
            .clickable(
                on_click_label = Some(ad.clone()),
                on_click = move || denetim.baslat(&tikla),
            )
            .padding_hv(8.dp(), 0.dp()),
        horizontal_arrangement = Arrangement::spaced_by(10.dp()),
        vertical_alignment = Alignment::CenterVertically,
        content = move || {
            UygulamaSimgesi(
                ressam.clone(),
                u.kimlik.clone(),
                u.ad.clone(),
                MENU_SIMGE_DP,
            );
            BasicText(
                ad.clone(),
                style = TextStyle(color = renk(r.yazi, 1.0), font_size = 14.sp()),
                overflow = TextOverflow::Ellipsis,
                max_lines = 1,
                soft_wrap = false,
            );
        },
    );
}

/// Uygulamanın simgesi; yoksa uygulamaya özgü renkli kare üstünde baş harf.
#[kompozable]
fn UygulamaSimgesi(
    ressam: Option<Rc<dyn Painter>>,
    uygulama_kimligi: String,
    ad: String,
    boyut_dp: f32,
) {
    let boyut = boyut_dp.dp();
    match ressam {
        Some(ressam) => {
            Image(ressam, None, modifier = Modifier.size(boyut));
        }
        None => {
            let (zemin, yazi) = kare_renkleri(&uygulama_kimligi);
            let sekil: Arc<dyn Shape> = Arc::new(RoundedCornerShape((boyut_dp * 0.28).dp()));
            Box(
                modifier = Modifier.size(boyut).background(renk(zemin, 1.0), sekil),
                content_alignment = Alignment::Center,
                content = move || {
                    BasicText(
                        bas_harf(&ad),
                        style = TextStyle(
                            color = renk(yazi, 1.0),
                            font_size = (boyut_dp * 0.42).sp(),
                            font_weight = Some(FontWeight::SemiBold),
                        ),
                        max_lines = 1,
                        soft_wrap = false,
                    );
                },
            );
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn uygulama(ad: &str) -> Uygulama {
        Uygulama {
            kimlik: ad.to_lowercase(),
            ad: ad.to_string(),
            genel_ad: None,
            anahtar_sozcukler: Vec::new(),
            komut: vec![ad.to_lowercase()],
            simge: None,
            pencere_sinifi: None,
            ad_duz: None,
            genel_ad_duz: None,
            anahtar_duz: Vec::new(),
        }
    }

    #[test]
    fn enter_guncel_metnin_ilk_sonucunu_baslatir() {
        let tum = vec![
            uygulama("Raf"),
            uygulama("Sergi"),
            uygulama("Yeni Sergi Aracı"),
        ];
        // Son çizimde "ra" arandı ve seçim ikinci sonuçta; çizimden önce alan "se" oldu.
        let mut secim = Secim::default();
        secim.yaz("ra".to_string());
        let eski: Vec<Uygulama> = ara(&tum, "ra").into_iter().cloned().collect();
        secim.asagi(eski.len());
        let u = baslatilacak(&tum, "se", &secim, &eski).unwrap();
        assert_eq!(u.ad, "Sergi");
        // Metin aynıysa seçili sonuç başlar.
        let u = baslatilacak(&tum, "ra", &secim, &eski).unwrap();
        assert_eq!(u.ad, "Yeni Sergi Aracı");
        // Güncel metnin sonucu yoksa hiçbir şey başlamaz.
        assert!(baslatilacak(&tum, "xyz", &secim, &eski).is_none());
    }

    #[test]
    fn esc_her_gorunumde_kapatir() {
        for g in [Gorunum::Kutu, Gorunum::TamEkran, Gorunum::Menu] {
            assert_eq!(
                tus_eylemi(Key::Escape, KeyEventType::KeyDown, g),
                Eylem::Kapat
            );
            // Bırakılan Esc de Yula'nın: arama kutusuna gitmez.
            assert_eq!(tus_eylemi(Key::Escape, KeyEventType::KeyUp, g), Eylem::Yut);
        }
    }

    #[test]
    fn enter_ve_oklar() {
        for g in [Gorunum::Kutu, Gorunum::TamEkran, Gorunum::Menu] {
            assert_eq!(
                tus_eylemi(Key::Enter, KeyEventType::KeyDown, g),
                Eylem::Baslat
            );
            assert_eq!(
                tus_eylemi(Key::NumPadEnter, KeyEventType::KeyDown, g),
                Eylem::Baslat
            );
            assert_eq!(tus_eylemi(Key::Enter, KeyEventType::KeyUp, g), Eylem::Yut);
            assert_eq!(
                tus_eylemi(Key::DirectionDown, KeyEventType::KeyDown, g),
                Eylem::Tasi(Yon::Asagi)
            );
            assert_eq!(
                tus_eylemi(Key::DirectionUp, KeyEventType::KeyUp, g),
                Eylem::Yut
            );
            assert_eq!(tus_eylemi(Key::A, KeyEventType::KeyDown, g), Eylem::Birak);
        }
        assert_eq!(
            tus_eylemi(Key::DirectionRight, KeyEventType::KeyDown, Gorunum::Kutu),
            Eylem::Tasi(Yon::Sag)
        );
        assert_eq!(
            tus_eylemi(Key::DirectionLeft, KeyEventType::KeyDown, Gorunum::Menu),
            Eylem::Birak
        );
    }

    #[test]
    fn klasor_zamani_degisince_farkli() {
        let k = std::env::temp_dir().join(format!("yula-zaman-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        let yok = k.join("yok");
        let ilk = klasor_zamanlari(&[k.clone(), yok.clone()]);
        assert!(ilk[0].is_some());
        assert_eq!(ilk[1], None);
        assert_eq!(klasor_zamanlari(&[k.clone(), yok.clone()]), ilk);
        // Yeni dosya klasörün zamanını ilerletir (zaman çözünürlüğü kaba olabilir: beklenir).
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(k.join("yeni.desktop"), b"").unwrap();
        assert_ne!(klasor_zamanlari(&[k.clone(), yok]), ilk);
        let _ = std::fs::remove_dir_all(&k);
    }

    #[test]
    fn uyari_bir_kez_yazilir() {
        let k = std::env::temp_dir().join(format!("yula-uyari-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        let yol = k.join("yula.toml");
        std::fs::write(&yol, "gorunum = \"yamuk\"\n").unwrap();
        let yazilanlar = RefCell::new(HashSet::new());
        assert_eq!(gorunumu_yukle(&yol, &yazilanlar), Gorunum::Kutu);
        assert_eq!(gorunumu_yukle(&yol, &yazilanlar), Gorunum::Kutu);
        assert_eq!(yazilanlar.borrow().len(), 1);
        std::fs::write(&yol, "gorunum = \"menu\"\n").unwrap();
        assert_eq!(gorunumu_yukle(&yol, &yazilanlar), Gorunum::Menu);
        let _ = std::fs::remove_dir_all(&k);
    }
}
