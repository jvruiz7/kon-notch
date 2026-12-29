//! Tudo que fala direto com o Windows. Em outros sistemas há versões vazias, só para compilar e testar a interface.

/// Retângulo em pixels físicos.
#[derive(Clone, Copy, Debug, Default)]
pub struct PxRect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

#[cfg(windows)]
mod imp {
    use super::PxRect;
    use windows::core::w;
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::Win32::Graphics::Gdi::{MonitorFromPoint, GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};

    /// Para o diagnóstico: onde a janela está e se está visível.
    pub fn window_info() -> String {
        unsafe {
            match hwnd() {
                None => "janela KonNativo não encontrada".into(),
                Some(h) => {
                    let mut r = windows::Win32::Foundation::RECT::default();
                    let _ = GetWindowRect(h, &mut r);
                    let ex = GetWindowLongW(h, GWL_EXSTYLE);
                    let mut pid = 0u32; GetWindowThreadProcessId(h, Some(&mut pid));
                    format!("rect=({},{})-({},{}) visivel={} exstyle={:#x} pid={} (eu={})", r.left, r.top, r.right, r.bottom, IsWindowVisible(h).as_bool(), ex, pid, std::process::id())
                }
            }
        }
    }

    fn hwnd() -> Option<HWND> {
        // a janela do Kon nativo tem o título "KonNativo" (o Kon antigo, em Electron, usa "Kon") e é da nossa classe (winit).
        // Guarda a última encontrada: procurar entre todas as janelas 33 vezes por segundo gastava CPU à toa.
        static LAST: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
        use std::sync::atomic::Ordering::Relaxed;
        let c = HWND(LAST.load(Relaxed) as *mut _);
        if !c.0.is_null() && unsafe { IsWindow(Some(c)) }.as_bool() { return Some(c); }
        let h = unsafe { FindWindowW(None, w!("KonNativo")).ok() }?;
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)); }
        if pid != std::process::id() { return None; } // ao atualizar, a versão antiga ainda pode estar fechando
        LAST.store(h.0 as isize, Relaxed);
        Some(h)
    }
    /// Canto de cima da janela, em pixels físicos.
    pub fn window_origin() -> Option<(i32, i32)> { let h = hwnd()?; let mut r = RECT::default(); unsafe { GetWindowRect(h, &mut r).ok()?; } Some((r.left, r.top)) }
    /// "Efeitos de animação" desligados em Configurações > Acessibilidade.
    pub fn reduced_motion() -> bool {
        let mut on = windows::core::BOOL(1);
        unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut on as *mut _ as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)); }
        !on.as_bool()
    }
    /// Papel de parede do monitor em que o Kon está (cada monitor pode ter o seu).
    pub fn wallpaper() -> Option<crate::glass::Wall> {
        use windows::core::PCWSTR;
        use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
        use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};
        use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};
        thread_local! { static DW: std::cell::RefCell<Option<IDesktopWallpaper>> = const { std::cell::RefCell::new(None) }; }
        unsafe {
            let h = hwnd()?;
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi).as_bool() { return None; }
            let r = mi.rcMonitor;
            let mut wall = crate::glass::Wall { x: r.left, y: r.top, w: (r.right - r.left).max(1), h: (r.bottom - r.top).max(1), mode: 4, bg: [32, 40, 72], ..Default::default() };
            let dw = DW.with(|d| { let mut d = d.borrow_mut(); if d.is_none() { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); *d = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).ok(); } d.clone() });
            let Some(dw) = dw else { return Some(wall) };
            let take = |p: windows::core::PWSTR| { let s = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as *const _)); s };
            if let Ok(p) = dw.GetPosition() { wall.mode = p.0.clamp(0, 5) as u8; }
            if let Ok(c) = dw.GetBackgroundColor() { wall.bg = [c.0 as u8, (c.0 >> 8) as u8, (c.0 >> 16) as u8]; }
            let mut all: Option<RECT> = None;
            let mut first = None;
            match dw.GetMonitorDevicePathCount() {
                Ok(n) => for i in 0..n {
                    let Ok(id) = dw.GetMonitorDevicePathAt(i) else { continue };
                    let ids = PCWSTR(id.0);
                    if let Ok(mr) = dw.GetMonitorRECT(ids) {
                        all = Some(all.map_or(mr, |a| RECT { left: a.left.min(mr.left), top: a.top.min(mr.top), right: a.right.max(mr.right), bottom: a.bottom.max(mr.bottom) }));
                        let path = dw.GetWallpaper(ids).map(take).unwrap_or_default();
                        if (mr.left - r.left).abs() <= 2 && (mr.top - r.top).abs() <= 2 { wall.path = path; } else if first.is_none() { first = Some(path); }
                    }
                    CoTaskMemFree(Some(id.0 as *const _));
                },
                Err(_) => { DW.with(|d| *d.borrow_mut() = None); } // o Explorer reiniciou: conecta de novo na próxima
            }
            if wall.path.is_empty() { if let Some(p) = first { wall.path = p; } }
            if wall.mode == 5 { wall.span = all.map(|a| (a.left, a.top, a.right - a.left, a.bottom - a.top)); }
            Some(wall)
        }
    }
    pub fn is_visible() -> bool { hwnd().map_or(true, |h| unsafe { IsWindowVisible(h).as_bool() }) }
    /// Botão esquerdo do mouse apertado (em qualquer janela).
    pub fn mouse_down() -> bool { unsafe { (windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(1) as u16 & 0x8000) != 0 } }
    /// Muda a cada cópia feita no Windows: dá para saber se algo foi copiado sem abrir a área de transferência.
    pub fn clip_seq() -> u32 { unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() } }
    /// Gerenciadores de senha marcam o que copiam para que históricos não guardem.
    pub fn clip_private() -> bool {
        use windows::Win32::System::DataExchange::{IsClipboardFormatAvailable, RegisterClipboardFormatW};
        unsafe { [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")].iter().any(|n| { let f = RegisterClipboardFormatW(*n); f != 0 && IsClipboardFormatAvailable(f).is_ok() }) }
    }
    /// Área de Trabalho de verdade (com o OneDrive ela sai de C:\Users\você\Desktop).
    pub fn desktop_dir() -> Option<std::path::PathBuf> {
        use windows::Win32::UI::Shell::{FOLDERID_Desktop, SHGetKnownFolderPath, KNOWN_FOLDER_FLAG};
        unsafe {
            let p = SHGetKnownFolderPath(&FOLDERID_Desktop, KNOWN_FOLDER_FLAG(0), None).ok()?;
            let s = p.to_string().ok();
            windows::Win32::System::Com::CoTaskMemFree(Some(p.0 as *const _));
            s.map(std::path::PathBuf::from).filter(|p| p.is_dir())
        }
    }

    /// Cursor e janela, os dois em pixels físicos (o processo é "per-monitor DPI aware", então não há mistura de escalas).
    pub fn cursor_in_window() -> Option<(i32, i32)> {
        let h = hwnd()?;
        let mut p = POINT::default();
        let mut r = RECT::default();
        unsafe {
            GetCursorPos(&mut p).ok()?;
            GetWindowRect(h, &mut r).ok()?;
        }
        Some((p.x - r.left, p.y - r.top))
    }

    /// Área do monitor principal (sem a barra de tarefas), em pixels físicos.
    pub fn primary_work_area() -> PxRect {
        unsafe {
            let m = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetMonitorInfoW(m, &mut mi).as_bool() {
                let r = mi.rcMonitor;
                return PxRect { x: r.left, y: r.top, w: r.right - r.left, h: r.bottom - r.top };
            }
        }
        PxRect { x: 0, y: 0, w: 1920, h: 1080 }
    }

    /// Centraliza o Kon no topo do monitor escolhido: o principal ou o que está com o mouse.
    /// Tudo em pixels físicos (cada monitor pode ter uma escala diferente). Devolve true se moveu.
    pub fn place(follow_cursor: bool) -> bool {
        let Some(h) = hwnd() else { return false };
        unsafe {
            let mut pt = POINT::default();
            if follow_cursor { let _ = GetCursorPos(&mut pt); }
            let m = MonitorFromPoint(pt, if follow_cursor { windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST } else { MONITOR_DEFAULTTOPRIMARY });
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(m, &mut mi).as_bool() { return false; }
            let mut r = RECT::default();
            if GetWindowRect(h, &mut r).is_err() { return false; }
            let mr = mi.rcMonitor;
            let w = r.right - r.left;
            let x = mr.left + ((mr.right - mr.left) - w) / 2;
            let y = mr.top;
            if (r.left - x).abs() <= 1 && r.top == y { return false; }
            let _ = SetWindowPos(h, Some(HWND_TOPMOST), x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS);
            true
        }
    }

    /// Manda Ctrl+<tecla> para o programa em primeiro plano (o Kon não pega o foco). Como o Kon atual: espera você
    /// soltar Ctrl/Alt/Shift/Win (até 1,2 s), solta o que ainda estiver preso e então manda Ctrl+tecla.
    pub fn send_ctrl(key: u8) {
        use windows::Win32::UI::Input::KeyboardAndMouse::*;
        let down = |vk: VIRTUAL_KEY| unsafe { (GetAsyncKeyState(vk.0 as i32) as u16 & 0x8000) != 0 };
        let mut waited = 0;
        while waited < 1200 && [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].iter().any(|k| down(*k)) { std::thread::sleep(std::time::Duration::from_millis(15)); waited += 15; }
        let k = |vk: VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, time: 0, dwExtraInfo: 0 } } };
        let mut rel = vec![];
        for vk in [VK_MENU, VK_SHIFT, VK_LWIN] { if down(vk) { rel.push(k(vk, true)); } }
        unsafe {
            if !rel.is_empty() { SendInput(&rel, std::mem::size_of::<INPUT>() as i32); }
            let c = VIRTUAL_KEY(key as u16);
            SendInput(&[k(VK_CONTROL, false), k(c, false)], std::mem::size_of::<INPUT>() as i32);
            std::thread::sleep(std::time::Duration::from_millis(20));
            SendInput(&[k(c, true), k(VK_CONTROL, true)], std::mem::size_of::<INPUT>() as i32);
        }
    }

    /// "Não incomodar" do Windows (Assistente de foco) pelo mesmo estado WNF que o Kon atual usa.
    /// 0 = desligado, 1 = só prioridade, 2 = só alarmes. Devolve o modo anterior.
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn ZwUpdateWnfStateData(name: *const u64, buf: *const u8, len: u32, ty: *const u8, scope: *const u8, matchd: u32, check: u32) -> i32;
        fn ZwQueryWnfStateData(name: *const u64, ty: *const u8, scope: *const u8, stamp: *mut u32, buf: *mut u8, size: *mut u32) -> i32;
    }
    const QUIET: u64 = 0x0D83063EA3BF1C75;
    pub fn dnd_get() -> i32 {
        let mut b = [0u8; 4]; let mut size = 4u32; let mut stamp = 0u32;
        let r = unsafe { ZwQueryWnfStateData(&QUIET, std::ptr::null(), std::ptr::null(), &mut stamp, b.as_mut_ptr(), &mut size) };
        if r == 0 { i32::from_le_bytes(b) } else { -1 }
    }
    pub fn dnd_set(mode: i32) -> bool {
        let b = mode.to_le_bytes();
        unsafe { ZwUpdateWnfStateData(&QUIET, b.as_ptr(), 4, std::ptr::null(), std::ptr::null(), 0, 0) == 0 }
    }

    /// Fora de prints, gravações e compartilhamento de tela (Teams, Meet, Discord...).
    pub fn exclude_from_capture(on: bool) {
        if let Some(h) = hwnd() { unsafe { let _ = SetWindowDisplayAffinity(h, if on { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }); } }
    }

    /// O que está na frente: (tela cheia — jogo, vídeo, apresentação; janela maximizada no monitor do Kon).
    pub fn foreground_state() -> (bool, bool) {
        // igual ao Kon atual: olha a janela em primeiro plano. Tela cheia = ela cobre o monitor inteiro
        // (sem estar maximizada) ou o Windows diz que há jogo D3D/apresentação. "Ocupado" (QUNS_BUSY) não conta:
        // sobreposições transparentes (NVIDIA, Game Bar) deixam o Windows nesse estado o tempo todo.
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN};
        unsafe {
            let fg = GetForegroundWindow();
            if fg.0.is_null() || !IsWindowVisible(fg).as_bool() { return (false, false); }
            let Some(k) = hwnd() else { return (false, false) };
            if fg == k { return (false, false); }
            let mut fpid = 0u32; GetWindowThreadProcessId(fg, Some(&mut fpid));
            if fpid == std::process::id() { return (false, false); }
            let mut cls = [0u16; 64];
            let n = GetClassNameW(fg, &mut cls);
            let c = String::from_utf16_lossy(&cls[..n.max(0) as usize]);
            // Iniciar, Pesquisar, Alt+Tab, Visão de Tarefas e a captura de tela cobrem o monitor, mas não são um programa em tela cheia
            if matches!(c.as_str(), "Windows.UI.Core.CoreWindow" | "XamlExplorerHostIslandWindow" | "MultitaskingViewFrame" | "ForegroundStaging" | "ScreenClippingWindow") { return (false, false); }
            if c == "Progman" || c == "WorkerW" || c == "Shell_TrayWnd" || c == "Shell_SecondaryTrayWnd" { return (false, false); }
            let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            // só importa o que está no monitor do Kon
            if mon != MonitorFromWindow(k, MONITOR_DEFAULTTONEAREST) { return (false, false); }
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(mon, &mut mi);
            let mut r = RECT::default();
            let _ = GetWindowRect(fg, &mut r);
            let m = mi.rcMonitor;
            let covers = r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom;
            let zoomed = IsZoomed(fg).as_bool();
            let q = SHQueryUserNotificationState().ok();
            let full = (covers && !zoomed) || q == Some(QUNS_RUNNING_D3D_FULL_SCREEN) || q == Some(QUNS_PRESENTATION_MODE);
            (full, !full && zoomed)
        }
    }

    /// Esconde/mostra a janela do Kon (tela cheia).
    pub fn set_visible(on: bool) { if let Some(h) = hwnd() { unsafe { let _ = ShowWindow(h, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }); } } }
    /// Mostra a janela a partir de outra thread. Janela escondida não recebe pedido de desenho no Windows: quem
    /// a traz de volta precisa estar fora do laço da interface, senão ela nunca mais aparece.
    pub fn show_async() { if let Some(h) = hwnd() { unsafe { let _ = ShowWindowAsync(h, SW_SHOWNOACTIVATE); } } poke(); }
    /// Garante um redesenho. Enquanto um menu está aberto, o Windows pode descartar o pedido de desenho que a interface
    /// usa (pintura "interna", sem área marcada), e ela ficava esperando para sempre. Com a área marcada ele não se perde.
    pub fn poke() { if let Some(h) = hwnd() { unsafe { let _ = windows::Win32::Graphics::Gdi::InvalidateRect(Some(h), None, false); } } }
    /// Há um menu do Kon aberto (o da bandeja): enquanto ele está na tela, os pedidos de desenho comuns se perdem.
    pub fn in_menu() -> bool {
        let Some(h) = hwnd() else { return false };
        let mut g = GUITHREADINFO { cbSize: std::mem::size_of::<GUITHREADINFO>() as u32, ..Default::default() };
        unsafe { GetGUIThreadInfo(GetWindowThreadProcessId(h, None), &mut g).is_ok() && (g.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE)).0 != 0 }
    }
    /// Encerra já, com tudo salvo: a saída normal espera cada DLL (inclusive a do driver de vídeo) e pode travar.
    pub fn exit_now() -> ! {
        unsafe { let _ = windows::Win32::System::Threading::TerminateProcess(windows::Win32::System::Threading::GetCurrentProcess(), 0); }
        std::process::exit(0)
    }

    /// Iniciar com o Windows (HKCU\...\Run).
    pub fn set_autostart(on: bool) -> bool {
        use windows::core::HSTRING;
        use windows::Win32::System::Registry::*;
        let path = HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        unsafe {
            let mut hk = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, &path, None, KEY_SET_VALUE, &mut hk).is_err() { return false; }
            let r = if on {
                let exe = std::env::current_exe().map(|p| format!("\"{}\"", p.display())).unwrap_or_default();
                let w: Vec<u16> = exe.encode_utf16().chain(std::iter::once(0)).collect();
                let bytes = std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2);
                RegSetValueExW(hk, &HSTRING::from("KonNativo"), None, REG_SZ, Some(bytes)).is_ok()
            } else { let _ = RegDeleteValueW(hk, &HSTRING::from("KonNativo")); true };
            let _ = RegCloseKey(hk);
            r
        }
    }

    /// Volume do Windows (0–100) e mudo, pelo dispositivo de saída padrão.
    pub fn master_volume() -> Option<(u32, bool)> {
        use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator, Endpoints::IAudioEndpointVolume};
        use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
            let vol: IAudioEndpointVolume = dev.Activate(CLSCTX_ALL, None).ok()?;
            let l = vol.GetMasterVolumeLevelScalar().ok()?;
            let m = vol.GetMute().ok()?.as_bool();
            Some(((l * 100.0).round() as u32, m))
        }
    }

    /// Fotografa o monitor onde está o mouse (pixels físicos, RGBA). Devolve (largura, altura, pixels, x, y do monitor).
    pub fn capture_screen() -> Option<(u32, u32, Vec<u8>, i32, i32)> {
        use windows::Win32::Graphics::Gdi::*;
        unsafe {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let m = MonitorFromPoint(pt, windows::Win32::Graphics::Gdi::MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            if !GetMonitorInfoW(m, &mut mi).as_bool() { return None; }
            let r = mi.rcMonitor;
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let _ = BitBlt(mem, 0, 0, w, h, Some(screen), r.left, r.top, SRCCOPY | CAPTUREBLT);
            let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut buf = vec![0u8; (w * h * 4) as usize];
            let lines = GetDIBits(mem, bmp, 0, h as u32, Some(buf.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
            SelectObject(mem, old);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            if lines == 0 { return None; }
            for px in buf.chunks_exact_mut(4) { px.swap(0, 2); px[3] = 255; } // BGRA → RGBA
            Some((w as u32, h as u32, buf, r.left, r.top))
        }
    }

    /// Põe uma janela nossa (pelo título) exatamente sobre um retângulo em pixels físicos, no topo e com foco.
    pub fn cover_rect(title: &str, x: i32, y: i32, w: i32, h: i32) -> bool {
        let t: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
        unsafe {
            match FindWindowW(None, windows::core::PCWSTR(t.as_ptr())) {
                Ok(h2) => { let _ = SetWindowPos(h2, Some(HWND_TOPMOST), x, y, w, h, SWP_SHOWWINDOW); let _ = SetForegroundWindow(h2); true }
                Err(_) => false,
            }
        }
    }

    /// Ditado em português (Windows.Media.SpeechRecognition): ouve uma frase e devolve o texto.
    pub fn dictate() -> Result<String, String> {
        use windows::Media::SpeechRecognition::{SpeechRecognizer, SpeechRecognitionResultStatus};
        use windows::Globalization::Language;
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let msg = |e: windows::core::Error| -> String {
            match e.code().0 as u32 {
                0x80045509 => "Ative \"Reconhecimento de fala online\" em Configurações > Privacidade > Fala".into(),
                0x80070005 => "O Windows bloqueou o microfone: libere em Configurações > Privacidade > Microfone".into(),
                0x8004503A => "Nenhum microfone encontrado".into(),
                _ => format!("Não consegui ouvir ({})", e.message()),
            }
        };
        let rec = Language::CreateLanguage(&windows::core::HSTRING::from("pt-BR")).and_then(|l| SpeechRecognizer::Create(&l)).or_else(|_| SpeechRecognizer::new()).map_err(msg)?;
        let _ = rec.Timeouts().and_then(|t| { t.SetInitialSilenceTimeout(windows::Foundation::TimeSpan { Duration: 60_000_000 })?; t.SetEndSilenceTimeout(windows::Foundation::TimeSpan { Duration: 12_000_000 }) });
        rec.CompileConstraintsAsync().map_err(msg)?.get().map_err(msg)?;
        let r = rec.RecognizeAsync().map_err(msg)?.get().map_err(msg)?;
        let ok = r.Status().map(|s| s == SpeechRecognitionResultStatus::Success).unwrap_or(false);
        if !ok { return Err("Não entendi: tente de novo, mais perto do microfone".into()); }
        Ok(r.Text().map(|t| t.to_string()).unwrap_or_default())
    }

    /// OCR nativo do Windows (Windows.Media.Ocr): português do Brasil se instalado, senão os idiomas do usuário.
    pub fn ocr(w: u32, h: u32, rgba: &[u8]) -> Result<String, String> {
        use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
        use windows::Media::Ocr::OcrEngine;
        use windows::Storage::Streams::DataWriter;
        use windows::Globalization::Language;
        let e = |x: windows::core::Error| x.message().to_string();
        unsafe { let _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED); }
        let mut bgra = rgba.to_vec();
        for p in bgra.chunks_exact_mut(4) { p.swap(0, 2); p[3] = 255; }
        let dw = DataWriter::new().map_err(e)?;
        dw.WriteBytes(&bgra).map_err(e)?;
        let buf = dw.DetachBuffer().map_err(e)?;
        let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&buf, BitmapPixelFormat::Bgra8, w as i32, h as i32, BitmapAlphaMode::Premultiplied).map_err(e)?;
        let engine = Language::CreateLanguage(&windows::core::HSTRING::from("pt-BR")).ok()
            .filter(|l| OcrEngine::IsLanguageSupported(l).unwrap_or(false))
            .and_then(|l| OcrEngine::TryCreateFromLanguage(&l).ok())
            .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok())
            .ok_or_else(|| "Nenhum idioma de OCR instalado no Windows (Configurações > Idioma > adicionar Português (Brasil))".to_string())?;
        let res = engine.RecognizeAsync(&bmp).map_err(e)?.get().map_err(e)?;
        let lines = res.Lines().map_err(e)?;
        let mut out = vec![];
        for i in 0..lines.Size().map_err(e)? { if let Ok(l) = lines.GetAt(i) { out.push(l.Text().map(|t| t.to_string()).unwrap_or_default()); } }
        Ok(out.join("\n"))
    }

    /// Traz uma janela do Kon para a frente, com o teclado. Devolve true quando ela já está na frente.
    pub fn raise_window(title: &str) -> bool {
        use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        let t: Vec<u16> = title.encode_utf16().chain([0]).collect();
        unsafe {
            let Ok(h) = FindWindowW(None, windows::core::PCWSTR(t.as_ptr())) else { return false };
            let mut pid = 0u32; GetWindowThreadProcessId(h, Some(&mut pid));
            if pid != std::process::id() { return false; }
            if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
            let fg = GetForegroundWindow();
            if fg == h { return true; }
            if !SetForegroundWindow(h).as_bool() && !fg.0.is_null() {
                // o Windows só deixa trocar a janela da frente quem recebeu a última tecla ou clique
                let (me, other) = (GetCurrentThreadId(), GetWindowThreadProcessId(fg, None));
                if other != 0 && other != me && AttachThreadInput(me, other, true).as_bool() {
                    let _ = BringWindowToTop(h); let _ = SetForegroundWindow(h);
                    let _ = AttachThreadInput(me, other, false);
                }
            }
            GetForegroundWindow() == h
        }
    }

    /// Com o teclado na ilha (Perguntar, Traduzir...). Fora disso ela nunca pega o foco.
    static FOCUSABLE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    fn wanted_ex(ex: u32) -> u32 {
        let ex = (ex | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
        if FOCUSABLE.load(std::sync::atomic::Ordering::Relaxed) { ex & !WS_EX_NOACTIVATE.0 } else { ex | WS_EX_NOACTIVATE.0 }
    }
    /// O winit regrava os estilos da janela a cada troca de "clique atravessa" e apagava os do Kon
    /// (ele voltava ao Alt+Tab e um clique roubava o foco). Aqui cada troca é corrigida antes de valer.
    unsafe extern "system" fn keep_styles(h: HWND, msg: u32, wp: windows::Win32::Foundation::WPARAM, lp: windows::Win32::Foundation::LPARAM, _id: usize, _data: usize) -> windows::Win32::Foundation::LRESULT {
        unsafe {
            if msg == WM_STYLECHANGING && wp.0 as i32 == GWL_EXSTYLE.0 && lp.0 != 0 {
                let st = &mut *(lp.0 as *mut STYLESTRUCT);
                st.styleNew = wanted_ex(st.styleNew);
            }
            windows::Win32::UI::Shell::DefSubclassProc(h, msg, wp, lp)
        }
    }

    /// Esconde o Kon da barra de tarefas e do Alt+Tab, e o mantém acima de tudo.
    pub fn make_tool_window() {
        if let Some(h) = hwnd() {
            unsafe {
                let _ = windows::Win32::UI::Shell::SetWindowSubclass(h, Some(keep_styles), 0x4B4F4E, 0);
                let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
                SetWindowLongPtrW(h, GWL_EXSTYLE, ex); // passa por keep_styles
                let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }

    /// Permite (ou não) que o Kon receba o teclado. Fica "sem foco" por padrão para não roubar a janela em que você está.
    pub fn set_focusable(on: bool) {
        if let Some(h) = hwnd() {
            unsafe {
                FOCUSABLE.store(on, std::sync::atomic::Ordering::Relaxed);
                SetWindowLongPtrW(h, GWL_EXSTYLE, wanted_ex(GetWindowLongPtrW(h, GWL_EXSTYLE) as u32) as i32 as isize);
                // ao fechar, devolve o foco ao programa em que você estava
                static PREV: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
                use std::sync::atomic::Ordering::Relaxed;
                let fg = GetForegroundWindow();
                if on { if fg != h { PREV.store(fg.0 as isize, Relaxed); } let _ = SetForegroundWindow(h); }
                else {
                    let prev = HWND(PREV.swap(0, Relaxed) as *mut _);
                    if fg == h && !prev.0.is_null() && IsWindow(Some(prev)).as_bool() { let _ = SetForegroundWindow(prev); }
                }
            }
        }
    }

    pub fn data_dir() -> std::path::PathBuf {
        let base = std::env::var_os("APPDATA").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from("."));
        base.join("KonNativo")
    }
}

#[cfg(not(windows))]
mod imp {
    use super::PxRect;
    pub fn cursor_in_window() -> Option<(i32, i32)> { None }
    pub fn window_info() -> String { String::new() }
    pub fn primary_work_area() -> PxRect { PxRect { x: 0, y: 0, w: 1920, h: 1080 } }
    pub fn make_tool_window() {}
    pub fn place(_follow_cursor: bool) -> bool { false }
    pub fn send_ctrl(_key: u8) {}
    pub fn dnd_get() -> i32 { -1 }
    pub fn dnd_set(_m: i32) -> bool { false }
    pub fn exclude_from_capture(_on: bool) {}
    pub fn foreground_state() -> (bool, bool) { (false, std::env::var("KON_MAX").is_ok()) }
    pub fn set_visible(_on: bool) {}
    pub fn show_async() {}
    pub fn poke() {}
    pub fn in_menu() -> bool { false }
    pub fn exit_now() -> ! { std::process::exit(0) }
    pub fn raise_window(_title: &str) -> bool { true }
    pub fn is_visible() -> bool { true }
    pub fn window_origin() -> Option<(i32, i32)> { Some((190, 0)) }
    pub fn reduced_motion() -> bool { std::env::var("KON_CALM").is_ok() }
    pub fn wallpaper() -> Option<crate::glass::Wall> { std::env::var("KON_WALL").ok().map(|path| crate::glass::Wall { path, w: 1200, h: 700, mode: 4, ..Default::default() }) }
    pub fn mouse_down() -> bool { false }
    pub fn clip_seq() -> u32 { 0 }
    pub fn clip_private() -> bool { false }
    pub fn desktop_dir() -> Option<std::path::PathBuf> { None }
    pub fn set_autostart(_on: bool) -> bool { false }
    pub fn master_volume() -> Option<(u32, bool)> { None }
    pub fn capture_screen() -> Option<(u32, u32, Vec<u8>, i32, i32)> {
        // Linux (testes): uma imagem sintética para exercitar o recorte
        if std::env::var("KON_OCR_FAKE").is_err() { return None; }
        let (w, h) = (1280u32, 720u32);
        let mut v = vec![0u8; (w * h * 4) as usize];
        for (i, p) in v.chunks_exact_mut(4).enumerate() { let x = (i as u32 % w) as u8; p.copy_from_slice(&[30 + x / 8, 40, 70, 255]); }
        Some((w, h, v, 0, 0))
    }
    pub fn dictate() -> Result<String, String> { Err("O ditado só funciona no Windows".into()) }
    pub fn cover_rect(_t: &str, _x: i32, _y: i32, _w: i32, _h: i32) -> bool { false }
    pub fn ocr(_w: u32, _h: u32, _rgba: &[u8]) -> Result<String, String> {
        if std::env::var("KON_OCR_FAKE").is_ok() { return Ok("Texto de teste lido pelo OCR\nsegunda linha".into()); }
        Err("O OCR nativo só funciona no Windows 10/11".into())
    }
    pub fn set_focusable(_on: bool) {}
    pub fn data_dir() -> std::path::PathBuf { std::env::temp_dir().join("kon-nativo") }
}

pub use imp::*;

/// Diário de diagnóstico em %APPDATA%\KonNativo\kon.log (sem chaves, sem conteúdo de arquivos).
pub fn log(msg: &str) {
    use std::io::Write;
    let d = data_dir(); let _ = std::fs::create_dir_all(&d);
    let p = d.join("kon.log");
    if std::fs::metadata(&p).map_or(false, |m| m.len() > 300_000) { let _ = std::fs::rename(&p, d.join("kon.old.log")); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) {
        let _ = writeln!(f, "{} {}", chrono::Local::now().format("%d/%m %H:%M:%S%.3f"), msg);
    }
}
