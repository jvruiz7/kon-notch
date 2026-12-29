//! Acabamento "Vidro": o papel de parede do monitor onde a ilha está, desfocado e escurecido, desenhado atrás dela
//! no lugar certo (a mesma ideia do Mica do Windows 11). Não depende de efeito do sistema: funciona em qualquer
//! placa de vídeo, aparece nos prints e só trabalha quando o papel de parede ou o monitor muda.

use std::sync::{Arc, Mutex};

/// Papel de parede de um monitor (pixels físicos).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wall { pub path: String, pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub mode: u8, pub bg: [u8; 3], pub span: Option<(i32, i32, i32, i32)> }
// mode: 0 centro, 1 lado a lado, 2 esticar, 3 ajustar, 4 preencher, 5 estender por todos os monitores

pub struct Pane { pub size: [usize; 2], pub rgba: Vec<u8>, pub wall: Wall, pub gen: u64 }
pub type Shared = Arc<Mutex<Option<Arc<Pane>>>>;

pub fn start(repaint: impl Fn() + Send + 'static) -> Shared {
    let st: Shared = Arc::new(Mutex::new(None));
    let s2 = st.clone();
    std::thread::spawn(move || {
        let mut last: Option<(Wall, Option<std::time::SystemTime>)> = None;
        let mut gen = 0;
        loop {
            if let Some(w) = crate::platform::wallpaper() {
                let mt = std::fs::metadata(&w.path).and_then(|m| m.modified()).ok();
                let key = (w.clone(), mt);
                if last.as_ref() != Some(&key) {
                    let img = load(&w.path);
                    gen += 1;
                    let (size, rgba) = render(img.as_ref(), &w);
                    *s2.lock().unwrap() = Some(Arc::new(Pane { size, rgba, wall: w, gen }));
                    last = Some(key);
                    repaint();
                }
            }
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
    st
}

fn load(path: &str) -> Option<image::RgbImage> {
    let open = |p: &std::path::Path| -> Option<image::RgbImage> {
        let r = image::ImageReader::open(p).ok()?.with_guessed_format().ok()?;
        let im = r.decode().ok()?;
        // reduz já aqui: um papel de parede 8K não precisa ficar na memória
        Some(im.thumbnail(960, 960).to_rgb8())
    };
    if !path.is_empty() { if let Some(i) = open(std::path::Path::new(path)) { return Some(i); } }
    // formato que o Kon não lê (HEIC, WebP): o Windows sempre guarda uma cópia em JPEG
    let t = std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("Microsoft\\Windows\\Themes\\TranscodedWallpaper"))?;
    open(&t)
}

/// Cor do papel de parede no ponto (u, v) do monitor, conforme o ajuste escolhido no Windows.
fn place(w: &Wall, iw: f32, ih: f32, u: f32, v: f32) -> Option<(f32, f32)> {
    let (mut mw, mut mh, mut px, mut py) = (w.w as f32, w.h as f32, u * w.w as f32, v * w.h as f32);
    if let (5, Some((sx, sy, sw, sh))) = (w.mode, w.span) { px += (w.x - sx) as f32; py += (w.y - sy) as f32; mw = sw as f32; mh = sh as f32; }
    let k = match w.mode { 2 => return Some((px / mw, py / mh)), 3 => (mw / iw).min(mh / ih), _ => (mw / iw).max(mh / ih) };
    // centro e lado a lado dependem do tamanho original; desfocado, "preencher" dá o mesmo clima
    let (x, y) = ((px - mw / 2.0) / (iw * k) + 0.5, (py - mh / 2.0) / (ih * k) + 0.5);
    ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some((x, y))
}

const TINT: [f32; 3] = [0.055, 0.055, 0.095];
/// Luminância máxima atrás do texto: com ela, o texto secundário passa de 4,5:1 sobre qualquer papel de parede.
const CAP: f32 = 0.058;
fn lin(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
pub fn lum(c: [f32; 3]) -> f32 { 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]) }

fn glassy(c: [f32; 3]) -> [f32; 3] {
    let g = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
    let mut o = [0.0; 3];
    for i in 0..3 { let s = (g + (c[i] - g) * 1.45).clamp(0.0, 1.0); o[i] = s * 0.52 + TINT[i] * 0.48; }
    // aperta o que ficou claro demais, sem achatar as diferenças
    let l = lum(o);
    let t = CAP * (1.0 - (-l / CAP).exp());
    if l > 1e-5 { let k = (t / l).powf(1.0 / 2.2); for v in &mut o { *v *= k; } }
    o
}

pub fn render(img: Option<&image::RgbImage>, w: &Wall) -> ([usize; 2], Vec<u8>) {
    let bg = [w.bg[0] as f32 / 255.0, w.bg[1] as f32 / 255.0, w.bg[2] as f32 / 255.0];
    let (sw, sh) = (((w.w / 10).clamp(64, 420)) as usize, ((w.h / 10).clamp(40, 260)) as usize);
    let mut buf = vec![[0f32; 3]; sw * sh];
    for y in 0..sh { for x in 0..sw {
        let (u, v) = ((x as f32 + 0.5) / sw as f32, (y as f32 + 0.5) / sh as f32);
        buf[y * sw + x] = img.and_then(|i| { let (iw, ih) = (i.width() as f32, i.height() as f32); place(w, iw, ih, u, v).map(|(a, b)| { let p = i.get_pixel(((a * iw) as u32).min(i.width() - 1), ((b * ih) as u32).min(i.height() - 1)); [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0] }) }).unwrap_or(bg);
    } }
    // três passadas de média móvel ≈ desfoque gaussiano de ~34 px na tela
    for _ in 0..3 { box_blur(&mut buf, sw, sh, 3); }
    // amplia com interpolação e um grão mínimo, para o degradê não formar faixas
    let (ow, oh) = (sw * 3, sh * 3);
    let mut out = Vec::with_capacity(ow * oh * 4);
    let mut rnd = 0x9E37_79B9u32;
    for y in 0..oh { for x in 0..ow {
        let (fx, fy) = (((x as f32 + 0.5) / 3.0 - 0.5).clamp(0.0, sw as f32 - 1.0), ((y as f32 + 0.5) / 3.0 - 0.5).clamp(0.0, sh as f32 - 1.0));
        let (x0, y0) = (fx as usize, fy as usize); let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
        let mut c = [0.0; 3];
        for i in 0..3 { c[i] = (buf[y0 * sw + x0][i] * (1.0 - tx) + buf[y0 * sw + x1][i] * tx) * (1.0 - ty) + (buf[y1 * sw + x0][i] * (1.0 - tx) + buf[y1 * sw + x1][i] * tx) * ty; }
        let c = glassy(c);
        rnd ^= rnd << 13; rnd ^= rnd >> 17; rnd ^= rnd << 5;
        let n = ((rnd & 0xff) as f32 / 255.0 - 0.5) * 1.6;
        for v in c { out.push((v * 255.0 + n).round().clamp(0.0, 255.0) as u8); }
        out.push(255);
    } }
    ([ow, oh], out)
}

fn box_blur(b: &mut [[f32; 3]], w: usize, h: usize, r: usize) {
    let mut line = vec![[0f32; 3]; w.max(h)];
    let mut pass = |n: usize, at: &dyn Fn(usize) -> usize, b: &mut [[f32; 3]]| {
        for i in 0..n { line[i] = b[at(i)]; }
        for i in 0..n {
            let mut s = [0f32; 3];
            for k in 0..=2 * r { let j = (i + k).saturating_sub(r).min(n - 1); for c in 0..3 { s[c] += line[j][c]; } }
            for c in 0..3 { b[at(i)][c] = s[c] / (2 * r + 1) as f32; }
        }
    };
    for y in 0..h { pass(w, &|i| y * w + i, b); }
    for x in 0..w { pass(h, &|i| i * w + x, b); }
}

#[cfg(test)]
mod t {
    use super::*;
    fn wall(mode: u8) -> Wall { Wall { w: 1920, h: 1080, mode, ..Default::default() } }
    /// contraste do texto secundário (branco a 74%) e terciário (62%) sobre o vidro
    fn contrast(bg: [f32; 3], a: f32) -> f32 { let t = [0, 1, 2].map(|i| a + (1.0 - a) * bg[i]); (lum(t) + 0.05) / (lum(bg) + 0.05) }
    #[test] fn texto_legivel_em_qualquer_papel_de_parede() {
        for c in [[255u8, 255, 255], [255, 240, 120], [120, 220, 255], [255, 80, 80], [0, 0, 0], [30, 160, 60], [128, 128, 128]] {
            let im = image::RgbImage::from_pixel(64, 36, image::Rgb(c));
            let (_, px) = render(Some(&im), &wall(4));
            let bg = [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0];
            assert!(contrast(bg, 0.74) >= 6.0, "{c:?} {}", contrast(bg, 0.74));
            assert!(contrast(bg, 0.62) >= 4.5, "{c:?} {}", contrast(bg, 0.62));
        }
    }
    #[test] fn ajustes_do_windows() {
        // preencher: imagem quadrada em tela 16:9 corta em cima e embaixo
        let (_, y) = place(&wall(4), 100.0, 100.0, 0.5, 0.0).unwrap(); assert!(y > 0.2);
        assert!(place(&wall(3), 100.0, 100.0, 0.0, 0.5).is_none()); // ajustar: sobra faixa dos lados
        assert_eq!(place(&wall(2), 100.0, 100.0, 0.25, 0.5), Some((0.25, 0.5)));
        let w = Wall { x: 1920, span: Some((0, 0, 3840, 1080)), ..wall(5) }; // 2º monitor vê a metade direita
        assert!(place(&w, 3840.0, 1080.0, 0.0, 0.5).unwrap().0 >= 0.5);
        assert_eq!(render(None, &Wall { bg: [20, 40, 80], ..wall(4) }).0, [576, 324]);
    }
}
