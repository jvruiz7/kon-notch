//! Histórico da área de transferência, igual ao Kon atual: só texto, máx. 40 itens,
//! fica só neste computador (clipboard.json) e ignora o que parece senha, chave ou cartão.

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX: usize = 40;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Clip { pub id: u64, pub text: String, pub at: i64, pub pinned: bool }

#[derive(Default)]
pub struct State { pub list: Vec<Clip>, pub on: bool, pub key_offer: Option<String>, last: String, skip_next: Option<String>, suspend_until: Option<std::time::Instant> }

pub type Shared = Arc<Mutex<State>>;

fn path() -> std::path::PathBuf { crate::platform::data_dir().join("clipboard.json") }

fn save(list: &[Clip]) {
    let p = path();
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    if let Ok(s) = serde_json::to_string(list) {
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, &p); }
    }
}

fn luhn(d: &str) -> bool {
    d.bytes().rev().enumerate().map(|(i, b)| { let n = (b - b'0') as u32; if i % 2 == 1 { let x = n * 2; if x > 9 { x - 9 } else { x } } else { n } }).sum::<u32>() % 10 == 0
}
fn is_cnpj(d: &str) -> bool {
    let v: Vec<u32> = d.bytes().map(|b| (b - b'0') as u32).collect();
    if v.len() != 14 { return false; }
    let dv = |n: usize| { let mut w = n as u32 - 7; let mut s = 0; for x in &v[..n] { s += x * w; w = if w == 2 { 9 } else { w - 1 }; } let r = s % 11; if r < 2 { 0 } else { 11 - r } };
    dv(12) == v[12] && dv(13) == v[13]
}
pub fn looks_secret(t: &str) -> bool {
    let s = t.trim();
    const PREFIX: [&str; 16] = ["sk-", "sk_", "pk_", "rk_", "AIza", "AQ.Ab", "ghp_", "gho_", "github_pat_", "xoxa-", "xoxb-", "xoxp-", "xoxr-", "xoxs-", "glpat-", "AKIA"];
    if PREFIX.iter().any(|p| s.starts_with(p)) || s.starts_with("ya29.") { return true; }
    if s.starts_with("eyJ") && s.matches('.').count() >= 2 { return true; } // JWT
    if s.contains("-----BEGIN") && s.contains("PRIVATE KEY-----") { return true; }
    // cartão: 13 a 19 dígitos que passam na conta de Luhn (CNPJ, telefone e código de barras não são cartão)
    let digits: String = s.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
    if (13..=19).contains(&digits.len()) && digits.chars().all(|c| c.is_ascii_digit()) && luhn(&digits) && !is_cnpj(&digits) { return true; }
    // caminhos, e-mails, sites e nomes de arquivo têm maiúscula, número e símbolo, mas não são senha
    let path = s.contains(":\\") || s.starts_with("\\\\") || s.starts_with('/') || s.starts_with("www.");
    let mail = s.split_once('@').map_or(false, |(a, b)| !a.is_empty() && b.contains('.') && !b.ends_with('.') && b.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'));
    let file = s.rsplit_once('.').map_or(false, |(a, e)| a.len() > 1 && (2..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()) && e.chars().any(|c| c.is_ascii_alphabetic()) && a.chars().all(|c| c.is_alphanumeric() || "_-.()".contains(c)));
    if path || mail || file { return false; }
    let n = s.chars().count();
    if !s.contains(char::is_whitespace) && (12..=200).contains(&n) && !s.starts_with("http://") && !s.starts_with("https://")
        && s.chars().any(|c| c.is_ascii_lowercase()) && s.chars().any(|c| c.is_ascii_uppercase()) && s.chars().any(|c| c.is_ascii_digit())
        && (s.chars().any(|c| !c.is_alphanumeric() && c != '_') || n >= 24) { return true; }
    false
}

pub fn start(on: bool, repaint: impl Fn() + Send + 'static) -> Shared {
    let list: Vec<Clip> = std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let st = Arc::new(Mutex::new(State { list, on, ..Default::default() }));
    let s2 = st.clone();
    std::thread::spawn(move || {
        let mut cb = None;
        let mut seq = u32::MAX;
        loop {
            std::thread::sleep(Duration::from_millis(if cfg!(windows) { 300 } else { 700 }));
            // só abre a área de transferência quando algo novo foi copiado: abrir a toda hora disputa com o Excel e o Word
            let now_seq = crate::platform::clip_seq();
            if cfg!(windows) { if now_seq == seq { continue; } if crate::platform::clip_private() { seq = now_seq; continue; } }
            if cb.is_none() { cb = arboard::Clipboard::new().ok(); }
            let Some(c) = cb.as_mut() else { continue };
            let t = match c.get_text() { Ok(t) => t, Err(arboard::Error::ClipboardOccupied) => continue, Err(_) => { seq = now_seq; continue } };
            seq = now_seq;
            let mut g = s2.lock().unwrap();
            if g.suspend_until.map_or(false, |u| std::time::Instant::now() < u) { g.last = t; continue; }
            if t == g.last { continue; }
            g.last = t.clone();
            if g.skip_next.take().as_deref() == Some(t.as_str()) { continue; }
            // chave copiada do AI Studio ou do Console da Anthropic: o Kon oferece usar (a chave em si não fica aqui)
            let tt = t.trim();
            if crate::secrets::valid("gemini", tt) { g.key_offer = Some("gemini".into()); drop(g); repaint(); continue; }
            if crate::secrets::valid("anthropic", tt) { g.key_offer = Some("anthropic".into()); drop(g); repaint(); continue; }
            if !g.on || t.trim().is_empty() || t.len() > 20000 || looks_secret(&t) { continue; }
            g.list.retain(|x| x.text != t);
            let id = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0) as u64;
            g.list.insert(0, Clip { id, text: t, at: chrono::Utc::now().timestamp_millis(), pinned: false });
            let (mut pin, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut g.list).into_iter().partition(|x| x.pinned);
            pin.extend(rest); pin.truncate(MAX);
            g.list = pin; save(&g.list);
            drop(g); repaint();
        }
    });
    st
}

pub fn copy(st: &Shared, id: u64) -> bool {
    let mut g = st.lock().unwrap();
    let Some(t) = g.list.iter().find(|x| x.id == id).map(|x| x.text.clone()) else { return false };
    g.last = t.clone();
    arboard::Clipboard::new().and_then(|mut c| c.set_text(t)).is_ok()
}
pub fn remove(st: &Shared, id: u64) { let mut g = st.lock().unwrap(); g.list.retain(|x| x.id != id); save(&g.list); }
pub fn pin(st: &Shared, id: u64) {
    let mut g = st.lock().unwrap();
    for x in g.list.iter_mut() { if x.id == id { x.pinned = !x.pinned; } }
    let (mut p, r): (Vec<_>, Vec<_>) = std::mem::take(&mut g.list).into_iter().partition(|x| x.pinned);
    p.extend(r); g.list = p; save(&g.list);
}
pub fn clear(st: &Shared) { let mut g = st.lock().unwrap(); g.list.retain(|x| x.pinned); save(&g.list); }
pub fn set_on(st: &Shared, on: bool) {
    let mut g = st.lock().unwrap(); g.on = on;
    // ao religar, não grava o que já estava copiado enquanto estava pausado
    if on { if let Ok(t) = arboard::Clipboard::new().and_then(|mut c| c.get_text()) { g.last = t; } }
}

#[cfg(test)]
mod t {
    use super::looks_secret as s;
    #[test] fn secretos() {
        assert!(s("sk-ant-abc123")); assert!(s("AIzaSyD-xxxxxxxx")); assert!(s("4111 1111 1111 1111"));
        assert!(s("Senha#Forte2024")); assert!(s("eyJhbGc.eyJzdWI.sig"));
        assert!(!s("olá mundo")); assert!(!s("https://Exemplo.com/A1b2c3d4e5")); assert!(!s("12345")); assert!(!s("11.222.333/0001-81")); assert!(!s("11222333000181")); assert!(!s("5592991234567"));
        assert!(!s("C:\\Users\\Joao\\Projeto2026\\Obra-12.dwg")); assert!(!s("Joao.Silva2026@gmail.com")); assert!(!s("Orcamento_Reforma_v3_2026.xlsx")); assert!(s("Xk9#mPq2$vLw")); assert!(!s("reunião às 15h"));
    }
}

/// Ler/escrever a área de transferência sem que isso entre no histórico (usado pelo Ctrl+Alt+R).
pub fn suspend(st: &Shared, ms: u64) { st.lock().unwrap().suspend_until = Some(std::time::Instant::now() + std::time::Duration::from_millis(ms)); }
pub fn read_text() -> String { arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default() }
pub fn write_text(t: &str) { let _ = arboard::Clipboard::new().and_then(|mut c| c.set_text(t.to_string())); }
