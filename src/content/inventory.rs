//! Bestandsliste als CSV: alles, was auf diesem Node liegt, mit Titel, Kanal, Größe und Hash.
//! Der Aufbau ist derselbe wie bei `--rescue-list` (Spalte 4 = Größe, 9 = SD-Hash, letzte = Titel). Deshalb kann ein anderer Node
//! die Liste direkt als eigene Quelle für „Seltenes sichern“ benutzen, und auch ein alter Node liest sie.

pub const HEAD: &str = "rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,name,title\n";

/// Text für eine CSV-Spalte. Zeichen, mit denen Tabellenprogramme eine Formel beginnen, werden entschärft.
pub fn quoted(s: &str) -> String {
    let t: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let t = t.trim();
    let safe = if t.starts_with(['=', '+', '-', '@', '\t']) { format!(" {t}") } else { t.to_string() };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

pub struct Row {
    pub sd: String,
    pub size: u64,
    pub title: String,
    pub channel: String,
    pub channel_id: String,
    pub claim: String,
    pub time: u64,
    pub complete: bool,
}

pub fn build(mut v: Vec<Row>) -> String {
    v.sort_by(|a, b| a.channel.to_lowercase().cmp(&b.channel.to_lowercase()).then(a.time.cmp(&b.time)).then(a.sd.cmp(&b.sd)));
    let mut t = String::from("rank,support_lbc,own_plus_support_lbc,size_bytes,cum_gb,release_time,claim_id,channel_id,sd_hash,channel,complete,title\n");
    let mut sum = 0u64;
    for (n, r) in v.iter().enumerate() {
        sum += r.size;
        t.push_str(&format!("{},0,0,{},{:.3},{},{},{},{},{},{},{}\n", n + 1, r.size, sum as f64 / 1e9, r.time, r.claim, r.channel_id, r.sd, format!("\"{}\"", r.channel.replace('"', "\"\"")), r.complete as u8, quoted(&r.title)));
    }
    t
}

pub fn csv() -> String {
    let hex = |s: String| if s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()) { s } else { String::new() };
    crate::streams::invalidate(); // für einen Vergleich zählt der Stand von jetzt, nicht der gemerkte
    build(
        crate::streams::all()
            .iter()
            .map(|i| {
                let m = crate::meta_store::get(&i.sd_hash).unwrap_or_default();
                let complete = i.complete();
                Row { size: i.size, title: if m.t.is_empty() { i.title.clone() } else { m.t }, channel: m.ch, channel_id: hex(m.cid), claim: hex(m.id), time: m.rt, complete, sd: i.sd_hash.clone() }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_passt_zum_sichern() {
        let sd = "ab".repeat(48);
        let r = |sd: &str, t: &str, ch: &str| Row { sd: sd.into(), size: 7, title: t.into(), channel: ch.into(), channel_id: "c".repeat(40), claim: String::new(), time: 5, complete: true };
        let t = build(vec![r(&sd, "=HYPERLINK(\"x\"), \"Test\"\nzwei", "@b"), r(&"cd".repeat(48), "Erstes", "@a")]);
        let l: Vec<&str> = t.lines().collect();
        assert_eq!(l.len(), 3);
        assert!(l[1].contains("\"@a\""));
        assert!(l[2].ends_with("\" =HYPERLINK(\"\"x\"\"), \"\"Test\"\" zwei\""), "{}", l[2]);
        assert!(HEAD.split(',').nth(3) == Some("size_bytes") && HEAD.split(',').nth(8) == Some("sd_hash"));
    }
}
