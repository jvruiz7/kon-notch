//! O mascote do Kon: uma bolinha preta com contorno de luz e olhos simples. Expressão e movimento.
//! O corpo é uma imagem com volume (assets/corpo-*.png); olhos e boca são desenhados por cima.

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
pub enum Eyes { Round, Square, Big }
pub const EYES: [(Eyes, &str, &str); 3] = [(Eyes::Round, "classico", "Redondos"), (Eyes::Square, "quadrado", "Quadrados"), (Eyes::Big, "grande", "Grandes")];
/// "auto" é o preto natural do Kon.
pub const COLORS: [(&str, &str, u32); 8] = [("auto", "Preto", 0x0D0E14), ("branco", "Branco", 0xFFFFFF), ("laranja", "Laranja", 0xFF9A4D), ("amarelo", "Amarelo", 0xFFD35C), ("menta", "Menta", 0x8FE3C0), ("azul", "Azul", 0x8CC8FF), ("lilas", "Lilás", 0xC3B1FF), ("rosa", "Rosa", 0xFFB0CF)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style { pub color: Option<u32>, pub eyes: Eyes }
impl Style {
    pub fn from_ids(color: &str, eyes: &str) -> Style {
        let own = color.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
        Style { color: own.or_else(|| COLORS.iter().find(|c| c.0 == color && c.0 != "auto").map(|c| c.2)), eyes: EYES.iter().find(|e| e.1 == eyes).map_or(Eyes::Round, |e| e.0) }
    }
}

impl Style {
    /// Corpo escuro: pede olhos claros e contorno de luz.
    pub fn dark(&self) -> bool { self.color.is_none_or(|c| { let c = hex(c); 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * (c.b() as f32) < 84.0 }) }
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

/// `size`: 1 → corpo de 26×21 px. `t`: segundos desde o início (para os movimentos).
pub fn draw(p: &egui::Painter, center: Pos2, size: f32, mood: Mood, st: Style, pose: Pose, t: f32, a: f32) {
    use std::f32::consts::TAU;
    let s = size * 5.0;
    let (w, h) = (5.2 * s, 4.2 * s);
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
    let (hw, y0, y1) = (2.32f32, -2.35f32, 2.14f32);
    let col = st.color.map_or(Color32::WHITE, |c| mix(hex(c), tint(mood), 0.12));
    {
        let mut mesh = egui::Mesh::with_texture(body(p.ctx(), st.color.is_none()));
        for (x, y, u, v) in [(-hw, y0, 0.0, 0.0), (hw, y0, 1.0, 0.0), (hw, y1, 1.0, 1.0), (-hw, y1, 0.0, 1.0)] { mesh.vertices.push(egui::epaint::Vertex { pos: m(x, y), uv: pos2(u, v), color: fade(col, a) }); }
        mesh.add_triangle(0, 1, 2); mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    }
    // pequeno e preto num fundo escuro: uma linha de luz em volta, mais forte em cima, para o corpo não sumir
    if st.dark() && size < 1.2 {
        let (rx, ry, cy) = (hw - 0.12, (y1 - y0) / 2.0 - 0.12, (y0 + y1) / 2.0);
        for (from, to, al) in [(0.0f32, 1.0f32, 0.42f32), (0.53, 0.97, 0.55)] {
            let pts: Vec<Pos2> = (0..=40).map(|i| { let an = (from + (to - from) * i as f32 / 40.0) * TAU; m(rx * an.cos(), cy + ry * an.sin()) }).collect();
            p.add(Shape::line(pts, Stroke::new(1.1, fade(hex(0x9DB0FF), a * al))));
        }
    }
    let ink = fade(if st.dark() { hex(0xF7F8FC) } else { INK }, a);
    // ── olhos: duas formas lisas, no centro ──
    let small = size < 1.2; // na ilha fechada, um pouco maiores para dar para ver
    let gap = if small { 0.72 } else { 0.66 };
    let (lx, ly) = (pose.look.x * 0.62, pose.look.y * 0.5);
    let ey = -0.14 + if mood == Mood::Eating { 0.75 } else { 0.0 };
    match mood {
        Mood::Done | Mood::Music | Mood::Sleep => {
            let k = if mood == Mood::Sleep { 1.0 } else { -1.0 };
            let (aw, ah, th) = (0.36, 0.30 * k, if small { 0.21 } else { 0.17 });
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
            let r0 = match st.eyes { Eyes::Round => 0.27, Eyes::Square => 0.25, Eyes::Big => 0.36 } * if small { 1.22 } else { 1.0 } * if mood == Mood::Attention { 1.18 } else { 1.0 };
            let shift = if matches!(mood, Mood::Working | Mood::Listening) { (t * TAU / 1.8).sin() * 0.24 } else { 0.0 };
            // fechando, o olho vira um traço um pouco mais largo
            let open = (1.0 - pose.blink).clamp(0.0, 1.0) * if mood == Mood::Calm { 0.45 } else { 1.0 };
            for e in [-1.0f32, 1.0] {
                let (cx, cy) = (e * gap + shift + lx, ey + ly);
                let (hw, hh) = (r0 * (1.0 + 0.22 * (1.0 - open)), (r0 * open).max(0.09));
                let r = if st.eyes == Eyes::Square { hw.min(hh) * 0.62 } else { hw.min(hh) };
                let mut v = vec![];
                for (x, y, st) in [(cx + hw - r, cy + hh - r, 0.0f32), (cx - hw + r, cy + hh - r, 90.0), (cx - hw + r, cy - hh + r, 180.0), (cx + hw - r, cy - hh + r, 270.0)] { for i in 0..=8 { let an = (st + i as f32 * 11.25).to_radians(); v.push(m(x + r * an.cos(), y + r * an.sin())); } }
                blob(p, &v, m(cx, cy), |_| ink);
            }
        }
    }
    if mood == Mood::Eating {
        // boca aberta no alto e, quando ele está grande, a folha descendo para dentro
        let hh = 0.36 + 0.1 * (t * TAU / 0.9).sin().abs();
        let v: Vec<Pos2> = (0..36).map(|i| { let an = i as f32 / 36.0 * TAU; m(1.15 * an.cos(), -1.30 + hh * an.sin()) }).collect();
        blob(p, &v, m(0.0, -1.30), |_| fade(INK, a));
        if st.dark() { p.add(Shape::closed_line(v, Stroke::new((0.12 * s).max(1.0), fade(hex(0x7C8CD6), a)))); }
        if size >= 1.2 {
            let k = (t / 1.5).fract(); let y = -3.4 + 2.6 * k * k;
            let lip = m(0.0, -1.30 + hh * 0.35).y;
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
/// A imagem do corpo na placa de vídeo (carregada uma vez). Com versões reduzidas, para ficar lisa também na ilha fechada.
fn body(ctx: &egui::Context, dark: bool) -> egui::TextureId {
    let id = egui::Id::new(("corpo", dark));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) { return t.id(); }
    let png: &[u8] = if dark { include_bytes!("../assets/corpo-preto.png") } else { include_bytes!("../assets/corpo-claro.png") };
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
        assert_eq!(Style::from_ids("#7c5cff", "classico").color, Some(0x7C5CFF)); assert_eq!(Style::from_ids("#zz", "x").color, None);
        assert!(Style::from_ids("auto", "").dark()); assert!(!Style::from_ids("branco", "").dark()); assert!(Style::from_ids("#201040", "").dark());
        for (h, t) in [(0.1, 0.2), (0.6, 0.5), (0.8, 0.9)] { let (h2, t2) = to_hue_tone(hue_tone(h, t)); assert!((h - h2).abs() < 0.02 && (t - t2).abs() < 0.02, "{h} {t} → {h2} {t2}"); }
    }
}
