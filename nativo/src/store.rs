//! Gravação segura dos dados do Kon: escreve num temporário, garante que chegou ao disco e só então troca.
//! Guarda também a versão anterior (.bak): um arquivo estragado por queda de energia não zera suas tarefas.

use std::path::Path;

pub fn load<T: serde::de::DeserializeOwned>(p: &Path) -> Option<T> {
    let read = |p: &Path| std::fs::read_to_string(p).ok().and_then(|s| serde_json::from_str(&s).ok());
    read(p).or_else(|| read(&p.with_extension("bak")))
}

pub fn save<T: serde::Serialize>(p: &Path, v: &T, backup: bool) {
    if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
    let Ok(s) = serde_json::to_string_pretty(v) else { return };
    let tmp = p.with_extension("tmp");
    let ok = (|| -> std::io::Result<()> { let mut f = std::fs::File::create(&tmp)?; std::io::Write::write_all(&mut f, s.as_bytes())?; f.sync_all() })().is_ok();
    if !ok { return; }
    if backup { let _ = std::fs::rename(p, p.with_extension("bak")); }
    let _ = std::fs::rename(&tmp, p);
}

#[cfg(test)]
mod t {
    #[test] fn arquivo_estragado_usa_a_copia() {
        let d = std::env::temp_dir().join("kon-store-test"); let _ = std::fs::remove_dir_all(&d);
        let p = d.join("tasks.json");
        super::save(&p, &vec![1, 2], true); super::save(&p, &vec![1, 2, 3], true);
        assert_eq!(super::load::<Vec<i32>>(&p), Some(vec![1, 2, 3]));
        std::fs::write(&p, "").unwrap();
        assert_eq!(super::load::<Vec<i32>>(&p), Some(vec![1, 2]));
        assert_eq!(super::load::<Vec<i32>>(&d.join("nada.json")), None);
    }
}
