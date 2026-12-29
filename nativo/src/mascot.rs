//! O mascote do Kon, a partir do desenho do dono: corpo gordinho de base lisa, duas orelhas redondas e olhos ovais.
//! O corpo é uma imagem com volume (assets/corpo-*.png) e a cor das orelhas é uma segunda imagem por cima, que some até a altura dos olhos.

use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood { Idle, Working, Attention, Done, Error, Eating, Music, Calm, Sleep, Listening }

fn hex(h: u32) -> Color32 { Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8) }
fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
const INK: Color32 = Color32::from_rgb(17, 17, 17);

fn tint(m: Mood) -> Color32 {
    match m { Mood::Attention => hex(0xFFF1DC), Mood::Done => hex(0xE3F7EE), Mood::Music => hex(0xFFEAF3), Mood::Calm => hex(0xF1EEFF), Mood::Sleep => hex(0xEEF0F6), Mood::Listening => hex(0xFFECEC), _ => Color32::WHITE }
}

/* ───────── personagem, cor e olhos (Ajustes → Mascote) ───────── */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eyes { Oval, Round, Big }
pub const EYES: [(Eyes, &str, &str); 3] = [(Eyes::Oval, "classico", "Ovais"), (Eyes::Round, "redondo", "Redondos"), (Eyes::Big, "grande", "Grandes")];
/// Corpo preto com a cor nas orelhas; "auto" é o Kon de fábrica. Preto e branco são os lisos.
pub const COLORS: [(&str, &str, u32); 8] = [("auto", "Azul", 0x2F94FF), ("roxo", "Roxo", 0x8A68FF), ("menta", "Menta", 0x35CFA0), ("amarelo", "Amarelo", 0xFFC93C), ("laranja", "Laranja", 0xFF8A3D), ("rosa", "Rosa", 0xFF69AA), ("preto", "Preto", 0x0D0E14), ("branco", "Branco", 0xFFFFFF)];

/// `body`: cor do corpo (nada = preto). `ears`: cor do degradê das orelhas.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style { pub body: Option<u32>, pub ears: Option<u32>, pub eyes: Eyes }
impl Style {
    pub fn from_ids(color: &str, eyes: &str) -> Style {
        let own = color.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
        let (body, ears) = match (own, color) {
            (Some(c), _) => (Some(c), Some(ear_of(c))),
            (_, "preto") => (None, None),
            (_, "branco") => (Some(0xFFFFFF), Some(0xB9A4FF)),
            _ => (None, Some(COLORS.iter().find(|c| c.0 == color).unwrap_or(&COLORS[0]).2)),
        };
        Style { body, ears, eyes: EYES.iter().find(|e| e.1 == eyes).map_or(Eyes::Oval, |e| e.0) }
    }
    /// Corpo escuro: pede olhos claros e contorno de luz.
    pub fn dark(&self) -> bool { self.body.is_none_or(|c| { let c = hex(c); 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * (c.b() as f32) < 84.0 }) }
}
/// Cor e olhos guardados por uma versão antiga: passa para a opção equivalente de agora, para os Ajustes mostrarem a escolha certa.
pub fn known(color: &str, eyes: &str) -> (String, String) {
    let own = color.len() == 7 && color.strip_prefix('#').is_some_and(|h| u32::from_str_radix(h, 16).is_ok());
    let c = if own || COLORS.iter().any(|c| c.0 == color) { color } else if color == "lilas" { "roxo" } else { "auto" };
    (c.into(), if EYES.iter().any(|e| e.1 == eyes) { eyes } else { "classico" }.into())
}
/// Na cor própria, as orelhas são a mesma cor puxada para o tom vizinho, um pouco mais viva (num cinza, só mais clara ou mais escura).
fn ear_of(c: u32) -> u32 {
    let h = egui::epaint::Hsva::from_rgb([(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]);
    let e = if h.s < 0.08 { egui::epaint::Hsva::new(h.h, h.s, if h.v > 0.5 { h.v * 0.72 } else { h.v + 0.35 }, 1.0) } else { egui::epaint::Hsva::new((h.h - 0.055).rem_euclid(1.0), h.s * 0.92, (h.v + 0.12).min(1.0), 1.0) };
    let [r, g, b] = e.to_rgb().map(|x| (x * 255.0).round() as u32);
    r << 16 | g << 8 | b
}
/// Matiz (0..1) e tom (0 escuro, 0,5 vivo, 1 claro) → cor. É o que as duas barras de "sua cor" controlam.
pub fn hue_tone(h: f32, t: f32) -> u32 {
    let (sat, v) = if t < 0.5 { (0.80, 0.12 + 1.76 * t) } else { (0.80 - 1.44 * (t - 0.5), 1.0) };
    let [r, g, b] = egui::epaint::Hsva::new(h, sat, v, 1.0).to_rgb().map(|x| (x * 255.0).round() as u32);
    r << 16 | g << 8 | b
}
/// O inverso, para abrir as barras na cor salva.
pub fn to_hue_tone(c: u32) -> (f32, f32) {
    let h = egui::epaint::Hsva::from_rgb([(c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0]);
    (h.h, if h.v < 0.995 { ((h.v - 0.12) / 1.76).clamp(0.0, 0.5) } else { (0.5 + (0.80 - h.s) / 1.44).clamp(0.5, 1.0) })
}

/// Postura do momento: para onde olha (−1..1), piscada (0 aberto, 1 fechado), amassado (− estica, + achata) e pulo (0..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose { pub look: egui::Vec2, pub blink: f32, pub squash: f32, pub hop: f32 }

fn mix(a: Color32, b: Color32, t: f32) -> Color32 { let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8; Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b())) }

/// Contorno com 1 px de transição para transparente (bordas lisas): devolve os anéis de dentro e de fora.
pub fn feather(p: &egui::Painter, pts: &[Pos2]) -> (Vec<Pos2>, Vec<Pos2>) {
    let half = 0.55 / p.ctx().pixels_per_point();
    let n = pts.len();
    let area: f32 = (0..n).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % n]); a.x * b.y - b.x * a.y }).sum();
    let sg = if area >= 0.0 { 1.0 } else { -1.0 };
    let nor = |a: Pos2, b: Pos2| { let d = b - a; let l = d.length(); if l < 1e-4 { egui::Vec2::ZERO } else { vec2(d.y / l, -d.x / l) * sg } };
    let (mut i_, mut o_) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for i in 0..n {
        let v = nor(pts[(i + n - 1) % n], pts[i]) + nor(pts[i], pts[(i + 1) % n]);
        let l = v.length(); let v = if l < 1e-3 { egui::Vec2::ZERO } else { v / l };
        i_.push(pts[i] - v * half); o_.push(pts[i] + v * half);
    }
    (i_, o_)
}
fn skirt(mesh: &mut egui::Mesh, inner: &[Pos2], outer: &[Pos2], col: &impl Fn(Pos2) -> Color32) {
    let k = mesh.vertices.len() as u32; let n = inner.len() as u32;
    for i in 0..inner.len() { mesh.colored_vertex(inner[i], col(inner[i])); mesh.colored_vertex(outer[i], Color32::TRANSPARENT); }
    for i in 0..n { let (a, b) = (k + 2 * i, k + 2 * ((i + 1) % n)); mesh.add_triangle(a, a + 1, b); mesh.add_triangle(a + 1, b + 1, b); }
}
/// Forma cheia com degradê vertical e borda lisa.
pub fn blob(p: &egui::Painter, pts: &[Pos2], center: Pos2, col: impl Fn(Pos2) -> Color32) {
    let (inn, out) = feather(p, pts);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, col(center));
    for q in &inn { mesh.colored_vertex(*q, col(*q)); }
    let n = inn.len() as u32;
    for i in 0..n { mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n); }
    skirt(&mut mesh, &inn, &out, &col);
    p.add(Shape::mesh(mesh));
}

/// O desenho original usa um quadro de 680×440; aqui a base fica em y = 390 e o centro em x = 340.
const F: f32 = 0.0115;
fn dx(x: f32) -> f32 { (x - 340.0) * F }
fn dy(y: f32) -> f32 { 2.1 - (390.0 - y) * F }
/// Contorno do corpo, em unidades do personagem (para a linha de luz).
fn outline() -> Vec<(f32, f32)> {
    const C: [[f32; 8]; 7] = [[340., 80., 284., 80., 264., 20., 200., 20.], [200., 20., 126., 20., 80., 112., 80., 218.], [80., 218., 80., 322., 124., 390., 204., 390.], [204., 390., 295., 390., 385., 390., 476., 390.], [476., 390., 556., 390., 600., 322., 600., 218.], [600., 218., 600., 112., 554., 20., 480., 20.], [480., 20., 416., 20., 396., 80., 340., 80.]];
    C.iter().flat_map(|q| (0..9).map(move |i| { let t = i as f32 / 9.0; let u = 1.0 - t; let b = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t]; let e = |k: usize| (0..4).map(|j| b[j] * q[2 * j + k]).sum::<f32>(); (dx(e(0)), dy(e(1))) })).collect()
}

/// `size`: 1 → corpo de 30×21 px. `t`: segundos desde o início (para os movimentos).
pub fn draw(p: &egui::Painter, center: Pos2, size: f32, mood: Mood, st: Style, pose: Pose, t: f32, a: f32) {
    use std::f32::consts::TAU;
    let s = size * 5.0;
    let (w, h) = (6.0 * s, 4.2 * s);
    let mut c = center;
    let mut rot = 0.0f32;
    let mut sc = 1.0f32;
    match mood {
        Mood::Working => rot = (t * TAU / 2.2).sin() * 6f32.to_radians(),
        Mood::Music => { rot = (t * TAU / 1.2).sin() * 4f32.to_radians(); c.y -= (t * TAU / 0.6).sin().abs() * 0.18 * s; }
        Mood::Attention => { let k = (t % 2.1) / 0.5; if k < 1.0 { c.x += (k * TAU * 2.0).sin() * 1.2; } }
        Mood::Error => rot = (t * TAU / 0.8).sin() * 3f32.to_radians(),
        Mood::Sleep => sc = 1.0 + 0.02 * (t * TAU / 4.0).sin(),
        Mood::Listening => sc = 1.0 + 0.05 * (t * TAU / 1.1).sin().abs(),
        _ => {}
    }
    c.y -= pose.hop * 1.5 * s;
    // o corpo acompanha de leve o olhar
    c += egui::vec2(pose.look.x * 0.16 * s, pose.look.y * 0.08 * s);
    let (kx, ky) = ((1.0 + pose.squash * 0.55) * sc, (1.0 - pose.squash) * sc);
    let foot = c.y + h / 2.0;
    // do quadro do personagem (unidades de `s`, origem no centro) para a tela: amassa a partir do pé e depois gira
    let (sn, cs) = rot.sin_cos();
    let m = |x: f32, y: f32| -> Pos2 {
        let q = pos2(c.x + x * s * kx, foot + (y * s - h / 2.0) * ky);
        let d = q - c; pos2(c.x + d.x * cs - d.y * sn, c.y + d.x * sn + d.y * cs)
    };
    // corpo: a imagem com volume, deformada pelos mesmos cantos do personagem. A clara recebe a cor escolhida por cima
    let (hw, y0, y1) = (270.0 * F, dy(10.0), dy(400.0));
    let layer = |kind: Tex, col: Color32| {
        let mut mesh = egui::Mesh::with_texture(texture(p.ctx(), kind));
        for (x, y, u, v) in [(-hw, y0, 0.0, 0.0), (hw, y0, 1.0, 0.0), (hw, y1, 1.0, 1.0), (-hw, y1, 0.0, 1.0)] { mesh.vertices.push(egui::epaint::Vertex { pos: m(x, y), uv: pos2(u, v), color: fade(col, a) }); }
        mesh.add_triangle(0, 1, 2); mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    };
    match st.body { None => layer(Tex::Dark, Color32::WHITE), Some(c) => layer(Tex::Light, mix(hex(c), tint(mood), 0.12)) }
    if let Some(e) = st.ears { layer(Tex::Ears, hex(e)); }
    // pequeno e preto num fundo escuro: uma linha de luz em volta, para o corpo não sumir
    if st.dark() && size < 1.2 {
        let pts: Vec<Pos2> = outline().iter().map(|&(x, y)| m(x * 0.985, y * 0.985)).collect();
        p.add(Shape::closed_line(pts, Stroke::new(1.0_f32, fade(hex(0x9DB0FF), a * 0.42))));
    }
    let ink = fade(if st.dark() { hex(0xF4F1E8) } else { INK }, a);
    // ── olhos: duas formas lisas, no centro ──
    let small = size < 1.2; // na ilha fechada, um pouco maiores para dar para ver
    let gap = 92.0 * F;
    let (lx, ly) = (pose.look.x * 0.62, pose.look.y * 0.5);
    let ey = dy(216.0) + if mood == Mood::Eating { 0.62 } else { 0.0 };
    match mood {
        Mood::Done | Mood::Music | Mood::Sleep => {
            let k = if mood == Mood::Sleep { 1.0 } else { -1.0 };
            let (aw, ah, th) = (0.44, 0.35 * k, if small { 0.26 } else { 0.22 });
            for e in [-1.0f32, 1.0] {
                let (cx, cy) = (e * gap + lx * 0.5, ey + ly * 0.4 - ah * 0.5);
                let pts: Vec<Pos2> = (0..=14).map(|i| { let u = i as f32 / 7.0 - 1.0; m(cx + aw * u, cy + ah * (1.0 - u * u)) }).collect();
                for z in [pts[0], pts[14]] { p.circle_filled(z, th * s * 0.5, ink); }
                p.add(Shape::line(pts, Stroke::new(th * s, ink)));
            }
        }
        Mood::Error => {
            for e in [-1.0f32, 1.0] {
                let cc = m(e * gap, ey); let (rr, sa) = (0.36 * s, t * TAU / 1.2);
                p.add(Shape::line((0..=20).map(|i| { let an = sa + i as f32 / 20.0 * TAU * 0.75; pos2(cc.x + rr * an.cos(), cc.y + rr * an.sin()) }).collect(), Stroke::new((0.17 * s).max(1.1), ink)));
            }
        }
        _ => {
            let big = if small { 1.15 } else { 1.0 } * if mood == Mood::Attention { 1.14 } else { 1.0 };
            let (rx, ry) = match st.eyes { Eyes::Oval => (24.0 * F, 42.0 * F), Eyes::Round => (0.31, 0.31), Eyes::Big => (0.37, 0.60) };
            let (rx, ry) = (rx * big, ry * big);
            let shift = if matches!(mood, Mood::Working | Mood::Listening) { (t * TAU / 1.8).sin() * 0.24 } else { 0.0 };
            // fechando, o olho vira um traço um pouco mais largo
            let open = (1.0 - pose.blink).clamp(0.0, 1.0) * if mood == Mood::Calm { 0.45 } else { 1.0 };
            for e in [-1.0f32, 1.0] {
                let (cx, cy) = (e * gap + shift + lx, ey + ly);
                let (hw, hh) = (rx * (1.0 + 0.45 * (1.0 - open)), (ry * open).max(0.09));
                let v: Vec<Pos2> = (0..36).map(|i| { let an = i as f32 / 36.0 * TAU; m(cx + hw * an.cos(), cy + hh * an.sin()) }).collect();
                blob(p, &v, m(cx, cy), |_| ink);
            }
        }
    }
    if mood == Mood::Eating {
        const MY: f32 = -0.72;
        // boca aberta no alto e, quando ele está grande, a folha descendo para dentro
        let hh = 0.36 + 0.1 * (t * TAU / 0.9).sin().abs();
        let v: Vec<Pos2> = (0..36).map(|i| { let an = i as f32 / 36.0 * TAU; m(0.98 * an.cos(), MY + hh * an.sin()) }).collect();
        blob(p, &v, m(0.0, MY), |_| fade(INK, a));
        if st.dark() { p.add(Shape::closed_line(v, Stroke::new((0.12 * s).max(1.0), fade(hex(0x7C8CD6), a)))); }
        if size >= 1.2 {
            let k = (t / 1.5).fract(); let y = -3.4 + 3.2 * k * k;
            let lip = m(0.0, MY + hh * 0.35).y;
            let pc = p.with_clip_rect(p.clip_rect().with_max_y(lip));
            let sheet = Rect::from_min_max(m(-0.62, y), m(0.62, y + 1.6));
            pc.rect_filled(sheet, CornerRadius::same((0.16 * s) as u8), fade(hex(0x9DB4FF), a * (k * 6.0).min(1.0)));
            for l in 0..3 { let ly = sheet.top() + (0.4 + l as f32 * 0.34) * s; pc.line_segment([pos2(sheet.left() + 0.25 * s, ly), pos2(sheet.right() - if l == 2 { 0.55 } else { 0.25 } * s, ly)], Stroke::new(0.12 * s, fade(hex(0x4A5BA8), a))); }
        }
    }
    if mood == Mood::Sleep && size >= 0.9 {
        let k = (t % 2.4) / 2.4;
        let op = if k < 0.5 { k * 2.0 } else { (1.0 - k) * 2.0 };
        p.text(pos2(c.x + w / 2.0 + 0.6 * s, c.y - h / 2.0 + (0.0 - 1.6 * k) * s), egui::Align2::CENTER_CENTER, "z",
            egui::FontId::new(2.0 * s, egui::FontFamily::Name("bold".into())), fade(Color32::from_rgb(199, 210, 254), a * op));
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tex { Dark, Light, Ears }
/// As imagens do corpo na placa de vídeo (carregadas uma vez). Com versões reduzidas, para ficarem lisas também na ilha fechada.
fn texture(ctx: &egui::Context, kind: Tex) -> egui::TextureId {
    let id = egui::Id::new(("corpo", kind));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return t.id(); }
    let png: &[u8] = match kind { Tex::Dark => include_bytes!("../assets/corpo-preto.png"), Tex::Light => include_bytes!("../assets/corpo-claro.png"), Tex::Ears => include_bytes!("../assets/corpo-orelhas.png") };
    let img = image::load_from_memory(png).map(|i| i.to_rgba8()).unwrap_or_default();
    let ci = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img);
    let o = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
    let t = ctx.load_texture("corpo", ci, o); let tid = t.id();
    ctx.data_mut(|d| d.insert_temp(id, t));
    tid
}

/// Pede quadros enquanto o mascote anima (para não repintar à toa quando ele está parado).
pub fn animates(m: Mood) -> bool { matches!(m, Mood::Working | Mood::Attention | Mood::Error | Mood::Listening | Mood::Eating | Mood::Sleep | Mood::Music) }

fn quad(a: Pos2, c: Pos2, b: Pos2, n: usize) -> Vec<Pos2> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; let u = 1.0 - t; pos2(u * u * a.x + 2.0 * u * t * c.x + t * t * b.x, u * u * a.y + 2.0 * u * t * c.y + t * t * b.y) }).collect()
}

#[cfg(test)]
mod t {
    use super::*;
    #[test] fn cor_propria() {
        assert_eq!(Style::from_ids("#7c5cff", "classico").body, Some(0x7C5CFF)); assert_eq!(Style::from_ids("#zz", "x"), Style::from_ids("auto", "classico"));
        let k = |a: &str, b: &str| known(a, b); let t = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(k("lilas", "brilho"), t("roxo", "classico")); assert_eq!(k("azul", "grande"), t("auto", "grande")); assert_eq!(k("#12ab9F", "redondo"), t("#12ab9F", "redondo")); assert_eq!(k("#zz", ""), t("auto", "classico")); assert_eq!(k("menta", "classico"), t("menta", "classico"));
        assert_eq!(Style::from_ids("auto", "").ears, Some(0x2F94FF)); assert_eq!(Style::from_ids("roxo", "").ears, Some(0x8A68FF)); assert_eq!(Style::from_ids("preto", "").ears, None); assert_eq!(Style::from_ids("lilas", "quadrado"), Style::from_ids("auto", "classico"));
        assert!(Style::from_ids("auto", "").dark()); assert!(!Style::from_ids("branco", "").dark()); assert!(Style::from_ids("#201040", "").dark());
        for (h, t) in [(0.1, 0.2), (0.6, 0.5), (0.8, 0.9)] { let (h2, t2) = to_hue_tone(hue_tone(h, t)); assert!((h - h2).abs() < 0.02 && (t - t2).abs() < 0.02, "{h} {t} → {h2} {t2}"); }
    }
}
