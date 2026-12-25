//! Welche Videos werden gelöscht, wenn das Speicher-Limit voll ist und „Älteste zuerst löschen“ an ist?
//! Reine Auswahl ohne Dateizugriff, nur Standardbibliothek, damit sie sich einzeln testen lässt.
//! Gelöscht werden nur ganze Videos, das älteste zuerst (Veröffentlichungszeit, sonst Dateizeit).

/// Ein Video, das gelöscht werden dürfte.
#[derive(Clone, Debug, PartialEq)]
pub struct Cand {
    pub sd: String,
    /// Alter als Sortierschlüssel in Sekunden (kleiner = älter).
    pub age_key: u64,
    pub bytes: u64,
}

/// Wählt die ältesten Videos, bis mindestens `need` Bytes frei würden.
/// Reichen alle zusammen nicht aus, wird nichts gewählt (kein Löschen ohne Nutzen).
pub fn pick(mut c: Vec<Cand>, need: u64) -> Vec<String> {
    if need == 0 {
        return Vec::new();
    }
    let total: u64 = c.iter().fold(0u64, |a, x| a.saturating_add(x.bytes));
    if total < need {
        return Vec::new();
    }
    c.sort_by(|a, b| a.age_key.cmp(&b.age_key).then_with(|| a.sd.cmp(&b.sd)));
    let mut got = 0u64;
    let mut out = Vec::new();
    for x in c {
        if got >= need {
            break;
        }
        got = got.saturating_add(x.bytes);
        out.push(x.sd);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(sd: &str, age: u64, bytes: u64) -> Cand {
        Cand { sd: sd.into(), age_key: age, bytes }
    }

    #[test]
    fn aelteste_zuerst_bis_genug() {
        let v = vec![c("neu", 300, 50), c("alt", 100, 40), c("mitte", 200, 40)];
        assert_eq!(pick(v, 60), vec!["alt".to_string(), "mitte".to_string()]);
    }

    #[test]
    fn nichts_zu_tun_oder_nicht_genug() {
        assert!(pick(vec![c("a", 1, 10)], 0).is_empty());
        assert!(pick(vec![c("a", 1, 10), c("b", 2, 10)], 21).is_empty());
        assert!(pick(Vec::new(), 5).is_empty());
    }

    #[test]
    fn gleiches_alter_ist_stabil() {
        let v = vec![c("b", 5, 10), c("a", 5, 10)];
        assert_eq!(pick(v, 10), vec!["a".to_string()]);
    }
}
