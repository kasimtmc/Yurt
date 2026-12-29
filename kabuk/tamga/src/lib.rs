//! Tamga: Yurt'un yüzen üst paneli. Solda Yurt simgesi (Yula'yı açar), ortada açık
//! pencereler, sağda saat.
//!
//! Pencere `main.rs`'de açılır; içeriği [`Serit`] çizer. Pencere ve Yula olayları
//! [`Kaynak`]'tan gelir: compositor'ın ve Yula'nın kanalları tek bir kompoz `Channel`'da birleşir;
//! aktarma iş parçacıkları `try_send` yapar, arayüz `LaunchedEffect` içinde `receive().await` ile
//! alır (havuz işçisi tutulmaz, uçuştaki iş sayılmaz).

#![allow(non_snake_case)]

pub mod liste;
pub mod saat;

pub use liste::{DugmeBicimi, dugme_bicimi};
pub use saat::saat_metni;

use kompoz::prelude::*;
use kompoz::resources::SvgPainter;
use kompoz::ui::draw::DrawScope;
use kompoz::ui::platform::SystemTheme;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender};
use yurt_kabuk::durum::{DurumDinleyici, YulaDurumu, soket_yolu};
use yurt_kabuk::gorunum::{
    TAMGA_IC_BOSLUK_DP, TAMGA_KOSE_DP, YURT_SIMGESI_PX, bas_harf, cam_opakligi, kare_renkleri,
    renkler,
};
use yurt_kabuk::pencereler::{Komut, Olay, Pencere, PencereKimligi, PencereListesi, baglan};
use yurt_kabuk::uygulamalar::{
    Uygulama, baslat, pencerenin_uygulamasi, simge_yolu, uygulama_klasorleri, uygulamalari_oku,
};

/// Yurt simgesinin SVG'si (`currentColor`; çizerken boyanır).
const YURT_SIMGESI_SVG: &[u8] = include_bytes!("../varliklar/yurt-ikon.svg");
/// Düğmedeki uygulama simgesi, dp.
const UYGULAMA_SIMGESI_DP: f32 = 20.0;
/// Pencere düğmesinin yüksekliği ve köşesi, dp.
const DUGME_YUKSEKLIK_DP: f32 = 28.0;
const DUGME_KOSE_DP: f32 = 8.0;
/// Simge ile başlık arası, dp (başlık genişliğinin içinden).
const SIMGE_BASLIK_ARASI_DP: f32 = 6.0;
/// Yazı boyu, sp.
const YAZI_SP: f32 = 13.0;

/// Arayüze akan haberler.
pub enum Haber {
    Pencere(Olay),
    Yula(YulaDurumu),
}

/// Compositor'a ve Yula'ya bağlantı. `main` bunu açar ve [`Kaynak::dinleyici`]'yi program
/// boyunca tutar.
pub struct Kaynak {
    pub haberler: Channel<Haber>,
    pub komutlar: Sender<Komut>,
    /// Yula'nın durum soketi; `None`: dinlenemedi (başka bir Tamga dinliyor), simge hep kapalı.
    pub dinleyici: Option<DurumDinleyici>,
}

impl Kaynak {
    /// Pencere kaynağını ([`baglan`]) ve Yula'nın durum soketini açar; ikisinin alıcısını
    /// birer iş parçacığıyla tek kanala aktarır. Hiçbir durumda panik yok.
    pub fn ac() -> Kaynak {
        let haberler = Channel::unlimited();
        // Aktarma iş parçacıklarının sonuncusu düşünce kanal kapanır.
        let kapatici = Arc::new(Kapatici(haberler.clone()));
        let baglanti = baglan();
        aktar(
            baglanti.olaylar,
            haberler.clone(),
            kapatici.clone(),
            Haber::Pencere,
        );
        let dinleyici = match DurumDinleyici::dinle(&soket_yolu()) {
            Ok((dinleyici, durumlar)) => {
                aktar(durumlar, haberler.clone(), kapatici, Haber::Yula);
                Some(dinleyici)
            }
            Err(hata) => {
                eprintln!(
                    "tamga: Yula'nın durum kanalı dinlenemedi ({hata}); simge kapalı gösterilir"
                );
                None
            }
        };
        Kaynak {
            haberler,
            komutlar: baglanti.komutlar,
            dinleyici,
        }
    }
}

/// Son sahibi düşünce kanalı kapatır; arayüzdeki `receive()` o zaman `None` verir.
struct Kapatici(Channel<Haber>);

impl Drop for Kapatici {
    fn drop(&mut self) {
        self.0.close();
    }
}

/// `al`'dan geleni `cevir`le kanala `try_send` eden iş parçacığı; kaynak kapanınca biter.
fn aktar<T: Send + 'static>(
    al: Receiver<T>,
    kanal: Channel<Haber>,
    kapatici: Arc<Kapatici>,
    cevir: fn(T) -> Haber,
) {
    let sonuc = std::thread::Builder::new()
        .name("tamga-aktar".into())
        .spawn(move || {
            let _kapatici = kapatici;
            while let Ok(t) = al.recv() {
                // (sınırsız kanal: dolmaz; kapalıysa arayüz gitmiştir)
                if kanal.try_send(cevir(t)).is_closed() {
                    break;
                }
            }
        });
    if let Err(hata) = sonuc {
        eprintln!("tamga: aktarma iş parçacığı başlatılamadı: {hata}");
    }
}

/// `yula` komutunu `PATH`'ten bağımsız bir süreç olarak çalıştırır (aç/kapa); hata günlüğe.
fn yulayi_ac() {
    let yula = Uygulama {
        kimlik: "yula".to_string(),
        ad: "Yula".to_string(),
        genel_ad: None,
        anahtar_sozcukler: vec![],
        komut: vec!["yula".to_string()],
        simge: None,
        pencere_sinifi: None,
        ad_duz: None,
        genel_ad_duz: None,
        anahtar_duz: vec![],
    };
    // (`baslat` hatayı kendisi de günlüğe yazar)
    let _ = baslat(&yula);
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

/// Uygulamanın simge ressamını veren işlev (yoksa ya da yükleniyorsa `None`).
type SimgeBulucu = Rc<dyn Fn(&Uygulama) -> Option<Rc<dyn Painter>>>;

/// Bir uygulama simgesinin durumu.
#[derive(Clone)]
enum Simge {
    Yukleniyor,
    Var(Rc<dyn Painter>),
    Yok,
}

/// Şeridin içi: Yurt simgesi, pencere düğmeleri, saat. Zemin camdır; köşeler içerikte
/// yuvarlanır (katman pencerelerinde KompozR `corner_radius` uygulamaz).
#[kompozable]
pub fn Serit(haberler: Channel<Haber>, komutlar: Sender<Komut>) {
    let koyu = koyu_mu();
    let r = renkler(koyu);
    let bulanik = LocalWindowBackdrop.current().is_blurred();
    let zemin = renk(r.zemin, cam_opakligi(koyu, bulanik));

    let liste = remember(|| Rc::new(RefCell::new(PencereListesi::default())));
    let pencereler = remember(|| mutable_state_of(Vec::<Pencere>::new()));
    let yula_acik = remember(|| mutable_state_of(false));
    let uygulamalar = remember(|| mutable_state_of(Arc::new(Vec::<Uygulama>::new())));
    // Her artışta uygulama listesi arka planda yeniden okunur (0: açılış).
    let okuma = remember(|| mutable_state_of(0u64));
    // Uygulama listesinde bulunamadığı için listeyi yeniden okutmuş kimlikler (bir kez).
    let sorulanlar = remember(|| Rc::new(RefCell::new(HashSet::<String>::new())));
    // Açılıştaki okuma bitmeden her kimlik tanınmaz görünür; o zamana dek yeniden okutulmaz.
    let ilk_okuma_bitti = remember(|| Rc::new(Cell::new(false)));
    let saat = remember(|| mutable_state_of(String::new()));

    // Pencere ve Yula olayları: kanaldan arayüz iş parçacığında alınır.
    LaunchedEffect((), {
        let (liste, pencereler, yula_acik, uygulamalar, okuma, sorulanlar, ilk_okuma_bitti) = (
            liste.clone(),
            pencereler.clone(),
            yula_acik.clone(),
            uygulamalar.clone(),
            okuma.clone(),
            sorulanlar.clone(),
            ilk_okuma_bitti.clone(),
        );
        async move {
            // `None`: kanal kapandı (bütün kaynaklar bitti), döngü temiz biter.
            while let Some(haber) = haberler.receive().await {
                match haber {
                    Haber::Yula(d) => yula_acik.set(d == YulaDurumu::Acik),
                    Haber::Pencere(olay) => {
                        let tanimsiz = match &olay {
                            Olay::Eklendi(p) | Olay::Degisti(p) => Some(p.uygulama_kimligi.clone()),
                            _ => None,
                        }
                        .filter(|k| !k.is_empty() && ilk_okuma_bitti.get())
                        .filter(|k| pencerenin_uygulamasi(&uygulamalar.peek(), k).is_none());
                        liste.borrow_mut().uygula(olay);
                        pencereler.set(liste.borrow().pencereler().to_vec());
                        if let Some(k) = tanimsiz
                            && sorulanlar.borrow_mut().insert(k)
                        {
                            okuma.set(okuma.peek() + 1);
                        }
                    }
                }
            }
        }
    });

    // Uygulama listesi: açılışta ve tanınmayan bir app_id görülünce.
    let okuma_no = okuma.get();
    LaunchedEffect(okuma_no, {
        let (uygulamalar, ilk_okuma_bitti) = (uygulamalar.clone(), ilk_okuma_bitti.clone());
        async move {
            let okunan = with_context_background(Dispatchers::IO, || async {
                uygulamalari_oku(&uygulama_klasorleri())
            })
            .await;
            uygulamalar.set(Arc::new(okunan));
            ilk_okuma_bitti.set(true);
        }
    });

    // Saat: dakika başında güncellenir.
    LaunchedEffect((), {
        let saat = saat.clone();
        async move {
            loop {
                let simdi = jiff::Zoned::now().datetime();
                saat.set(saat_metni(&simdi));
                kompoz::coroutines::delay_ms(saat::sonraki_dakikaya_ms(&simdi)).await;
            }
        }
    });

    let simgeler = remember(|| Rc::new(RefCell::new(HashMap::<String, Simge>::new())));
    let simge_surumu = remember(|| mutable_state_of(0u64));
    simge_surumu.get();
    let kapsam = remember_coroutine_scope();
    let yogunluk = LocalDensity.current();

    let pencereler_simdi = pencereler.get();
    let uygulamalar_simdi = uygulamalar.get();
    let yula = yula_acik.get();
    let saat_simdi = saat.get();

    // Bir pencerenin uygulamasının simgesi; ilk soruluşta arka planda okunur.
    let simge_bul: SimgeBulucu = {
        let (simgeler, simge_surumu, kapsam) =
            (simgeler.clone(), simge_surumu.clone(), kapsam.clone());
        Rc::new(move |u: &Uygulama| {
            let ad = u.simge.clone()?;
            if let Some(s) = simgeler.borrow().get(&u.kimlik) {
                return match s {
                    Simge::Var(p) => Some(p.clone()),
                    _ => None,
                };
            }
            simgeler
                .borrow_mut()
                .insert(u.kimlik.clone(), Simge::Yukleniyor);
            let px = (UYGULAMA_SIMGESI_DP * yogunluk.density).ceil() as u32;
            let (kimlik, simgeler, simge_surumu) =
                (u.kimlik.clone(), simgeler.clone(), simge_surumu.clone());
            kapsam.launch(async move {
                let okunan = with_context_background(Dispatchers::IO, move || async move {
                    let yol: PathBuf = simge_yolu(&ad, px)?;
                    let bayt = std::fs::read(&yol).ok()?;
                    Some((yol, bayt))
                })
                .await;
                let ressam = okunan.and_then(|(yol, bayt)| simge_coz(&yol, &bayt, yogunluk));
                let s = match ressam {
                    Some(p) => Simge::Var(p),
                    None => Simge::Yok,
                };
                simgeler.borrow_mut().insert(kimlik, s);
                simge_surumu.set(simge_surumu.peek() + 1);
            });
            None
        })
    };

    let yurt_ressami = remember(move || {
        SvgPainter::decode(YURT_SIMGESI_SVG, yogunluk)
            .ok()
            .map(|p| Rc::new(p) as Rc<dyn Painter>)
    });

    let kose: Arc<dyn Shape> = Arc::new(RoundedCornerShape(TAMGA_KOSE_DP.dp()));
    Box(
        modifier = Modifier
            .fill_max_size()
            .clip(RoundedCornerShape(TAMGA_KOSE_DP.dp()))
            .background(zemin, kose),
        content = move || {
            let (pencereler_simdi, uygulamalar_simdi, saat_simdi) = (
                pencereler_simdi.clone(),
                uygulamalar_simdi.clone(),
                saat_simdi.clone(),
            );
            let (liste, komutlar, simge_bul, yurt_ressami) = (
                liste.clone(),
                komutlar.clone(),
                simge_bul.clone(),
                yurt_ressami.clone(),
            );
            Row(
                modifier = Modifier
                    .fill_max_size()
                    .padding_hv(TAMGA_IC_BOSLUK_DP.dp(), 0.dp()),
                horizontal_arrangement = Arrangement::spaced_by(TAMGA_IC_BOSLUK_DP.dp()),
                vertical_alignment = Alignment::CenterVertically,
                content = move || {
                    YurtSimgesi(yurt_ressami.clone(), if yula { r.mavi } else { r.yazi });
                    let (pencereler_simdi, uygulamalar_simdi) =
                        (pencereler_simdi.clone(), uygulamalar_simdi.clone());
                    let (liste, komutlar, simge_bul) =
                        (liste.clone(), komutlar.clone(), simge_bul.clone());
                    BoxWithConstraints(
                        modifier = Modifier.weight(1.0).fill_max_height().clip_to_bounds(),
                        content_alignment = Alignment::CenterStart,
                        content = move |kutu: &BoxWithConstraintsScope| {
                            let bicim = dugme_bicimi(kutu.max_width().0, pencereler_simdi.len());
                            let (pencereler_simdi, uygulamalar_simdi) =
                                (pencereler_simdi.clone(), uygulamalar_simdi.clone());
                            let (liste, komutlar, simge_bul) =
                                (liste.clone(), komutlar.clone(), simge_bul.clone());
                            Row(
                                horizontal_arrangement =
                                    Arrangement::spaced_by(liste::DUGME_ARASI_DP.dp()),
                                vertical_alignment = Alignment::CenterVertically,
                                content = move || {
                                    for p in pencereler_simdi.iter() {
                                        let uygulama = pencerenin_uygulamasi(
                                            &uygulamalar_simdi,
                                            &p.uygulama_kimligi,
                                        );
                                        let ressam = uygulama.and_then(|u| simge_bul(u));
                                        let ad = uygulama.map(|u| u.ad.clone());
                                        let tikla: Rc<dyn Fn()> = {
                                            let (liste, komutlar, kimlik) =
                                                (liste.clone(), komutlar.clone(), p.kimlik);
                                            Rc::new(move || tikla(&liste, &komutlar, kimlik))
                                        };
                                        key(&p.kimlik.0, || {
                                            PencereDugmesi(
                                                p.clone(),
                                                ad.clone(),
                                                ressam.clone(),
                                                bicim,
                                                koyu,
                                                tikla.clone(),
                                            );
                                        });
                                    }
                                },
                            );
                        },
                    );
                    BasicText(
                        saat_simdi.clone(),
                        style = TextStyle(color = renk(r.yazi, 1.0), font_size = YAZI_SP.sp()),
                        max_lines = 1,
                        soft_wrap = false,
                    );
                },
            );
        },
    );
}

fn tikla(liste: &Rc<RefCell<PencereListesi>>, komutlar: &Sender<Komut>, kimlik: PencereKimligi) {
    if let Some(komut) = liste.borrow().tiklama_komutu(kimlik) {
        let _ = komutlar.send(komut);
    }
}

/// Simge dosyasının baytlarından ressam: SVG ya da PNG (XPM desteklenmez: renkli kare).
fn simge_coz(yol: &std::path::Path, bayt: &[u8], yogunluk: Density) -> Option<Rc<dyn Painter>> {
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

/// Yurt simgesi: tıklanınca `yula`.
#[kompozable]
fn YurtSimgesi(ressam: Option<Rc<dyn Painter>>, rgb: u32) {
    let boyut = YURT_SIMGESI_PX.dp();
    Box(
        modifier = Modifier.size(boyut).clickable(
            on_click_label = Some("Yula".to_string()),
            on_click = yulayi_ac,
        ),
        content_alignment = Alignment::Center,
        content = move || {
            if let Some(ressam) = ressam.clone() {
                Image(
                    ressam,
                    Some("Yurt".to_string()),
                    modifier = Modifier.size(boyut),
                    color_filter = Some(ColorFilter::tint(renk(rgb, 1.0), BlendMode::SrcIn)),
                );
            }
        },
    );
}

/// Bir pencerenin düğmesi: simge (ya da renkli kare üstünde baş harf) ve kısaltılmış başlık.
#[kompozable]
fn PencereDugmesi(
    p: Pencere,
    uygulama_adi: Option<String>,
    ressam: Option<Rc<dyn Painter>>,
    bicim: DugmeBicimi,
    koyu: bool,
    tikla: Rc<dyn Fn()>,
) {
    let r = renkler(koyu);
    let sekil: Arc<dyn Shape> = Arc::new(RoundedCornerShape(DUGME_KOSE_DP.dp()));
    let zemin = if p.etkin && !p.kucultulmus {
        renk(r.yazi, 0.16)
    } else {
        Color::Transparent
    };
    let mavi = renk(r.mavi, 1.0);
    let cizgi = p.etkin && !p.kucultulmus;
    let opaklik = if p.kucultulmus { 0.55 } else { 1.0 };
    let baslik = if !p.baslik.trim().is_empty() {
        p.baslik.clone()
    } else {
        uygulama_adi
            .clone()
            .unwrap_or_else(|| p.uygulama_kimligi.clone())
    };
    let kare_adi = uygulama_adi.clone().unwrap_or_else(|| baslik.clone());
    Row(
        modifier = Modifier
            .height(DUGME_YUKSEKLIK_DP.dp())
            .alpha(opaklik)
            .clip(RoundedCornerShape(DUGME_KOSE_DP.dp()))
            .background(zemin, sekil)
            .draw_behind(move |s: &mut DrawScope<'_>| {
                if cizgi {
                    let boy = s.size();
                    let kalin = 2.0 * s.density().density;
                    named_args!(s.draw_rect(
                        mavi,
                        top_left = Offset::new(0.0, boy.height - kalin),
                        size = Size::new(boy.width, kalin)
                    ));
                }
            })
            .clickable(
                on_click_label = Some(baslik.clone()),
                on_click = move || tikla(),
            )
            .padding_hv(8.dp(), 0.dp()),
        vertical_alignment = Alignment::CenterVertically,
        content = move || {
            UygulamaSimgesi(ressam.clone(), p.uygulama_kimligi.clone(), kare_adi.clone());
            if let DugmeBicimi::Tam {
                baslik_genisligi_dp,
            } = bicim
            {
                BasicText(
                    baslik.clone(),
                    modifier = Modifier
                        .padding_sides(start = SIMGE_BASLIK_ARASI_DP.dp())
                        .width_in(
                            max = (baslik_genisligi_dp - SIMGE_BASLIK_ARASI_DP).max(0.0).dp(),
                        ),
                    style = TextStyle(color = renk(r.yazi, 1.0), font_size = YAZI_SP.sp()),
                    overflow = TextOverflow::Ellipsis,
                    max_lines = 1,
                    soft_wrap = false,
                );
            }
        },
    );
}

/// Uygulamanın simgesi; yoksa uygulamaya özgü renkli kare üstünde baş harf.
#[kompozable]
fn UygulamaSimgesi(ressam: Option<Rc<dyn Painter>>, uygulama_kimligi: String, ad: String) {
    let boyut = UYGULAMA_SIMGESI_DP.dp();
    match ressam {
        Some(ressam) => {
            Image(ressam, None, modifier = Modifier.size(boyut));
        }
        None => {
            let (zemin, yazi) = kare_renkleri(&uygulama_kimligi);
            let sekil: Arc<dyn Shape> = Arc::new(RoundedCornerShape(5.dp()));
            Box(
                modifier = Modifier.size(boyut).background(renk(zemin, 1.0), sekil),
                content_alignment = Alignment::Center,
                content = move || {
                    BasicText(
                        bas_harf(&ad),
                        style = TextStyle(
                            color = renk(yazi, 1.0),
                            font_size = 11.sp(),
                            font_weight = Some(FontWeight::Bold),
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
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    fn bekle(kanal: &Channel<Haber>) -> ChannelResult<Haber> {
        let son = Instant::now() + Duration::from_secs(5);
        loop {
            let s = kanal.try_receive();
            if !s.is_failure() || Instant::now() > son {
                return s;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn aktarma_iki_kaynaktan_sirayla_tasir_ve_sonuncu_kapaninca_kanal_kapanir() {
        let kanal = Channel::unlimited();
        let kapatici = Arc::new(Kapatici(kanal.clone()));
        let (g1, a1) = mpsc::channel();
        let (g2, a2) = mpsc::channel();
        aktar(a1, kanal.clone(), kapatici.clone(), Haber::Yula);
        aktar(a2, kanal.clone(), kapatici, Haber::Yula);

        g1.send(YulaDurumu::Acik).unwrap();
        assert!(matches!(
            bekle(&kanal).get_or_null(),
            Some(Haber::Yula(YulaDurumu::Acik))
        ));
        // Bir kaynak kapandı, öbürü açık: kanal açık kalır.
        drop(g1);
        std::thread::sleep(Duration::from_millis(100));
        assert!(!kanal.is_closed_for_send());
        g2.send(YulaDurumu::Kapali).unwrap();
        assert!(matches!(
            bekle(&kanal).get_or_null(),
            Some(Haber::Yula(YulaDurumu::Kapali))
        ));
        // Sonuncusu da kapanınca kanal kapanır.
        drop(g2);
        assert!(bekle(&kanal).is_closed());
    }
}
