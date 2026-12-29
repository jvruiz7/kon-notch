//! Tokens do visual do Kon: um lugar só para cores, raios e tempos.
use eframe::egui::Color32;

const fn w(a: u8) -> Color32 { Color32::from_rgba_premultiplied(a, a, a, a) }
/// Texto: principal, secundário (74%) e terciário (62%). Os três passam de 4,5:1 sobre o Vidro (há teste em glass.rs).
pub const INK: Color32 = Color32::from_rgb(244, 245, 248);
pub const INK2: Color32 = w(189);
pub const INK3: Color32 = w(158);
/// Superfícies sobre a ilha e linhas.
pub const LINE: Color32 = w(26);
/// Fundo do acabamento Preto e das janelas.
pub const BLACK: Color32 = Color32::from_rgb(7, 7, 10);
pub const SURFACE: Color32 = Color32::from_rgb(13, 14, 20);
pub const SIDE: Color32 = Color32::from_rgb(18, 19, 27);
pub const ACCENT: Color32 = Color32::from_rgb(157, 180, 255);
/// Raios: ilha, cartão, controle.
pub const R_ISLAND: f32 = 28.0;
pub const R_CARD: u8 = 18;
/// Molas (rad/s) e amortecimento: abre rápido, com um respiro quase imperceptível no fim.
pub const SPRING: f32 = 20.0;
pub const DAMP: f32 = 0.86;
/// Troca de página (s).
pub const PAGE_IN: f32 = 0.20;
