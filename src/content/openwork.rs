//! Was im Creator noch offen ist: Dateien, vorbereitete Streams, Warteschlangen, README-Entwürfe. Alles aus lokalen Listen,
//! ohne Wallet-Server, damit die Übersicht sofort da ist.

use crate::stats::json_str as q;
use std::collections::HashSet;

/// Eine Zeile der eigenen Stream-Liste: 6 Felder lassen sich veröffentlichen, 4 Felder stammen aus einer sehr alten Version.
#[derive(Debug, PartialEq)]
struct Ready {
    sd: String,
    name: String,
    size: u64,
    old: bool,
}

/// Vorbereitet, aber weder veröffentlicht noch in einer Warteschlange. Neueste zuerst, jeder Stream nur einmal.
fn ready(list: &str, skip: &HashSet<String>) -> Vec<Ready> {
    let mut seen = HashSet::new();
    list.lines()
        .rev()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let sd = f[0].to_ascii_lowercase();
            ((f.len() == 4 || f.len() == 6) && !skip.contains(&sd) && seen.insert(sd.clone())).then(|| Ready {
                sd,
                name: f[1].to_string(),
                size: f[2].parse().unwrap_or(0),
                old: f.len() == 4,
            })
        })
        .collect()
}

/// Kann das Studio diese Datei öffnen?
fn is_video(name: &str) -> bool {
    let e = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(e.as_str(), "mp4" | "m4v" | "mov" | "webm" | "mkv" | "avi" | "wmv" | "flv" | "mpg" | "mpeg" | "ts")
}

pub fn json() -> String {
    let d = crate::upload_run::Dirs::default();
    let mut skip: HashSet<String> = crate::wallet_run::published_sd_hashes().into_iter().collect();
    skip.extend(crate::ytsync::sds());
    let r = ready(&std::fs::read_to_string(&d.list).unwrap_or_default(), &skip);
    let pick = |old: bool| -> String {
        let v: Vec<&Ready> = r.iter().filter(|x| x.old == old).collect();
        let first: Vec<String> = v.iter().take(20).map(|x| format!("{{\"sd\":{},\"name\":{},\"size\":{}}}", q(&x.sd), q(&x.name), x.size)).collect();
        format!("{{\"n\":{},\"first\":[{}]}}", v.len(), first.join(","))
    };
    let job = crate::upload_run::running();
    let files: Vec<(String, u64)> = crate::upload_run::list_files(&d)
        .into_iter()
        .filter(|(n, _)| !crate::ytsync::waiting(n) && job.as_ref().map(|j| &j.0) != Some(n))
        .collect();
    let vids = files.iter().filter(|(n, _)| is_video(n)).count();
    let first: Vec<String> = files.iter().take(20).map(|(n, s)| format!("{{\"name\":{},\"size\":{s}}}", q(n))).collect();
    let job = job.map(|(n, p)| format!("{{\"name\":{},\"pct\":{p}}}", q(&n))).unwrap_or_else(|| "null".into());
    format!(
        "{{\"ok\":true,\"ready\":{},\"old\":{},\"files\":{{\"n\":{},\"first\":[{}]}},\"vids\":{vids},\"job\":{job},\"queue\":{},\"studio\":{},\"readme\":{}}}",
        pick(false),
        pick(true),
        files.len(),
        first.join(","),
        crate::ytsync::counts_json(),
        crate::studio::status_json(),
        crate::readme::list()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nur_was_wirklich_offen_ist() {
        let (a, b, c, d) = ("aa".repeat(48), "bb".repeat(48), "cc".repeat(48), "dd".repeat(48));
        let list = format!("{a}\talt.sh\t10\t1\n{b}\tneu.mp4\t20\t2\th\tvideo/mp4\n{c}\tdraussen.mp4\t30\t3\th\tvideo/mp4\n{b}\tneu.mp4\t20\t4\th\tvideo/mp4\n{d}\tkaputt\n");
        let r = ready(&list, &HashSet::from([c]));
        assert_eq!(r.len(), 2, "veröffentlicht, doppelt und kaputt zählen nicht");
        assert_eq!((r[0].sd.as_str(), r[0].old, r[0].size), (b.as_str(), false, 20));
        assert_eq!((r[1].name.as_str(), r[1].old), ("alt.sh", true));
        assert!(ready("", &HashSet::new()).is_empty());
        assert!(is_video("Urlaub.MP4") && !is_video("bild.png") && !is_video("mp4"[..2].as_ref()));
    }
}
