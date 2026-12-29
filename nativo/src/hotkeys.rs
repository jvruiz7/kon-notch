//! Atalhos globais do Kon atual: Ctrl+Alt+Espaço (Perguntar), Ctrl+Alt+E (painel), Ctrl+Alt+V (Área de transferência),
//! Ctrl+Alt+R (ações no texto selecionado), Ctrl+Alt+T (Smart OCR).

use std::sync::mpsc::{channel, Receiver};

#[derive(Clone, Copy, Debug)]
pub enum Hot { Ask, Panel, Clip, Text, Ocr }

/// Atalhos que outro programa já usa (o Windows recusa o registro): aparecem nos Ajustes.
pub static TAKEN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

pub fn start(repaint: impl Fn() + Send + 'static) -> Receiver<Hot> {
    let (tx, rx) = channel();
    #[cfg(windows)]
    std::thread::spawn(move || unsafe {
        use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_SPACE};
        use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
        let m = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        // se outro programa (ou o Kon antigo) já usa a combinação, o registro falha: os Ajustes dizem qual
        for (id, key, name) in [(1, VK_SPACE.0 as u32, "Espaço"), (2, 'E' as u32, "E"), (3, 'V' as u32, "V"), (4, 'R' as u32, "R"), (5, 'T' as u32, "T")] {
            if RegisterHotKey(None, id, m, key).is_err() { TAKEN.lock().unwrap().push(name); crate::platform::log(&format!("atalho Ctrl+Alt+{name} já é usado por outro programa")); }
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                let h = match msg.wParam.0 { 1 => Hot::Ask, 2 => Hot::Panel, 3 => Hot::Clip, 5 => Hot::Ocr, _ => Hot::Text };
                if tx.send(h).is_err() { break; }
                crate::platform::show_async(); // pode estar escondido por causa de um programa em tela cheia
                repaint();
            }
        }
    });
    #[cfg(not(windows))]
    { let _ = (tx, repaint); }
    rx
}
