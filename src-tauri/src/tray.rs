//! Ecco in the Windows taskbar: notification-area icon with a mini player
//! popup, and previous / play-pause / next buttons in the window thumbnail.
//!
//! Playback logic (queue, shuffle, repeat) lives in the main webview, so every
//! control here just forwards a command to it through the `remote://cmd` event.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::i18n::t;

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, Rect, Runtime, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, WindowEvent, Wry,
};

const TRAY_ID: &str = "ecco";
pub const MINI: &str = "mini";
const MINI_W: f64 = 340.0;
const MINI_H: f64 = 132.0;
const GAP: f64 = 10.0;

/// When the popup last hid itself after losing focus. Clicking the tray icon
/// to close it first steals the focus, and that click must not reopen it.
static HIDDEN_AT: AtomicU64 = AtomicU64::new(0);

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Kept in app state so the menu label and tooltip can follow playback.
pub struct Tray {
    toggle: MenuItem<Wry>,
    next: MenuItem<Wry>,
    prev: MenuItem<Wry>,
    show: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    playing: std::sync::atomic::AtomicBool,
}

pub fn send(app: &AppHandle, cmd: &str) {
    let _ = app.emit_to("main", "remote://cmd", cmd);
}

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

pub fn setup(app: &AppHandle, icon: Image<'static>) -> tauri::Result<()> {
    let toggle = MenuItem::with_id(app, "toggle", t("play", &[]), true, None::<&str>)?;
    let next = MenuItem::with_id(app, "next", t("next", &[]), true, None::<&str>)?;
    let prev = MenuItem::with_id(app, "prev", t("prev", &[]), true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", t("open", &[]), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", t("quit", &[]), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&toggle, &next, &prev, &PredefinedMenuItem::separator(app)?, &show, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(icon)
        .tooltip("Ecco")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            cmd => send(app, cmd),
        })
        .on_tray_icon_event(|tray, e| match e {
            TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } => {
                toggle_mini(tray.app_handle(), rect);
            }
            TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                hide_mini(tray.app_handle());
                show_main(tray.app_handle());
            }
            _ => {}
        })
        .build(app)?;

    app.manage(Tray { toggle, next, prev, show, quit, playing: Default::default() });
    Ok(())
}

/// Re-applies the texts after a language change.
pub fn relabel(app: &AppHandle) {
    if let Some(tr) = app.try_state::<Tray>() {
        let playing = tr.playing.load(std::sync::atomic::Ordering::Relaxed);
        let _ = tr.toggle.set_text(t(if playing { "pause" } else { "play" }, &[]));
        let _ = tr.next.set_text(t("next", &[]));
        let _ = tr.prev.set_text(t("prev", &[]));
        let _ = tr.show.set_text(t("open", &[]));
        let _ = tr.quit.set_text(t("quit", &[]));
    }
    #[cfg(windows)]
    thumbbar::relabel(app);
}

pub fn set_icon(app: &AppHandle, icon: Image<'static>) {
    if let Some(t) = app.tray_by_id(TRAY_ID) {
        let _ = t.set_icon(Some(icon));
    }
}

/// Called by the main webview whenever the track or the play state changes.
pub fn update(app: &AppHandle, title: Option<&str>, artist: Option<&str>, playing: bool) {
    if let Some(t) = app.tray_by_id(TRAY_ID) {
        let tip = match (title, artist) {
            (Some(t), Some(a)) if !a.is_empty() => format!("{t} — {a}"),
            (Some(t), _) => t.to_string(),
            _ => "Ecco".into(),
        };
        // Windows cuts tooltips at 127 characters.
        let tip: String = tip.chars().take(120).collect();
        let _ = t.set_tooltip(Some(tip));
    }
    if let Some(tr) = app.try_state::<Tray>() {
        tr.playing.store(playing, std::sync::atomic::Ordering::Relaxed);
        let _ = tr.toggle.set_text(t(if playing { "pause" } else { "play" }, &[]));
    }
    #[cfg(windows)]
    thumbbar::set_playing(app, playing);
}

fn hide_mini(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(MINI) {
        let _ = w.hide();
    }
}

fn toggle_mini(app: &AppHandle, anchor: Rect) {
    let win = match app.get_webview_window(MINI) {
        Some(w) if w.is_visible().unwrap_or(false) => {
            let _ = w.hide();
            return;
        }
        Some(_) if now_ms().saturating_sub(HIDDEN_AT.load(Ordering::Relaxed)) < 300 => return,
        Some(w) => w,
        None => match build_mini(app) {
            Ok(w) => w,
            Err(e) => {
                eprintln!("mini player: {e}");
                show_main(app);
                return;
            }
        },
    };
    place(&win, anchor);
    let _ = win.show();
    let _ = win.set_focus();
}

fn build_mini<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<WebviewWindow<R>> {
    let win = WebviewWindowBuilder::new(app, MINI, WebviewUrl::App("mini.html".into()))
        .title("Ecco")
        .inner_size(MINI_W, MINI_H)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .focused(true)
        .build()?;
    let w = win.clone();
    win.on_window_event(move |e| {
        if let WindowEvent::Focused(false) = e {
            HIDDEN_AT.store(now_ms(), Ordering::Relaxed);
            let _ = w.hide();
        }
    });
    Ok(win)
}

/// Puts the popup next to the tray icon, on the side of the screen the taskbar is not on.
fn place<R: Runtime>(win: &WebviewWindow<R>, anchor: Rect) {
    let scale = win.scale_factor().unwrap_or(1.0);
    let pos = anchor.position.to_physical::<f64>(scale);
    let size = anchor.size.to_physical::<f64>(scale);
    let (w, h, gap) = (MINI_W * scale, MINI_H * scale, GAP * scale);

    let monitor = win
        .available_monitors()
        .ok()
        .and_then(|ms| {
            ms.into_iter().find(|m| {
                let (mp, ms) = (m.position(), m.size());
                pos.x >= mp.x as f64
                    && pos.x < (mp.x + ms.width as i32) as f64
                    && pos.y >= mp.y as f64
                    && pos.y < (mp.y + ms.height as i32) as f64
            })
        })
        .or_else(|| win.primary_monitor().ok().flatten());

    let (x, y) = match monitor {
        Some(m) => {
            let area = m.work_area();
            let (ax, ay) = (area.position.x as f64, area.position.y as f64);
            let (aw, ah) = (area.size.width as f64, area.size.height as f64);
            let cx = pos.x + size.width / 2.0 - w / 2.0;
            let x = cx.clamp(ax + gap, ax + aw - w - gap);
            let y = if pos.y > ay + ah / 2.0 { ay + ah - h - gap } else { ay + gap };
            (x, y)
        }
        None => (pos.x - w / 2.0, pos.y - h - gap),
    };
    let _ = win.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// Thumbnail toolbar: the three buttons under the window preview when hovering
/// Ecco in the taskbar.
#[cfg(windows)]
pub mod thumbbar {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::OnceLock;

    use tauri::{AppHandle, Manager};
    use windows::core::w;

    use super::glyphs;
    use crate::i18n::t;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{
        ITaskbarList3, TaskbarList, THBF_ENABLED, THBN_CLICKED, THB_FLAGS, THB_ICON, THB_TOOLTIP, THUMBBUTTON,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, CreateIconIndirect, RegisterWindowMessageW, SetWindowLongPtrW, GWLP_WNDPROC, HICON, ICONINFO,
        WM_COMMAND, WNDPROC,
    };

    const PREV: u32 = 1;
    const TOGGLE: u32 = 2;
    const NEXT: u32 = 3;
    const SIZE: usize = glyphs::SIZE;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
    /// Kept outside the RefCell: the window procedure can be re-entered while a COM call is running.
    static OLD_PROC: AtomicIsize = AtomicIsize::new(0);

    struct Bar {
        hwnd: HWND,
        list: Option<ITaskbarList3>,
        icons: [HICON; 4], // prev, play, pause, next
        playing: bool,
    }

    thread_local! {
        static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    }

    /// Must run on the main thread, which owns the window.
    pub fn install(app: &AppHandle) {
        let Some(win) = app.get_webview_window("main") else { return };
        let Ok(hwnd) = win.hwnd() else { return };
        let _ = APP.set(app.clone());
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let msg = RegisterWindowMessageW(w!("TaskbarButtonCreated"));
            let _ = TASKBAR_CREATED.set(msg);
            let icons = [
                icon(&glyphs::prev()),
                icon(&glyphs::play()),
                icon(&glyphs::pause()),
                icon(&glyphs::next()),
            ];
            BAR.with(|b| *b.borrow_mut() = Some(Bar { hwnd, list: None, icons, playing: false }));
            let old = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc as *const () as isize);
            OLD_PROC.store(old, Ordering::SeqCst);
        }
        // The taskbar button usually exists already; if not, TaskbarButtonCreated adds the buttons later.
        add_buttons();
    }

    /// Tooltips follow the interface language.
    pub fn relabel(app: &AppHandle) {
        let _ = app.run_on_main_thread(refresh);
    }

    pub fn set_playing(app: &AppHandle, playing: bool) {
        let _ = app.run_on_main_thread(move || {
            let changed = BAR.with(|b| match b.try_borrow_mut().ok().as_deref_mut().and_then(Option::as_mut) {
                Some(bar) if bar.playing != playing => {
                    bar.playing = playing;
                    true
                }
                _ => false,
            });
            if changed {
                refresh();
            }
        });
    }

    fn buttons(bar: &Bar) -> [THUMBBUTTON; 3] {
        let make = |id: u32, icon: HICON, tip: String| {
            let mut b = THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: id,
                hIcon: icon,
                dwFlags: THBF_ENABLED,
                ..Default::default()
            };
            for (dst, src) in b.szTip.iter_mut().zip(tip.encode_utf16().take(259)) {
                *dst = src;
            }
            b
        };
        let (toggle_icon, toggle_tip) =
            if bar.playing { (bar.icons[2], t("pause", &[])) } else { (bar.icons[1], t("play", &[])) };
        [
            make(PREV, bar.icons[0], t("prev", &[])),
            make(TOGGLE, toggle_icon, toggle_tip),
            make(NEXT, bar.icons[3], t("next", &[])),
        ]
    }

    /// Snapshot of what a COM call needs, so no RefCell borrow is held across it.
    fn snapshot() -> Option<(HWND, [THUMBBUTTON; 3], Option<ITaskbarList3>)> {
        BAR.with(|b| {
            let b = b.try_borrow().ok()?;
            let bar = b.as_ref()?;
            Some((bar.hwnd, buttons(bar), bar.list.clone()))
        })
    }

    fn add_buttons() {
        let Some((hwnd, btns, _)) = snapshot() else { return };
        let list = unsafe {
            let Ok(list) = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) else { return };
            if list.HrInit().is_err() {
                return;
            }
            // Update succeeds instead when the buttons were already added to this taskbar button.
            if list.ThumbBarAddButtons(hwnd, &btns).is_err() && list.ThumbBarUpdateButtons(hwnd, &btns).is_err() {
                return;
            }
            list
        };
        BAR.with(|b| {
            if let Ok(mut b) = b.try_borrow_mut() {
                if let Some(bar) = b.as_mut() {
                    bar.list = Some(list);
                }
            }
        });
    }

    fn refresh() {
        if let Some((hwnd, btns, Some(list))) = snapshot() {
            unsafe {
                let _ = list.ThumbBarUpdateButtons(hwnd, &btns);
            }
        }
    }

    unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if Some(&msg) == TASKBAR_CREATED.get() {
            // Explorer (re)created our taskbar button: the old list is gone.
            BAR.with(|b| {
                if let Ok(mut b) = b.try_borrow_mut() {
                    if let Some(bar) = b.as_mut() {
                        bar.list = None;
                    }
                }
            });
            add_buttons();
        } else if msg == WM_COMMAND && ((wparam.0 >> 16) & 0xffff) as u32 == THBN_CLICKED {
            if let Some(app) = APP.get() {
                let cmd = match (wparam.0 & 0xffff) as u32 {
                    PREV => Some("prev"),
                    TOGGLE => Some("toggle"),
                    NEXT => Some("next"),
                    _ => None,
                };
                if let Some(cmd) = cmd {
                    super::send(app, cmd);
                }
            }
            return LRESULT(0);
        }
        let old: WNDPROC = std::mem::transmute::<isize, WNDPROC>(OLD_PROC.load(Ordering::SeqCst));
        CallWindowProcW(old, hwnd, msg, wparam, lparam)
    }

    /// 32×32 white glyph (alpha mask) to a 32-bit HICON.
    unsafe fn icon(alpha: &[u8; SIZE * SIZE]) -> HICON {
        // BGRA, white with straight alpha (Windows blends icons itself).
        let mut px = vec![0u8; SIZE * SIZE * 4];
        for (i, a) in alpha.iter().enumerate() {
            px[i * 4..i * 4 + 4].copy_from_slice(&[255, 255, 255, *a]);
        }
        let color = CreateBitmap(SIZE as i32, SIZE as i32, 1, 32, Some(px.as_ptr().cast()));
        let mask_bits = [0u8; SIZE * SIZE / 8];
        let mask = CreateBitmap(SIZE as i32, SIZE as i32, 1, 1, Some(mask_bits.as_ptr().cast()));
        let info = ICONINFO { fIcon: true.into(), hbmMask: mask, hbmColor: color, ..Default::default() };
        let icon = CreateIconIndirect(&info).unwrap_or_default();
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(mask.into());
        icon
    }

}

/// Tiny anti-aliased rasteriser for the thumbnail button glyphs, so no image files are needed.
#[cfg_attr(not(windows), allow(dead_code))]
pub mod glyphs {
    pub const SIZE: usize = 32;
    type Mask = [u8; SIZE * SIZE];
    type Pt = (f32, f32);

    fn inside(poly: &[Pt], x: f32, y: f32) -> bool {
        let mut c = false;
        let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let (xi, yi) = poly[i];
            let (xj, yj) = poly[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                c = !c;
            }
            j = i;
        }
        c
    }

    /// Fills polygons given in a 0..1 box, with 4×4 supersampling.
    fn draw(shapes: &[&[Pt]]) -> Mask {
        let mut m = [0u8; SIZE * SIZE];
        const SS: usize = 4;
        for py in 0..SIZE {
            for px in 0..SIZE {
                let mut hits = 0;
                for sy in 0..SS {
                    for sx in 0..SS {
                        let x = (px as f32 + (sx as f32 + 0.5) / SS as f32) / SIZE as f32;
                        let y = (py as f32 + (sy as f32 + 0.5) / SS as f32) / SIZE as f32;
                        if shapes.iter().any(|s| inside(s, x, y)) {
                            hits += 1;
                        }
                    }
                }
                m[py * SIZE + px] = (hits * 255 / (SS * SS)) as u8;
            }
        }
        m
    }

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> [Pt; 4] {
        [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    }

    pub fn play() -> Mask {
        draw(&[&[(0.30, 0.20), (0.80, 0.50), (0.30, 0.80)]])
    }

    pub fn pause() -> Mask {
        draw(&[&rect(0.26, 0.22, 0.42, 0.78), &rect(0.58, 0.22, 0.74, 0.78)])
    }

    pub fn next() -> Mask {
        draw(&[&[(0.22, 0.24), (0.62, 0.50), (0.22, 0.76)], &rect(0.66, 0.24, 0.78, 0.76)])
    }

    pub fn prev() -> Mask {
        draw(&[&[(0.78, 0.24), (0.38, 0.50), (0.78, 0.76)], &rect(0.22, 0.24, 0.34, 0.76)])
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn coverage(m: &Mask) -> usize {
            m.iter().map(|&a| a as usize).sum::<usize>() / 255
        }

        #[test]
        fn glyphs_are_drawn_inside_the_box() {
            for m in [play(), pause(), next(), prev()] {
                let c = coverage(&m);
                assert!(c > 150 && c < 600, "coverage {c}");
                // Borders stay empty.
                assert!((0..SIZE).all(|i| m[i] == 0 && m[(SIZE - 1) * SIZE + i] == 0));
            }
        }

        #[test]
        fn prev_mirrors_next() {
            let (n, p) = (next(), prev());
            for y in 0..SIZE {
                for x in 0..SIZE {
                    let a = n[y * SIZE + x] as i32;
                    let b = p[y * SIZE + (SIZE - 1 - x)] as i32;
                    assert!((a - b).abs() <= 64, "({x},{y}) {a} vs {b}");
                }
            }
        }
    }
}
