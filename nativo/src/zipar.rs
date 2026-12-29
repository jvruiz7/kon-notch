//! Compacta arquivos e pastas num .zip, sem chamar nenhum outro programa.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// `items`: arquivos ou pastas; cada um entra no zip com o próprio nome (as pastas, com tudo dentro).
pub fn zip(items: &[PathBuf], dest: &Path) -> Result<(), String> {
    let part = dest.with_extension("zip.parte");
    let r = (|| {
        let mut z = zip::ZipWriter::new(std::io::BufWriter::new(std::fs::File::create(&part).map_err(|e| e.to_string())?));
        for p in items { let name = p.file_name().map(|n| n.to_string_lossy().to_string()).ok_or("nome inválido")?; add(&mut z, p, &name, dest, &part)?; }
        z.finish().map_err(|e| e.to_string())?.flush().map_err(|e| e.to_string())
    })();
    if let Err(e) = r { let _ = std::fs::remove_file(&part); return Err(e); }
    std::fs::rename(&part, dest).map_err(|e| { let _ = std::fs::remove_file(&part); e.to_string() })
}

fn add<W: Write + std::io::Seek>(z: &mut zip::ZipWriter<W>, p: &Path, name: &str, dest: &Path, part: &Path) -> Result<(), String> {
    if p == dest || p == part { return Ok(()); }
    let md = std::fs::symlink_metadata(p).map_err(|e| format!("{name}: {e}"))?;
    if md.file_type().is_symlink() { return Ok(()); }
    let when = md.modified().ok().and_then(|t| {
        use chrono::{Datelike, Timelike};
        let d: chrono::DateTime<chrono::Local> = t.into();
        zip::DateTime::from_date_and_time(d.year().try_into().ok()?, d.month() as u8, d.day() as u8, d.hour() as u8, d.minute() as u8, d.second().min(59) as u8).ok()
    }).unwrap_or_default();
    let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).last_modified_time(when).large_file(md.len() >= u32::MAX as u64);
    if md.is_dir() {
        z.add_directory(format!("{name}/"), opt).map_err(|e| e.to_string())?;
        let mut l: Vec<_> = std::fs::read_dir(p).map_err(|e| format!("{name}: {e}"))?.flatten().map(|e| e.path()).collect(); l.sort();
        for c in l { let n = c.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(); add(z, &c, &format!("{name}/{n}"), dest, part)?; }
        return Ok(());
    }
    let mut f = std::fs::File::open(p).map_err(|e| format!("{name}: {e}"))?;
    z.start_file(name, opt).map_err(|e| e.to_string())?;
    let mut b = vec![0u8; 256 * 1024];
    loop { let n = f.read(&mut b).map_err(|e| format!("{name}: {e}"))?; if n == 0 { return Ok(()); } z.write_all(&b[..n]).map_err(|e| e.to_string())?; }
}

#[cfg(test)]
mod t {
    #[test] fn compacta_arquivo_e_pasta() {
        let d = std::env::temp_dir().join(format!("kon-zip-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("Obra ção/sub")).unwrap(); std::fs::write(d.join("Obra ção/sub/planta é.txt"), "olá ".repeat(9000)).unwrap(); std::fs::write(d.join("a.txt"), "a").unwrap();
        let out = d.join("fim.zip"); super::zip(&[d.join("a.txt"), d.join("Obra ção")], &out).unwrap();
        let mut z = zip::ZipArchive::new(std::fs::File::open(&out).unwrap()).unwrap();
        let names: Vec<String> = (0..z.len()).map(|i| z.by_index(i).unwrap().name().to_string()).collect();
        assert_eq!(names, ["a.txt", "Obra ção/", "Obra ção/sub/", "Obra ção/sub/planta é.txt"]);
        let mut s = String::new(); std::io::Read::read_to_string(&mut z.by_name("Obra ção/sub/planta é.txt").unwrap(), &mut s).unwrap(); assert_eq!(s, "olá ".repeat(9000));
        assert!(super::zip(&[d.join("nao-existe")], &d.join("x.zip")).is_err()); assert!(!d.join("x.zip").exists() && !d.join("x.zip.parte").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
