//! O mascote do Kon (o "tofu"), igual ao KonMascot.tsx do Kon atual: expressão, tom, selo, movimento e roupas.

use eframe::egui::{self, pos2, vec2, Color32, CornerRadius, Pos2, Rect, Shape, Stroke};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood { Idle, Working, Attention, Done, Error, Eating, Music, Calm, Sleep, Listening }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outfit { None, Helmet, Headphones, Sunglasses, Santa, Cap, Bow, Scarf, Crown }

impl Outfit {
    pub const ALL: [(Outfit, &'static str, &'static str, &'static str); 8] = [
        (Outfit::Helmet, "helmet", "Capacete de obra", "Claude trabalhando"), (Outfit::Headphones, "headphones", "Fone de ouvido", "tocando música"),
        (Outfit::Sunglasses, "sunglasses", "Óculos escuros", "modo foco"), (Outfit::Santa, "santa", "Gorro de Natal", "em dezembro"),
        (Outfit::Cap, "cap", "Boné", "dia a dia"), (Outfit::Bow, "bow", "Laço", "fofura"), (Outfit::Scarf, "scarf", "Cachecol", "dias frios"),
        (Outfit::Crown, "crown", "Coroa", "tarefas do dia 100%"),
    ];
    pub fn from_id(id: &str) -> Outfit { Self::ALL.iter().find(|o| o.1 == id).map_or(Outfit::None, |o| o.0) }
}

fn hex(h: u32) -> Color32 { Color32::from_rgb((h >> 16) as u8, (h >> 8) as u8, h as u8) }
fn fade(c: Color32, a: f32) -> Color32 { c.gamma_multiply(a.clamp(0.0, 1.0)) }
const INK: Color32 = Color32::from_rgb(17, 17, 17);

fn tint(m: Mood) -> Color32 {
    match m { Mood::Attention => hex(0xFFF1DC), Mood::Done => hex(0xE3F7EE), Mood::Music => hex(0xFFEAF3), Mood::Calm => hex(0xF1EEFF), Mood::Sleep => hex(0xEEF0F6), Mood::Listening => hex(0xFFECEC), _ => Color32::WHITE }
}

/* ───────── personagem, cor e olhos (Ajustes → Mascote) ───────── */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body { Drop, Tofu }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eyes { Classic, Shiny, Big }
pub const BODIES: [(Body, &str, &str); 2] = [(Body::Tofu, "tofu", "Tofu"), (Body::Drop, "gota", "Gota")];
pub const EYES: [(Eyes, &str, &str); 3] = [(Eyes::Classic, "classico", "Clássico"), (Eyes::Shiny, "brilho", "Brilhante"), (Eyes::Big, "grande", "Curioso")];
/// "auto" usa a cor natural de cada personagem.
pub const COLORS: [(&str, &str, u32); 8] = [("auto", "Natural", 0), ("branco", "Branco", 0xFFFFFF), ("laranja", "Laranja", 0xFF9A4D), ("amarelo", "Amarelo", 0xFFD35C), ("menta", "Menta", 0x8FE3C0), ("azul", "Azul", 0x8CC8FF), ("lilas", "Lilás", 0xC3B1FF), ("rosa", "Rosa", 0xFFB0CF)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Style { pub body: Body, pub color: Option<u32>, pub eyes: Eyes, pub accent: [u32; 4] }
impl Style {
    pub fn from_ids(body: &str, color: &str, eyes: &str) -> Style {
        Style { body: BODIES.iter().find(|b| b.1 == body).map_or(Body::Tofu, |b| b.0), color: COLORS.iter().find(|c| c.0 == color && c.0 != "auto").map(|c| c.2), eyes: EYES.iter().find(|e| e.1 == eyes).map_or(Eyes::Classic, |e| e.0), accent: [0x06b6d4, 0x2563eb, 0x4f46e5, 0x9333ea] }
    }
    fn rgb(&self) -> Color32 { hex(self.color.unwrap_or(match self.body { Body::Drop => self.accent[1], Body::Tofu => 0xFFFFFF })) }
}

/// Postura do momento: para onde olha (−1..1), piscada (0 aberto, 1 fechado), amassado (− estica, + achata) e pulo (0..1).
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose { pub look: egui::Vec2, pub blink: f32, pub squash: f32, pub hop: f32 }

fn mix(a: Color32, b: Color32, t: f32) -> Color32 { let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8; Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b())) }

/// Contorno com 1 px de transição para transparente (bordas lisas): devolve os anéis de dentro e de fora.
fn feather(p: &egui::Painter, pts: &[Pos2]) -> (Vec<Pos2>, Vec<Pos2>) {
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
fn blob(p: &egui::Painter, pts: &[Pos2], center: Pos2, col: impl Fn(Pos2) -> Color32) {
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
pub fn draw(p: &egui::Painter, center: Pos2, size: f32, mood: Mood, outfit: Outfit, st: Style, pose: Pose, t: f32, a: f32) {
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
    let base = { let b = st.rgb(); let tn = tint(mood); if b == Color32::WHITE { tn } else { mix(b, tn, 0.12) } };
    let (top, bot) = (mix(base, Color32::WHITE, 0.18), mix(base, Color32::BLACK, 0.12));
    let shade = |q: Pos2| fade(mix(top, bot, ((q.y - (foot - h * ky)) / (h * ky)).clamp(0.0, 1.0).powf(1.6)), a);
    let rr = |hw: f32, y0: f32, y1: f32, r: f32| -> Vec<Pos2> {
        let mut v = vec![];
        for (cx, cy, st) in [(hw - r, y1 - r, 0.0f32), (-hw + r, y1 - r, 90.0), (-hw + r, y0 + r, 180.0), (hw - r, y0 + r, 270.0)] { for i in 0..=10 { let an = (st + i as f32 * 9.0).to_radians(); v.push(m(cx + r * an.cos(), cy + r * an.sin())); } }
        v
    };
    let ink = fade(if st.body == Body::Drop { Color32::WHITE } else { INK }, a);
    match st.body {
        Body::Drop => {
            // gota de luz: contorno que ondula devagar, com as cores do destaque
            let (g0, g1, g2) = match st.color { Some(k) => (mix(hex(k), Color32::WHITE, 0.45), hex(k), mix(hex(k), Color32::BLACK, 0.38)), None => (mix(hex(st.accent[0]), Color32::WHITE, 0.25), hex(st.accent[1]), hex(st.accent[3])) };
            let amp = if matches!(mood, Mood::Working | Mood::Music | Mood::Listening) { 1.9 } else { 1.0 };
            let v: Vec<Pos2> = (0..72).map(|i| {
                let an = i as f32 / 72.0 * TAU;
                let k = 1.0 + amp * (0.022 * (3.0 * an + t * 1.5).sin() + 0.018 * (2.0 * an - t * 1.1).sin());
                let (sn, cs) = an.sin_cos();
                m(2.42 * k * cs * (1.0 + 0.07 * sn), 2.16 * k * sn)
            }).collect();
            if size >= 1.2 { for k in 0..10 { let f = 1.05 + k as f32 * 0.05; let v: Vec<Pos2> = v.iter().map(|q| c + (*q - c) * f).collect(); blob(p, &v, c, |_| fade(g1, a * 0.035)); } }
            let tone = |q: Pos2| { let d = (((q.x - c.x) / (2.4 * s) + (q.y - c.y) / (2.1 * s)) * 0.36 + 0.5).clamp(0.0, 1.0); fade(if d < 0.5 { mix(g0, g1, d * 2.0) } else { mix(g1, g2, d * 2.0 - 1.0) }, a) };
            blob(p, &v, c, tone);
            // luz do alto e reflexo na borda de baixo
            let hl: Vec<Pos2> = (0..28).map(|i| { let an = i as f32 / 28.0 * TAU; m(-0.55 + 1.15 * an.cos(), -1.5 + 0.33 * an.sin()) }).collect();
            blob(p, &hl, m(-0.55, -1.5), |_| fade(Color32::from_white_alpha(if size > 1.2 { 62 } else { 40 }), a));
        }
        Body::Tofu => blob(p, &rr(2.6, -2.1, 2.1, 1.55), c, shade),
    }
    // brilho de vidro no alto (só aparece quando ele está grande)
    if size >= 1.6 { let v: Vec<Pos2> = (0..20).map(|i| { let an = i as f32 / 20.0 * TAU; m(-1.35 + 0.55 * an.cos(), -1.45 + 0.2 * an.sin()) }).collect(); if st.body == Body::Tofu { blob(p, &v, m(-1.35, -1.45), |_| fade(Color32::from_white_alpha(130), a)); } }
    // ── olhos ──
    let e = 1.25 / 5.0; // unidades do desenho original dos olhos
    let gap = 5.2 * e * match st.eyes { Eyes::Big => 0.72, _ => 1.0 };
    let (lx, ly) = (pose.look.x * 0.62, pose.look.y * 0.5);
    let ey = match st.body { Body::Drop => -0.12, Body::Tofu => 0.0 };
    match mood {
        Mood::Done | Mood::Music | Mood::Eating | Mood::Sleep => {
            let down = mood == Mood::Sleep;
            let (aw, ah) = (4.6 * e, 3.0 * e);
            for k in [-1.0f32, 1.0] {
                let cx = k * (gap / 2.0 + aw / 2.0) + lx * 0.5;
                let y0 = ey - ah / 2.0 + ly * 0.4 + if mood == Mood::Eating { 0.55 } else { 0.0 };
                let (p0, ct, p1) = if down { ((1.0, 1.0), (4.5, 6.0), (8.0, 1.0)) } else { ((1.0, 5.0), (4.5, 0.0), (8.0, 5.0)) };
                let q = |(x, y): (f32, f32)| m(cx - aw / 2.0 + x / 9.0 * aw, y0 + y / 6.0 * ah);
                p.add(Shape::line(quad(q(p0), q(ct), q(p1), 12), Stroke::new(1.9 / 9.0 * aw * s, ink)));
                for z in [q(p0), q(p1)] { p.circle_filled(z, 0.95 / 9.0 * aw * s, ink); }
            }
        }
        Mood::Error => {
            let d = 4.4 * e;
            for k in [-1.0f32, 1.0] {
                let cc = m(k * (gap / 2.0 + d / 2.0), ey);
                let r = d / 2.0 * 0.82 * s; let sa = t * TAU / 1.2;
                p.add(Shape::line((0..=20).map(|i| { let an = sa + i as f32 / 20.0 * TAU * 0.75; pos2(cc.x + r * an.cos(), cc.y + r * an.sin()) }).collect(), Stroke::new((0.75 * s).max(1.2) * 0.9, ink)));
            }
            cheeks(p, &m, s, a);
        }
        _ if st.body == Body::Drop => {
            // olhos redondos com pupila: é ela que corre atrás do mouse
            let k = match st.eyes { Eyes::Classic => 1.0, Eyes::Shiny => 1.12, Eyes::Big => 1.28 };
            let r0 = 0.74 * k * if mood == Mood::Attention { 1.12 } else { 1.0 };
            let open = (1.0 - pose.blink).clamp(0.07, 1.0) * if mood == Mood::Calm { 0.55 } else { 1.0 };
            let shift = if matches!(mood, Mood::Working | Mood::Listening) { (t * TAU / 1.8).sin() * 0.24 } else { 0.0 };
            let oval = |cx: f32, cy: f32, rx: f32, ry: f32| -> Vec<Pos2> { (0..30).map(|i| { let an = i as f32 / 30.0 * TAU; m(cx + rx * an.cos(), cy + ry * an.sin()) }).collect() };
            for z in [-1.0f32, 1.0] {
                let (cx, cy) = (z * (0.98 + 0.12 * (k - 1.0)) + pose.look.x * 0.34, ey + pose.look.y * 0.26);
                blob(p, &oval(cx, cy, r0, r0 * open), m(cx, cy), |_| fade(Color32::WHITE, a));
                let pr = r0 * match st.eyes { Eyes::Classic => 0.58, Eyes::Shiny => 0.66, Eyes::Big => 0.62 };
                let room = r0 - pr;
                let (px, py) = (cx + (pose.look.x * room * 0.95 + shift * room), cy + pose.look.y * room * 0.8 * open);
                if open > 0.2 {
                    blob(p, &oval(px, py, pr, pr.min(r0 * open * 0.96)), m(px, py), |_| fade(hex(0x14142B), a));
                    if size > 0.7 && open > 0.5 { p.circle_filled(m(px - pr * 0.32, py - pr * 0.36), pr * 0.3 * s, fade(Color32::WHITE, a)); }
                    if st.eyes != Eyes::Classic && size > 1.2 && open > 0.6 { p.circle_filled(m(px + pr * 0.34, py + pr * 0.36), pr * 0.14 * s, fade(Color32::from_white_alpha(190), a)); }
                }
            }
        }
        _ => {
            let (mut ew, mut eh) = (if mood == Mood::Attention { 3.1 } else { 2.8 } * e, match mood { Mood::Calm => 1.6, Mood::Attention => 3.8, _ => 3.3 } * e);
            if st.eyes != Eyes::Classic { let k = if st.eyes == Eyes::Big { 1.75 } else { 1.35 }; ew *= k; eh = if mood == Mood::Calm { eh * 1.2 } else { ew.max(eh * k * 0.9) }; }
            let shift = if matches!(mood, Mood::Working | Mood::Listening) { (t * TAU / 1.8).sin() * 0.9 * e } else { 0.0 };
            let open = (1.0 - pose.blink).clamp(0.08, 1.0);
            for k in [-1.0f32, 1.0] {
                let (cx, cy) = (k * (gap / 2.0 + ew / 2.0) + shift + lx, ey + ly);
                let (hw, hh) = (ew / 2.0, (eh * open).max(0.12) / 2.0);
                let r = hw.min(hh);
                let mut v = vec![];
                for (x, y, st) in [(cx + hw - r, cy + hh - r, 0.0f32), (cx - hw + r, cy + hh - r, 90.0), (cx - hw + r, cy - hh + r, 180.0), (cx + hw - r, cy - hh + r, 270.0)] { for i in 0..=6 { let an = (st + i as f32 * 15.0).to_radians(); v.push(m(x + r * an.cos(), y + r * an.sin())); } }
                blob(p, &v, m(cx, cy), |_| ink);
                // reflexo que fica parado enquanto o olho anda: dá profundidade
                if st.eyes != Eyes::Classic && open > 0.55 { p.circle_filled(m(cx - hw * 0.28 - lx * 0.15, cy - hh * 0.38), ew * 0.17 * s, fade(Color32::WHITE, a)); if size > 1.3 { p.circle_filled(m(cx + hw * 0.32, cy + hh * 0.4), ew * 0.08 * s, fade(Color32::from_white_alpha(170), a)); } }
            }
            if st.eyes == Eyes::Big { cheeks(p, &m, s, a * 0.8); }
        }
    }
    if mood == Mood::Eating {
        // boca aberta em cima, pronta para engolir o arquivo
        let hh = 0.3 + 0.2 * (t * TAU / 0.9).sin().abs();
        let v: Vec<Pos2> = (0..32).map(|i| { let an = i as f32 / 32.0 * TAU; m(1.6 * an.cos(), -1.2 + hh * an.sin()) }).collect();
        blob(p, &v, m(0.0, -1.2), |_| fade(INK, a));
    }
    let wear = if size >= 0.6 && mood != Mood::Eating { outfit } else { Outfit::None };
    if wear != Outfit::None { draw_outfit(p, pos2(c.x - w / 2.0, foot - h * ky), s, wear, a); }
    if mood == Mood::Sleep && size >= 0.9 {
        let k = (t % 2.4) / 2.4;
        let op = if k < 0.5 { k * 2.0 } else { (1.0 - k) * 2.0 };
        p.text(pos2(c.x + w / 2.0 + 0.6 * s, c.y - h / 2.0 + (0.0 - 1.6 * k) * s), egui::Align2::CENTER_CENTER, "z",
            egui::FontId::new(2.0 * s, egui::FontFamily::Name("bold".into())), fade(Color32::from_rgb(199, 210, 254), a * op));
    }
    badge(p, pos2(c.x - w / 2.0, c.y - h / 2.0), size.min(1.6) * 1.25, mood, t, a);
}
fn cheeks(p: &egui::Painter, m: &impl Fn(f32, f32) -> Pos2, s: f32, a: f32) {
    for k in [-1.0f32, 1.0] { let v: Vec<Pos2> = (0..18).map(|i| { let an = i as f32 / 18.0 * std::f32::consts::TAU; m(k * 1.75 + 0.42 * an.cos(), 0.85 + 0.22 * an.sin()) }).collect(); blob(p, &v, m(k * 1.75, 0.85), |_| fade(hex(0xF7AFC6), a * 0.85)); }
    let _ = s;
}

/// Pede quadros enquanto o mascote anima (para não repintar à toa quando ele está parado).
pub fn animates(m: Mood) -> bool { matches!(m, Mood::Working | Mood::Attention | Mood::Error | Mood::Listening | Mood::Eating | Mood::Sleep | Mood::Music) }

fn badge(p: &egui::Painter, tl: Pos2, es: f32, mood: Mood, t: f32, a: f32) {
    let (bg, fg, glyph) = match mood {
        Mood::Working => (hex(0x378ADD), Color32::WHITE, "dots"), Mood::Attention => (hex(0xEF9F27), hex(0x412402), "!"),
        Mood::Done => (hex(0x1D9E75), Color32::WHITE, "check"), Mood::Error => (hex(0x7F77DD), Color32::WHITE, "x"),
        Mood::Music => (hex(0xD4537E), Color32::WHITE, "note"), Mood::Listening => (hex(0xE24B4A), Color32::WHITE, "rec"),
        _ => return,
    };
    if es / 1.25 < 0.9 { return; }
    let d = 7.0 * es;
    let c = pos2(tl.x - 2.2 * es + d / 2.0, tl.y - 2.2 * es + d / 2.0);
    let bw = (0.9 * es).max(1.5);
    p.circle_filled(c, d / 2.0, fade(Color32::BLACK, a));
    p.circle_filled(c, d / 2.0 - bw, fade(bg, a));
    let fg = fade(fg, a);
    match glyph {
        "dots" => { let op = 0.35 + 0.65 * (t * std::f32::consts::TAU).sin().abs(); for k in [-1.0f32, 0.0, 1.0] { p.circle_filled(pos2(c.x + k * 1.2 * es, c.y), 0.42 * es, fade(fg, op)); } }
        "check" => { let u = 4.0 * es / 10.0; let o = pos2(c.x - 2.0 * es, c.y - 2.0 * es); p.add(Shape::line(vec![pos2(o.x + 2.0 * u, o.y + 5.2 * u), pos2(o.x + 4.2 * u, o.y + 7.4 * u), pos2(o.x + 8.0 * u, o.y + 3.0 * u)], Stroke::new(2.0 * u, fg))); }
        "x" => { let u = 3.6 * es / 10.0; let o = pos2(c.x - 1.8 * es, c.y - 1.8 * es); p.line_segment([pos2(o.x + 2.5 * u, o.y + 2.5 * u), pos2(o.x + 7.5 * u, o.y + 7.5 * u)], Stroke::new(2.0 * u, fg)); p.line_segment([pos2(o.x + 7.5 * u, o.y + 2.5 * u), pos2(o.x + 2.5 * u, o.y + 7.5 * u)], Stroke::new(2.0 * u, fg)); }
        "note" => { p.text(c, egui::Align2::CENTER_CENTER, "♪", egui::FontId::new(4.4 * es, egui::FontFamily::Name("bold".into())), fg); }
        "rec" => { let op = 0.3 + 0.7 * (t * std::f32::consts::TAU / 0.9).cos().abs(); p.circle_filled(c, 1.3 * es, fade(Color32::WHITE, op * a)); }
        g => { p.text(c, egui::Align2::CENTER_CENTER, g, egui::FontId::new(4.4 * es, egui::FontFamily::Name("bold".into())), fg); }
    }
}

fn quad(a: Pos2, c: Pos2, b: Pos2, n: usize) -> Vec<Pos2> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; let u = 1.0 - t; pos2(u * u * a.x + 2.0 * u * t * c.x + t * t * b.x, u * u * a.y + 2.0 * u * t * c.y + t * t * b.y) }).collect()
}

/// Polígono simples (côncavo ou não) preenchido por "ear clipping".
fn fill_poly(p: &egui::Painter, pts: &[Pos2], col: Color32) {
    let n = pts.len();
    if n < 3 { return; }
    let area: f32 = (0..n).map(|i| { let (a, b) = (pts[i], pts[(i + 1) % n]); a.x * b.y - b.x * a.y }).sum();
    let mut idx: Vec<usize> = (0..n).collect();
    if area < 0.0 { idx.reverse(); }
    let mut mesh = egui::Mesh::default();
    for q in pts { mesh.colored_vertex(*q, col); }
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
    let inside = |p: Pos2, a: Pos2, b: Pos2, c: Pos2| cross(a, b, p) > 0.0 && cross(b, c, p) > 0.0 && cross(c, a, p) > 0.0;
    let mut guard = 0;
    while idx.len() > 3 && guard < 500 {
        guard += 1;
        let m = idx.len();
        let mut cut = false;
        for i in 0..m {
            let (ia, ib, ic) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
            if cross(a, b, c) <= 0.0 { continue; }
            if idx.iter().any(|&j| j != ia && j != ib && j != ic && inside(pts[j], a, b, c)) { continue; }
            mesh.add_triangle(ia as u32, ib as u32, ic as u32);
            idx.remove(i);
            cut = true;
            break;
        }
        if !cut { break; }
    }
    if idx.len() == 3 { mesh.add_triangle(idx[0] as u32, idx[1] as u32, idx[2] as u32); }
    let (_, out) = feather(p, pts);
    skirt(&mut mesh, pts, &out, &|_| col);
    p.add(Shape::mesh(mesh));
}

/// Roupas desenhadas no mesmo quadro 80×64 do original (corpo do tofu em x 14–66, y 16–58).
fn draw_outfit(p: &egui::Painter, body_tl: Pos2, s: f32, o: Outfit, a: f32) {
    let u = s / 10.0;
    let o0 = pos2(body_tl.x - 14.0 * u, body_tl.y - 16.0 * u);
    let m = |x: f32, y: f32| pos2(o0.x + x * u, o0.y + y * u);
    let rr = |x: f32, y: f32, w: f32, h: f32, r: f32, c: u32| p.rect_filled(Rect::from_min_size(m(x, y), vec2(w * u, h * u)), CornerRadius::same((r * u) as u8), fade(hex(c), a));
    let circle = |x: f32, y: f32, r: f32, c: u32| p.circle_filled(m(x, y), r * u, fade(hex(c), a));
    let dome = |x0: f32, y0: f32, cx: f32, cy: f32, x1: f32, y1: f32, c: u32| { let pts = quad(m(x0, y0), m(cx, cy), m(x1, y1), 16); fill_poly(p, &pts, fade(hex(c), a)); };
    match o {
        Outfit::Helmet => { dome(12.0, 22.0, 40.0, -4.0, 68.0, 22.0, 0xF5B82E); rr(8.0, 20.0, 64.0, 6.0, 3.0, 0xE0A11B); rr(37.0, 4.0, 6.0, 16.0, 3.0, 0xE0A11B); }
        Outfit::Headphones => {
            let mut pts = quad(m(14.0, 32.0), m(14.0, 6.0), m(40.0, 6.0), 12);
            pts.extend(quad(m(40.0, 6.0), m(66.0, 6.0), m(66.0, 32.0), 12));
            p.add(Shape::line(pts, Stroke::new(4.0 * u, fade(hex(0x333333), a))));
            rr(7.0, 28.0, 11.0, 16.0, 5.0, 0xE8508F); rr(62.0, 28.0, 11.0, 16.0, 5.0, 0xE8508F);
        }
        Outfit::Sunglasses => { rr(22.0, 31.0, 16.0, 10.0, 4.0, 0x111111); rr(42.0, 31.0, 16.0, 10.0, 4.0, 0x111111); rr(37.0, 34.0, 6.0, 2.5, 0.0, 0x111111); rr(25.0, 33.0, 5.0, 2.0, 1.0, 0x555555); }
        Outfit::Santa => {
            let mut pts = quad(m(16.0, 20.0), m(34.0, -6.0), m(62.0, 12.0), 16); pts.push(m(66.0, 20.0));
            fill_poly(p, &pts, fade(hex(0xD9363E), a));
            rr(12.0, 17.0, 58.0, 7.0, 3.5, 0xFFFFFF); circle(64.0, 10.0, 5.0, 0xFFFFFF);
        }
        Outfit::Cap => { dome(16.0, 22.0, 40.0, 2.0, 64.0, 22.0, 0x3A6FD8); rr(40.0, 18.0, 34.0, 6.0, 3.0, 0x2B57B0); circle(40.0, 9.0, 2.5, 0x2B57B0); }
        Outfit::Bow => {
            fill_poly(p, &[m(40.0, 16.0), m(26.0, 8.0), m(26.0, 24.0)], fade(hex(0xF06AA8), a));
            fill_poly(p, &[m(40.0, 16.0), m(54.0, 8.0), m(54.0, 24.0)], fade(hex(0xF06AA8), a));
            circle(40.0, 16.0, 4.0, 0xD84F90);
        }
        Outfit::Scarf => {
            rr(12.0, 48.0, 56.0, 9.0, 4.0, 0x2BA88A); rr(50.0, 50.0, 9.0, 13.0, 3.0, 0x228E74);
            p.rect_filled(Rect::from_min_size(m(18.0, 50.0), vec2(4.0 * u, 5.0 * u)), CornerRadius::ZERO, fade(Color32::from_white_alpha(153), a));
            p.rect_filled(Rect::from_min_size(m(28.0, 50.0), vec2(4.0 * u, 5.0 * u)), CornerRadius::ZERO, fade(Color32::from_white_alpha(153), a));
        }
        Outfit::Crown => {
            fill_poly(p, &[m(20.0, 20.0), m(24.0, 6.0), m(32.0, 14.0), m(40.0, 4.0), m(48.0, 14.0), m(56.0, 6.0), m(60.0, 20.0)], fade(hex(0xF2C744), a));
            rr(20.0, 18.0, 40.0, 5.0, 2.0, 0xD9AE2C); circle(40.0, 12.0, 2.5, 0xE2483D);
        }
        Outfit::None => {}
    }
}
