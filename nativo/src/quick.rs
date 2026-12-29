//! Atalhos: programas, pastas, sites e comandos que você abre todo dia (quick.json).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Quick { pub id: u64, pub kind: String, pub label: String, pub target: String }

fn file() -> std::path::PathBuf { crate::platform::data_dir().join("quick.json") }

pub fn load() -> Vec<Quick> { crate::store::load(&file()).unwrap_or_default() }
pub fn save(list: &[Quick]) { crate::store::save(&file(), &list, true); }

/// Nome automático quando você não escreve um: nome do arquivo/pasta, domínio do site ou 1ª palavra do comando.
pub fn auto_label(kind: &str, target: &str) -> String {
    let t = target.trim().trim_matches('"');
    match kind {
        "site" => t.trim_start_matches("https://").trim_start_matches("http://").trim_start_matches("www.").split('/').next().unwrap_or(t).to_string(),
        "cmd" => t.split_whitespace().next().unwrap_or(t).to_string(),
        _ => { let b = crate::claude::base_name(t); let b = b.strip_suffix(".exe").or(b.strip_suffix(".EXE")).map(String::from).unwrap_or(b); if b.is_empty() { t.to_string() } else { b } }
    }
}

pub fn run(q: &Quick) -> Result<(), String> {
    let t = q.target.trim();
    if t.is_empty() { return Err("Atalho vazio".into()); }
    match q.kind.as_str() {
        "site" => {
            let url = if t.starts_with("http://") || t.starts_with("https://") { t.to_string() } else { format!("https://{t}") };
            open_shell(&url)
        }
        "cmd" => {
            // comando escrito por você: abre numa janela própria do Prompt para você ver a saída
            let home = std::env::var_os("USERPROFILE").unwrap_or_default();
            let mut c = std::process::Command::new("cmd");
            // janela nova e o comando exatamente como você escreveu, com as aspas dele (/s tira só o par de fora)
            #[cfg(windows)] { use std::os::windows::process::CommandExt; c.raw_arg(format!("/d /s /k \"{t}\"")).creation_flags(0x10); }
            #[cfg(not(windows))] { c.args(["/k", t]); }
            c.current_dir(home).spawn().map(|_| ()).map_err(|e| e.to_string())
        }
        _ => {
            if !std::path::Path::new(t.trim_matches('"')).exists() { return Err("Não encontrei esse caminho".into()); }
            open_shell(t.trim_matches('"'))
        }
    }
}

pub fn open_shell(target: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::core::{HSTRING, PCWSTR};
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let r = unsafe { ShellExecuteW(None, &HSTRING::from("open"), &HSTRING::from(target), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
        if r.0 as isize > 32 { Ok(()) } else { Err("Não consegui abrir".into()) }
    }
    #[cfg(not(windows))]
    { std::process::Command::new("xdg-open").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string()) }
}

/// Abre um endereço da web. Só http e https: um link vindo de fora nunca abre um programa.
pub fn open_web(url: &str) -> Result<(), String> {
    if url.starts_with("https://") || url.starts_with("http://") { open_shell(url) } else { Err("Link inválido".into()) }
}

pub fn pick(folder: bool) -> Option<String> {
    #[cfg(windows)]
    {
        let d = rfd::FileDialog::new().set_title(if folder { "Escolha a pasta" } else { "Escolha o programa ou arquivo" });
        let r = if folder { d.pick_folder() } else { d.pick_file() };
        r.map(|p| p.to_string_lossy().to_string())
    }
    #[cfg(not(windows))]
    { let _ = folder; None }
}

#[cfg(test)]
mod t {
    use super::auto_label as a;
    #[cfg(windows)]
    #[test] fn comando_com_espacos_e_aspas() {
        let d = std::env::temp_dir().join("kon teste cmd"); let _ = std::fs::create_dir_all(&d); let f = d.join("ok.txt"); let _ = std::fs::remove_file(&f);
        super::run(&super::Quick { id: 1, kind: "cmd".into(), label: String::new(), target: format!("echo feito> \"{}\" && exit", f.display()) }).unwrap();
        for _ in 0..50 { if f.exists() { break; } std::thread::sleep(std::time::Duration::from_millis(100)); }
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(std::fs::read_to_string(&f).unwrap_or_default().contains("feito"));
    }
    #[test] fn nomes() {
        assert_eq!(a("site", "https://www.sinapi.caixa.gov.br/x"), "sinapi.caixa.gov.br");
        assert_eq!(a("app", "C:\\Program Files\\Revit\\Revit.exe"), "Revit");
        assert_eq!(a("cmd", "code C:\\proj"), "code");
    }
}
