//! Lembretes falados no Perguntar, iguais ao Kon atual:
//! "me lembra em 20 min de ligar pro cliente", "me lembra às 15h30 da reunião",
//! "lembrete amanhã às 9h pagar o boleto", "me lembre daqui a 2 horas de tirar o bolo".

use chrono::{DateTime, Datelike, Duration, Local, TimeZone, Timelike};
use regex_lite::Regex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rem { pub id: u64, pub text: String, pub at: i64, pub fired: bool }

pub fn parse(input: &str, now: DateTime<Local>) -> Option<(String, i64)> {
    let start = Regex::new(r"(?i)^\s*(?:me\s+)?(?:lembr(?:a|e|ar|ete)(?:-me)?|avis(?:a|e)(?:-me)?)\b[\s:,-]*").unwrap();
    let rel = Regex::new(r"(?i)\b(?:em|daqui\s+a|daqui|dentro\s+de)\s+(\d+(?:[.,]\d+)?|meia)\s*(min(?:uto)?s?|m|h(?:ora)?s?|seg(?:undo)?s?|s)\b(?:\s+e\s+(\d+)\s*(min(?:uto)?s?|m)\b)?").unwrap();
    let abs = Regex::new(r"(?i)(?:^|\s)(amanh[ãa]\s+|hoje\s+)?(?:às|as|ao|a)\s+(\d{1,2})(?:\s*[:h]\s*(\d{2}))?\s*(?:hs|h|horas?)?\b(?:\s*(?:da|de)\s+(manh[ãa]|tarde|noite))?").unwrap();
    // "meio-dia" e "meia-noite" viram hora; "15h da reunião" (sem "às") também vale
    let input = Regex::new(r"(?i)(?:^|\s)(?:ao\s+|às\s+|as\s+)?meio[\s-]dia\b").unwrap().replace(input, " às 12h").to_string();
    let input = Regex::new(r"(?i)(?:^|\s)(?:à\s+|a\s+)?meia[\s-]noite\b").unwrap().replace(&input, " às 0h").to_string();
    let input = input.as_str();
    let bare = Regex::new(r"(?i)(^|\s)(\d{1,2})(?:h(\d{2})?|:(\d{2}))\b").unwrap();
    let days = Regex::new(r"(?i)\b(?:em|daqui\s+a|dentro\s+de)\s+(\d{1,3}|um|uma)\s+(dias?|semanas?)\b").unwrap();
    let date = Regex::new(r"(?i)\b(?:no\s+)?dia\s+(\d{1,2})(?:/(\d{1,2}))?\b").unwrap();
    let wday = Regex::new(r"(?i)\b(?:na\s+|no\s+)?(?:pr[oó]xim[ao]\s+)?(domingo|segunda|ter[cç]a|quarta|quinta|sexta|s[aá]bado)(?:-feira)?\b").unwrap();
    let dayword = Regex::new(r"(?i)(?:^|\s)(amanh[ãa])(?:\s|$)").unwrap();
    let m = start.find(input)?;
    let mut rest = input[m.end()..].to_string();
    // dia pedido: "em 3 dias", "dia 15", "dia 5/2", "sexta"
    let mut day: Option<chrono::NaiveDate> = None;
    let today = now.date_naive();
    // "em 10 min da segunda via do boleto": com o tempo já dito, "segunda" faz parte do texto
    if rel.is_match(&rest) {}
    else if let Some(c) = days.captures(&rest) {
        let n: i64 = c[1].parse().unwrap_or(1);
        day = Some(today + Duration::days(if c[2].to_lowercase().starts_with('s') { n * 7 } else { n }));
        let w = c[0].to_string(); rest = rest.replacen(&w, " ", 1);
    } else if let Some(c) = date.captures(&rest) {
        let d: u32 = c[1].parse().ok()?;
        day = match c.get(2) {
            Some(mm) => { let mm: u32 = mm.as_str().parse().ok()?; let x = chrono::NaiveDate::from_ymd_opt(today.year(), mm, d)?; Some(if x < today { chrono::NaiveDate::from_ymd_opt(today.year() + 1, mm, d)? } else { x }) }
            None => (0..12).find_map(|k| { let m0 = today.month0() + k; chrono::NaiveDate::from_ymd_opt(today.year() + (m0 / 12) as i32, m0 % 12 + 1, d).filter(|x| *x >= today) }),
        };
        let w = c[0].to_string(); rest = rest.replacen(&w, " ", 1);
    } else if let Some(c) = wday.captures(&rest) {
        let k = c[1].to_lowercase();
        let t = ["do", "se", "te", "qua", "qui", "sex", "s"].iter().position(|p| if *p == "se" { k.starts_with("seg") } else if *p == "s" { k.starts_with("sá") || k.starts_with("sa") } else { k.starts_with(p) })? as i64;
        let mut n = (t - today.weekday().num_days_from_sunday() as i64).rem_euclid(7); if n == 0 { n = 7; }
        day = Some(today + Duration::days(n));
        let w = c[0].to_string(); rest = rest.replacen(&w, " ", 1);
    }
    if !abs.is_match(&rest) && !rel.is_match(&rest) {
        if let Some(c) = bare.captures(&rest) {
            let w = c[0].to_string(); let hm = format!("{}às {}h{}", &c[1], &c[2], c.get(3).or(c.get(4)).map_or("", |x| x.as_str()));
            rest = rest.replacen(&w, &hm, 1);
        } else if day.is_some() || dayword.is_match(&rest) { rest = format!("às 9h {rest}"); } // só o dia: avisa às 9h
    }
    let at;
    if let Some(c) = rel.captures(&rest) {
        let n: f64 = if c[1].eq_ignore_ascii_case("meia") { 0.5 } else { c[1].replace(',', ".").parse().ok()? };
        let unit = c[2].to_lowercase();
        let mut ms = if unit.starts_with('h') { n * 3_600_000.0 } else if unit.starts_with('s') { n * 1000.0 } else { n * 60_000.0 };
        if let Some(extra) = c.get(3) { ms += extra.as_str().parse::<f64>().ok()? * 60_000.0; }
        at = now.timestamp_millis() + ms as i64;
        let whole = c[0].to_string();
        rest = rest.replacen(&whole, " ", 1);
    } else if let Some(c) = abs.captures(&rest) {
        let mut h: u32 = c[2].parse().ok()?;
        let mi: u32 = c.get(3).map_or(Some(0), |x| x.as_str().parse().ok())?;
        let period = c.get(4).map_or(String::new(), |x| x.as_str().to_lowercase());
        if (period == "tarde" || period == "noite") && h < 12 { h += 12; }
        if h > 23 || mi > 59 { return None; }
        let mut d = now.with_hour(h)?.with_minute(mi)?.with_second(0)?.with_nanosecond(0)?;
        let tomorrow = c.get(1).map_or(false, |x| x.as_str().to_lowercase().starts_with("amanh")) || dayword.is_match(&rest);
        if let Some(x) = day { d = Local.from_local_datetime(&x.and_hms_opt(h, mi, 0)?).earliest()?; if d <= now { return None; } }
        else if tomorrow || d <= now { d = d + Duration::days(1); }
        at = d.timestamp_millis();
        let whole = c[0].to_string();
        rest = dayword.replace(&rest.replacen(&whole, " ", 1), " ").to_string();
    } else { return None; }
    let lead = Regex::new(r"(?i)^\s*(?:de|que|da|do|pra|para|a|o)\s+").unwrap();
    let ws = Regex::new(r"\s{2,}").unwrap();
    let mut t = ws.replace_all(&rest, " ").to_string();
    t = lead.replace(&t, "").to_string();
    let t = t.trim_end_matches(|c: char| c.is_whitespace() || ".,;:!?-".contains(c)).trim().to_string();
    let t = if t.is_empty() { "Lembrete".to_string() } else { let mut ch = t.chars(); ch.next().map(|f| f.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or(t) };
    Some((t, at))
}

pub fn describe(at: i64, now: DateTime<Local>) -> String {
    let d = Local.timestamp_millis_opt(at).single().unwrap_or(now);
    let hm = d.format("%H:%M").to_string();
    let mins = ((at - now.timestamp_millis()) as f64 / 60_000.0).round() as i64;
    if mins < 60 { return format!("em {} min (às {hm})", mins.max(1)); }
    format!("{} às {hm}", day_label(d, now))
}
/// "hoje", "amanhã", "sexta" ou "15/02".
pub fn day_label(d: DateTime<Local>, now: DateTime<Local>) -> String {
    match (d.date_naive() - now.date_naive()).num_days() {
        0 => "hoje".into(), 1 => "amanhã".into(),
        2..=6 => ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"][d.weekday().num_days_from_sunday() as usize].into(),
        _ => d.format("%d/%m").to_string(),
    }
}

fn file() -> std::path::PathBuf { crate::platform::data_dir().join("reminders.json") }
pub fn load() -> Vec<Rem> { crate::store::load(&file()).unwrap_or_default() }
pub fn save(l: &[Rem]) { crate::store::save(&file(), &l, true); }

#[cfg(test)]
mod t {
    use super::*;
    fn now() -> DateTime<Local> { Local.with_ymd_and_hms(2026, 11, 21, 10, 0, 0).unwrap() }
    #[test] fn frases() {
        let (t, at) = parse("me lembra em 20 min de ligar pro cliente", now()).unwrap();
        assert_eq!((t.as_str(), at - now().timestamp_millis()), ("Ligar pro cliente", 20 * 60_000));
        let (t, at) = parse("me lembra às 15h30 da reunião", now()).unwrap();
        assert_eq!(t, "Reunião"); assert_eq!(Local.timestamp_millis_opt(at).unwrap().format("%d %H:%M").to_string(), "21 15:30");
        let (t, at) = parse("lembrete amanhã às 9h pagar o boleto", now()).unwrap();
        assert_eq!(t, "Pagar o boleto"); assert_eq!(Local.timestamp_millis_opt(at).unwrap().format("%d %H:%M").to_string(), "22 09:00");
        let (_, at) = parse("me lembre daqui a 2 horas de tirar o bolo", now()).unwrap();
        assert_eq!(at - now().timestamp_millis(), 2 * 3_600_000);
        let (_, at) = parse("me avisa às 8 da noite de regar", now()).unwrap();
        assert_eq!(Local.timestamp_millis_opt(at).unwrap().format("%H:%M").to_string(), "20:00");
        // 21/11/2026 é sábado
        let f = |s: &str| { let (t, at) = parse(s, now()).unwrap_or_else(|| panic!("não entendeu: {s}")); (t, Local.timestamp_millis_opt(at).unwrap().format("%d/%m %H:%M").to_string()) };
        assert_eq!(f("me lembra sexta às 14h de enviar a medição"), ("Enviar a medição".into(), "27/11 14:00".into()));
        assert_eq!(f("me lembra dia 5 de pagar o DAS"), ("Pagar o DAS".into(), "05/12 09:00".into()));
        assert_eq!(f("me lembra em 3 dias de ligar"), ("Ligar".into(), "24/11 09:00".into()));
        assert_eq!(f("me lembra 15h da reunião"), ("Reunião".into(), "21/11 15:00".into()));
        assert_eq!(f("me lembra ao meio-dia de almoçar"), ("Almoçar".into(), "21/11 12:00".into()));
        assert_eq!(f("me lembra amanhã de comprar pão"), ("Comprar pão".into(), "22/11 09:00".into()));
        assert_eq!(f("me lembra à meia-noite de dormir"), ("Dormir".into(), "22/11 00:00".into()));
        assert_eq!(f("me lembra às 9h amanhã de sair"), ("Sair".into(), "22/11 09:00".into()));
        assert_eq!(f("me lembra em 10 min da segunda via do boleto"), ("Segunda via do boleto".into(), "21/11 10:10".into()));
        assert!(parse("quanto é 2+2", now()).is_none());
        assert!(parse("me lembra de comprar pão", now()).is_none());
    }
}
