//! Saatin metni: `Sal 29 Ara · 14:32`.

use jiff::civil::DateTime;

const GUNLER: [&str; 7] = ["Paz", "Pzt", "Sal", "Çar", "Per", "Cum", "Cmt"];
const AYLAR: [&str; 12] = [
    "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara",
];

/// Türkçe kısa gün ve ay adı, 24 saat: `Sal 29 Ara · 14:32`.
pub fn saat_metni(t: &DateTime) -> String {
    let gun = GUNLER[t.weekday().to_sunday_zero_offset() as usize];
    let ay = AYLAR[(t.month() - 1) as usize];
    format!("{gun} {} {ay} · {:02}:{:02}", t.day(), t.hour(), t.minute())
}

/// Bir sonraki dakika başına kalan süre, milisaniye (en az 1).
pub fn sonraki_dakikaya_ms(t: &DateTime) -> u64 {
    let gecen =
        u64::from(t.second() as u8) * 1000 + u64::from(t.subsec_nanosecond() as u32) / 1_000_000;
    60_000u64.saturating_sub(gecen).max(1)
}

#[cfg(test)]
mod testler {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn sonraki_dakika_basina_kalan() {
        assert_eq!(
            sonraki_dakikaya_ms(&date(2026, 12, 29).at(14, 32, 0, 0)),
            60_000
        );
        assert_eq!(
            sonraki_dakikaya_ms(&date(2026, 12, 29).at(14, 32, 59, 500_000_000)),
            500
        );
        assert_eq!(
            sonraki_dakikaya_ms(&date(2026, 12, 29).at(14, 32, 59, 999_999_999)),
            1
        );
    }

    #[test]
    fn sali_ogleden_sonra() {
        let t = date(2026, 12, 29).at(14, 32, 0, 0);
        assert_eq!(saat_metni(&t), "Sal 29 Ara · 14:32");
    }

    #[test]
    fn pazar_sabah_basinda_sifirli_saat() {
        let t = date(2027, 1, 3).at(9, 5, 0, 0);
        assert_eq!(saat_metni(&t), "Paz 3 Oca · 09:05");
    }

    #[test]
    fn butun_gun_ve_ay_adlari() {
        // 2027-02-01 Pazartesi; her ayın 1'i.
        let gunler: Vec<String> = (1..=7)
            .map(|g| saat_metni(&date(2027, 2, g).at(0, 0, 0, 0)))
            .collect();
        assert_eq!(
            gunler,
            [
                "Pzt 1 Şub · 00:00",
                "Sal 2 Şub · 00:00",
                "Çar 3 Şub · 00:00",
                "Per 4 Şub · 00:00",
                "Cum 5 Şub · 00:00",
                "Cmt 6 Şub · 00:00",
                "Paz 7 Şub · 00:00",
            ]
        );
        let aylar: Vec<String> = (1..=12)
            .map(|a| {
                let m = saat_metni(&date(2027, a, 1).at(0, 0, 0, 0));
                m.split(' ').nth(2).unwrap().to_string()
            })
            .collect();
        assert_eq!(
            aylar,
            [
                "Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara"
            ]
        );
    }
}
