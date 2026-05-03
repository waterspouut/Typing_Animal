#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::mem::zeroed;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::OnceLock;

type Bool = i32;
type Dword = u32;
type Uint = u32;
type Word = u16;
type Long = i32;
type Lresult = isize;
type Wparam = usize;
type Lparam = isize;
type Hinstance = isize;
type Hwnd = isize;
type Hhook = isize;
type Hdc = isize;
type Hbrush = isize;
type Hgdiobj = isize;
type Hicon = isize;
type Hcursor = isize;
type Hmenu = isize;
type Colorref = u32;

const WINDOW_SIZE: i32 = 128;
const SOURCE_ASSET_SIZE: i32 = 512;
const SOURCE_TO_WINDOW_SCALE: i32 = SOURCE_ASSET_SIZE / WINDOW_SIZE;
const PLACEHOLDER_DESIGN_SIZE: i32 = 256;
const TRANSPARENT_COLOR: Colorref = 0x00ff00ff;
const CLASS_NAME: &str = "TypingPetPrototypeWindow";
const WINDOW_TITLE: &str = "TypingPet";

const WS_POPUP: Dword = 0x8000_0000;
const WS_EX_LAYERED: Dword = 0x0008_0000;
const WS_EX_TOPMOST: Dword = 0x0000_0008;
const WS_EX_APPWINDOW: Dword = 0x0004_0000;

const CS_HREDRAW: Uint = 0x0002;
const CS_VREDRAW: Uint = 0x0001;

const SW_SHOW: i32 = 5;
const SWP_NOSIZE: Uint = 0x0001;
const SWP_NOMOVE: Uint = 0x0002;
const SWP_SHOWWINDOW: Uint = 0x0040;

const LWA_COLORKEY: Dword = 0x0000_0001;

const WM_DESTROY: Uint = 0x0002;
const WM_PAINT: Uint = 0x000f;
const WM_TIMER: Uint = 0x0113;
const WM_LBUTTONDOWN: Uint = 0x0201;
const WM_NCHITTEST: Uint = 0x0084;
const WM_KEY_PULSE: Uint = 0x8000 + 1;
const WM_KEYDOWN: Wparam = 0x0100;
const WM_SYSKEYDOWN: Wparam = 0x0104;

const HTTRANSPARENT: Lresult = -1;
const HTCLIENT: Lresult = 1;
const HTCAPTION: Lresult = 2;

const WH_KEYBOARD_LL: i32 = 13;
const TIMER_ID: usize = 1;
const TIMER_MS: Uint = 50;
const RECENT_KEY_WINDOW_MS: u64 = 2_000;
const RECENT_KEY_BUFFER_SIZE: usize = 64;
const FAST_TYPING_THRESHOLD: usize = 10;
const NORMAL_PRESS_HOLD_MS: u64 = 130;
const FAST_PRESS_HOLD_MS: u64 = 90;

const SPI_GETWORKAREA: Uint = 0x0030;
const MB_OK: Uint = 0x0000;
const MB_ICONINFORMATION: Uint = 0x0040;

static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static LAST_TYPED_AT_MS: AtomicU64 = AtomicU64::new(0);
static KEY_PULSE_COUNT: AtomicU64 = AtomicU64::new(0);
static RECENT_KEY_WRITE_INDEX: AtomicU64 = AtomicU64::new(0);
static RECENT_KEY_TIMES_MS: [AtomicU64; RECENT_KEY_BUFFER_SIZE] =
    [const { AtomicU64::new(0) }; RECENT_KEY_BUFFER_SIZE];
static IS_HOVERED: AtomicBool = AtomicBool::new(false);
static SETTINGS_PATH: OnceLock<PathBuf> = OnceLock::new();

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: Long,
    y: Long,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: Long,
    top: Long,
    right: Long,
    bottom: Long,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: Uint,
    w_param: Wparam,
    l_param: Lparam,
    time: Dword,
    pt: Point,
}

#[repr(C)]
struct WndClassW {
    style: Uint,
    lpfn_wnd_proc: Option<unsafe extern "system" fn(Hwnd, Uint, Wparam, Lparam) -> Lresult>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Hcursor,
    hbr_background: Hbrush,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    f_erase: Bool,
    rc_paint: Rect,
    f_restore: Bool,
    f_inc_update: Bool,
    rgb_reserved: [u8; 32],
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(lp_wnd_class: *const WndClassW) -> Word;
    fn CreateWindowExW(
        dw_ex_style: Dword,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: Dword,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: Hwnd,
        h_menu: Hmenu,
        h_instance: Hinstance,
        lp_param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: Uint, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn DestroyWindow(hwnd: Hwnd) -> Bool;
    fn ShowWindow(hwnd: Hwnd, n_cmd_show: i32) -> Bool;
    fn UpdateWindow(hwnd: Hwnd) -> Bool;
    fn SetLayeredWindowAttributes(
        hwnd: Hwnd,
        cr_key: Colorref,
        b_alpha: u8,
        dw_flags: Dword,
    ) -> Bool;
    fn SetWindowPos(
        hwnd: Hwnd,
        hwnd_insert_after: Hwnd,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: Uint,
    ) -> Bool;
    fn GetMessageW(
        lp_msg: *mut Msg,
        hwnd: Hwnd,
        msg_filter_min: Uint,
        msg_filter_max: Uint,
    ) -> Bool;
    fn TranslateMessage(lp_msg: *const Msg) -> Bool;
    fn DispatchMessageW(lp_msg: *const Msg) -> Lresult;
    fn PostQuitMessage(exit_code: i32);
    fn PostMessageW(hwnd: Hwnd, msg: Uint, w_param: Wparam, l_param: Lparam) -> Bool;
    fn BeginPaint(hwnd: Hwnd, lp_paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, lp_paint: *const PaintStruct) -> Bool;
    fn InvalidateRect(hwnd: Hwnd, lp_rect: *const Rect, b_erase: Bool) -> Bool;
    fn SetTimer(
        hwnd: Hwnd,
        n_id_event: usize,
        u_elapse: Uint,
        lp_timer_func: *const c_void,
    ) -> usize;
    fn KillTimer(hwnd: Hwnd, u_id_event: usize) -> Bool;
    fn SetWindowsHookExW(
        id_hook: i32,
        lpfn: Option<unsafe extern "system" fn(i32, Wparam, Lparam) -> Lresult>,
        hmod: Hinstance,
        dw_thread_id: Dword,
    ) -> Hhook;
    fn CallNextHookEx(hhk: Hhook, n_code: i32, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn UnhookWindowsHookEx(hhk: Hhook) -> Bool;
    fn GetCursorPos(lp_point: *mut Point) -> Bool;
    fn GetWindowRect(hwnd: Hwnd, lp_rect: *mut Rect) -> Bool;
    fn ScreenToClient(hwnd: Hwnd, lp_point: *mut Point) -> Bool;
    fn SystemParametersInfoW(
        ui_action: Uint,
        ui_param: Uint,
        pv_param: *mut c_void,
        f_win_ini: Uint,
    ) -> Bool;
    fn MessageBoxW(hwnd: Hwnd, lp_text: *const u16, lp_caption: *const u16, u_type: Uint) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: Colorref) -> Hbrush;
    fn DeleteObject(ho: Hgdiobj) -> Bool;
    fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: Hbrush) -> i32;
    fn CreatePen(style: i32, width: i32, color: Colorref) -> Hgdiobj;
    fn SelectObject(hdc: Hdc, h: Hgdiobj) -> Hgdiobj;
    fn MoveToEx(hdc: Hdc, x: i32, y: i32, lppt: *mut Point) -> Bool;
    fn LineTo(hdc: Hdc, x: i32, y: i32) -> Bool;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    fn GetTickCount64() -> u64;
}

fn main() {
    unsafe {
        if let Err(message) = run() {
            message_box(0, &message, "TypingPet");
        }
    }
}

unsafe fn run() -> Result<(), String> {
    debug_assert_eq!(SOURCE_ASSET_SIZE, WINDOW_SIZE * SOURCE_TO_WINDOW_SCALE);
    debug_assert_eq!(PLACEHOLDER_DESIGN_SIZE, WINDOW_SIZE * 2);

    let settings_path = prepare_runtime_config()?;
    let _ = SETTINGS_PATH.set(settings_path.clone());

    let instance = GetModuleHandleW(null());
    if instance == 0 {
        return Err("TypingPet이 시작 준비를 못 했어요.".to_string());
    }

    let class_name = wide(CLASS_NAME);
    let window_title = wide(WINDOW_TITLE);
    let wnd_class = WndClassW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfn_wnd_proc: Some(wnd_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: instance,
        h_icon: 0,
        h_cursor: 0,
        hbr_background: 0,
        lpsz_menu_name: null(),
        lpsz_class_name: class_name.as_ptr(),
    };

    if RegisterClassW(&wnd_class) == 0 {
        return Err("창 클래스를 만들 수 없어요.".to_string());
    }

    let (x, y) = read_saved_position(&settings_path).unwrap_or_else(|| initial_position());
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_APPWINDOW,
        class_name.as_ptr(),
        window_title.as_ptr(),
        WS_POPUP,
        x,
        y,
        WINDOW_SIZE,
        WINDOW_SIZE,
        0,
        0,
        instance,
        null_mut(),
    );

    if hwnd == 0 {
        return Err("작은 창을 띄울 수 없어요.".to_string());
    }

    MAIN_HWND.store(hwnd, Ordering::SeqCst);
    SetLayeredWindowAttributes(hwnd, TRANSPARENT_COLOR, 255, LWA_COLORKEY);
    SetWindowPos(
        hwnd,
        -1,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
    );
    SetTimer(hwnd, TIMER_ID, TIMER_MS, null());

    let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), instance, 0);
    if hook == 0 {
        DestroyWindow(hwnd);
        return Err("키보드 반응을 준비하지 못했어요.".to_string());
    }

    ShowWindow(hwnd, SW_SHOW);
    UpdateWindow(hwnd);

    let mut msg: Msg = zeroed();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    UnhookWindowsHookEx(hook);
    Ok(())
}

unsafe extern "system" fn keyboard_proc(code: i32, w_param: Wparam, _l_param: Lparam) -> Lresult {
    if code >= 0 && (w_param == WM_KEYDOWN || w_param == WM_SYSKEYDOWN) {
        let now = GetTickCount64();
        record_key_pulse(now);

        let hwnd = MAIN_HWND.load(Ordering::Relaxed);
        if hwnd != 0 {
            PostMessageW(hwnd, WM_KEY_PULSE, 0, 0);
        }
    }

    CallNextHookEx(0, code, w_param, _l_param)
}

unsafe extern "system" fn wnd_proc(
    hwnd: Hwnd,
    msg: Uint,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    match msg {
        WM_NCHITTEST => hit_test(hwnd, l_param),
        WM_LBUTTONDOWN => {
            let x = loword_signed(l_param as usize as u32) as i32;
            let y = hiword_signed(l_param as usize as u32) as i32;
            if is_close_button(x, y) {
                DestroyWindow(hwnd);
                return 0;
            }
            if is_settings_button(x, y) {
                message_box(
                    hwnd,
                    "설정창은 P5에서 만나요.\n지금은 P0 기술 검증 중이에요.",
                    "TypingPet",
                );
                return 0;
            }
            0
        }
        WM_KEY_PULSE => {
            InvalidateRect(hwnd, null(), 0);
            0
        }
        WM_TIMER => {
            if w_param == TIMER_ID {
                update_hover(hwnd);
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            save_current_position(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

unsafe fn hit_test(hwnd: Hwnd, l_param: Lparam) -> Lresult {
    let mut pt = Point {
        x: loword_signed(l_param as usize as u32) as i32,
        y: hiword_signed(l_param as usize as u32) as i32,
    };
    ScreenToClient(hwnd, &mut pt);

    if is_settings_button(pt.x, pt.y) || is_close_button(pt.x, pt.y) {
        return HTCLIENT;
    }

    if is_visible_drag_region(pt.x, pt.y) {
        return HTCAPTION;
    }

    HTTRANSPARENT
}

unsafe fn update_hover(hwnd: Hwnd) {
    let mut cursor = Point { x: 0, y: 0 };
    let mut rect: Rect = zeroed();
    if GetCursorPos(&mut cursor) == 0 || GetWindowRect(hwnd, &mut rect) == 0 {
        return;
    }

    let hovered = cursor.x >= rect.left
        && cursor.x < rect.right
        && cursor.y >= rect.top
        && cursor.y < rect.bottom;

    IS_HOVERED.store(hovered, Ordering::Relaxed);
}

unsafe fn paint(hwnd: Hwnd) {
    let mut ps: PaintStruct = zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);

    let background = CreateSolidBrush(TRANSPARENT_COLOR);
    fill(hdc, background, 0, 0, WINDOW_SIZE, WINDOW_SIZE);
    DeleteObject(background);

    let frame = current_frame();
    draw_keyboard(hdc, frame);
    draw_cat(hdc, frame);

    if IS_HOVERED.load(Ordering::Relaxed) {
        draw_hover_buttons(hdc);
    }

    EndPaint(hwnd, &ps);
}

#[derive(Clone, Copy)]
enum Frame {
    Idle,
    PressLeft,
    PressRight,
    NodLeft,
    NodRight,
    SleepIn,
    SleepOut,
}

unsafe fn current_frame() -> Frame {
    let now = GetTickCount64();
    let last = LAST_TYPED_AT_MS.load(Ordering::Relaxed);

    if last == 0 {
        return Frame::Idle;
    }

    let elapsed = now.saturating_sub(last);
    if elapsed < 700 {
        let press_hold_ms = if recent_key_count_2s(now) >= FAST_TYPING_THRESHOLD {
            FAST_PRESS_HOLD_MS
        } else {
            NORMAL_PRESS_HOLD_MS
        };

        if elapsed >= press_hold_ms {
            return Frame::Idle;
        }

        if KEY_PULSE_COUNT.load(Ordering::Relaxed) % 2 == 1 {
            Frame::PressLeft
        } else {
            Frame::PressRight
        }
    } else if elapsed >= 40_000 {
        if (now / 1_000) % 2 == 0 {
            Frame::SleepIn
        } else {
            Frame::SleepOut
        }
    } else if elapsed >= 20_000 {
        if (now / 800) % 2 == 0 {
            Frame::NodLeft
        } else {
            Frame::NodRight
        }
    } else {
        Frame::Idle
    }
}

fn record_key_pulse(now_ms: u64) {
    LAST_TYPED_AT_MS.store(now_ms, Ordering::Relaxed);
    KEY_PULSE_COUNT.fetch_add(1, Ordering::Relaxed);

    let index = RECENT_KEY_WRITE_INDEX.fetch_add(1, Ordering::Relaxed) as usize;
    let slot = index % RECENT_KEY_BUFFER_SIZE;
    RECENT_KEY_TIMES_MS[slot].store(now_ms, Ordering::Relaxed);
}

fn recent_key_count_2s(now_ms: u64) -> usize {
    RECENT_KEY_TIMES_MS
        .iter()
        .filter(|timestamp| {
            let typed_at = timestamp.load(Ordering::Relaxed);
            typed_at != 0 && now_ms.saturating_sub(typed_at) <= RECENT_KEY_WINDOW_MS
        })
        .count()
}

unsafe fn draw_cat(hdc: Hdc, frame: Frame) {
    let black = CreateSolidBrush(rgb(20, 22, 26));
    let shadow = CreateSolidBrush(rgb(38, 42, 48));
    let eye = CreateSolidBrush(rgb(232, 238, 226));
    let nose = CreateSolidBrush(rgb(235, 120, 150));
    let bubble = CreateSolidBrush(rgb(180, 230, 255));
    let blush = CreateSolidBrush(rgb(74, 55, 66));

    match frame {
        Frame::SleepIn | Frame::SleepOut => {
            fill_asset(hdc, black, 68, 148, 168, 192);
            fill_asset(hdc, shadow, 84, 160, 164, 186);
            fill_asset(hdc, black, 48, 136, 100, 184);
            fill_asset(hdc, black, 56, 124, 68, 140);
            fill_asset(hdc, black, 84, 124, 96, 140);
            fill_asset(hdc, eye, 62, 158, 76, 164);
            fill_asset(hdc, nose, 84, 168, 92, 176);
            if matches!(frame, Frame::SleepIn) {
                fill_asset(hdc, bubble, 96, 156, 108, 168);
            } else {
                fill_asset(hdc, bubble, 96, 148, 116, 168);
            }
            fill_asset(hdc, blush, 66, 170, 78, 176);
            fill_asset(hdc, black, 166, 164, 192, 180);
            draw_line_asset(hdc, rgb(20, 22, 26), 186, 172, 196, 166);
        }
        _ => {
            let head_shift = match frame {
                Frame::NodLeft => -8,
                Frame::NodRight => 8,
                _ => 0,
            };
            fill_asset(hdc, black, 96, 112, 160, 182);
            fill_asset(hdc, shadow, 108, 132, 152, 178);
            fill_asset(hdc, black, 92 + head_shift, 68, 164 + head_shift, 128);
            fill_asset(hdc, black, 100 + head_shift, 52, 116 + head_shift, 76);
            fill_asset(hdc, black, 140 + head_shift, 52, 156 + head_shift, 76);
            fill_asset(hdc, black, 160, 132, 188, 176);
            fill_asset(hdc, black, 176, 168, 192, 184);

            if matches!(frame, Frame::NodLeft | Frame::NodRight) {
                fill_asset(hdc, eye, 110 + head_shift, 98, 126 + head_shift, 104);
                fill_asset(hdc, eye, 136 + head_shift, 98, 152 + head_shift, 104);
            } else {
                fill_asset(hdc, eye, 112 + head_shift, 92, 124 + head_shift, 104);
                fill_asset(hdc, eye, 140 + head_shift, 92, 152 + head_shift, 104);
            }
            fill_asset(hdc, nose, 130 + head_shift, 108, 138 + head_shift, 116);
            fill_asset(hdc, blush, 108 + head_shift, 114, 120 + head_shift, 120);
            fill_asset(hdc, blush, 148 + head_shift, 114, 160 + head_shift, 120);
            draw_line_asset(
                hdc,
                rgb(232, 238, 226),
                106 + head_shift,
                108,
                92 + head_shift,
                104,
            );
            draw_line_asset(
                hdc,
                rgb(232, 238, 226),
                106 + head_shift,
                116,
                92 + head_shift,
                118,
            );
            draw_line_asset(
                hdc,
                rgb(232, 238, 226),
                158 + head_shift,
                108,
                172 + head_shift,
                104,
            );
            draw_line_asset(
                hdc,
                rgb(232, 238, 226),
                158 + head_shift,
                116,
                172 + head_shift,
                118,
            );

            let left_paw_y = if matches!(frame, Frame::PressLeft) {
                176
            } else {
                164
            };
            let right_paw_y = if matches!(frame, Frame::PressRight) {
                176
            } else {
                164
            };
            fill_asset(hdc, black, 84, left_paw_y, 112, left_paw_y + 20);
            fill_asset(hdc, black, 144, right_paw_y, 172, right_paw_y + 20);
            fill_asset(hdc, shadow, 92, left_paw_y + 4, 108, left_paw_y + 10);
            fill_asset(hdc, shadow, 148, right_paw_y + 4, 164, right_paw_y + 10);
        }
    }

    DeleteObject(black);
    DeleteObject(shadow);
    DeleteObject(eye);
    DeleteObject(nose);
    DeleteObject(bubble);
    DeleteObject(blush);
}

unsafe fn draw_keyboard(hdc: Hdc, frame: Frame) {
    let board = CreateSolidBrush(rgb(218, 126, 103));
    let shadow = CreateSolidBrush(rgb(154, 82, 78));
    let button = CreateSolidBrush(rgb(252, 168, 140));
    let button_pressed = CreateSolidBrush(rgb(205, 102, 102));
    let button_shine = CreateSolidBrush(rgb(255, 210, 188));
    let button_shadow = CreateSolidBrush(rgb(125, 78, 82));
    let divider = CreateSolidBrush(rgb(120, 76, 78));

    let (left_pressed, right_pressed) = keyboard_press_state(frame);

    fill_asset(hdc, shadow, 64, 220, 204, 230);
    fill_asset(hdc, board, 60, 190, 208, 224);
    fill_asset(hdc, divider, 131, 184, 137, 218);

    draw_keyboard_button(
        hdc,
        button,
        button_pressed,
        button_shine,
        button_shadow,
        72,
        182,
        left_pressed,
    );
    draw_keyboard_button(
        hdc,
        button,
        button_pressed,
        button_shine,
        button_shadow,
        140,
        182,
        right_pressed,
    );

    DeleteObject(board);
    DeleteObject(shadow);
    DeleteObject(button);
    DeleteObject(button_pressed);
    DeleteObject(button_shine);
    DeleteObject(button_shadow);
    DeleteObject(divider);
}

unsafe fn draw_keyboard_button(
    hdc: Hdc,
    button: Hbrush,
    pressed: Hbrush,
    shine: Hbrush,
    shadow: Hbrush,
    x: i32,
    y: i32,
    is_pressed: bool,
) {
    let drop = if is_pressed { 8 } else { 0 };
    let face = if is_pressed { pressed } else { button };

    fill_asset(hdc, shadow, x + 4, y + 24, x + 56, y + 34);
    fill_asset(hdc, face, x, y + drop, x + 56, y + 30);

    if is_pressed {
        fill_asset(hdc, shine, x + 10, y + drop + 8, x + 24, y + drop + 12);
    } else {
        fill_asset(hdc, shine, x + 8, y + 6, x + 28, y + 12);
        fill_asset(hdc, shine, x + 36, y + 8, x + 44, y + 14);
    }
}

fn keyboard_press_state(frame: Frame) -> (bool, bool) {
    match frame {
        Frame::PressLeft => (true, false),
        Frame::PressRight => (false, true),
        _ => (false, false),
    }
}

unsafe fn draw_hover_buttons(hdc: Hdc) {
    let button = CreateSolidBrush(rgb(42, 45, 50));
    let accent = CreateSolidBrush(rgb(220, 225, 230));

    fill(hdc, button, 88, 0, 108, 20);
    fill(hdc, button, 108, 0, 128, 20);

    fill(hdc, accent, 94, 5, 102, 7);
    fill(hdc, accent, 94, 9, 102, 11);
    fill(hdc, accent, 94, 13, 102, 15);

    draw_line(hdc, rgb(240, 245, 250), 114, 6, 122, 14);
    draw_line(hdc, rgb(240, 245, 250), 122, 6, 114, 14);

    DeleteObject(button);
    DeleteObject(accent);
}

unsafe fn fill_asset(hdc: Hdc, brush: Hbrush, left: i32, top: i32, right: i32, bottom: i32) {
    let left = placeholder_design_to_source(left);
    let top = placeholder_design_to_source(top);
    let right = placeholder_design_to_source(right);
    let bottom = placeholder_design_to_source(bottom);

    fill(
        hdc,
        brush,
        source_to_window_floor(left),
        source_to_window_floor(top),
        source_to_window_ceil(right),
        source_to_window_ceil(bottom),
    );
}

unsafe fn fill(hdc: Hdc, brush: Hbrush, left: i32, top: i32, right: i32, bottom: i32) {
    let rect = Rect {
        left,
        top,
        right,
        bottom,
    };
    FillRect(hdc, &rect, brush);
}

unsafe fn draw_line_asset(hdc: Hdc, color: Colorref, x1: i32, y1: i32, x2: i32, y2: i32) {
    let x1 = placeholder_design_to_source(x1);
    let y1 = placeholder_design_to_source(y1);
    let x2 = placeholder_design_to_source(x2);
    let y2 = placeholder_design_to_source(y2);

    draw_line(
        hdc,
        color,
        source_to_window_floor(x1),
        source_to_window_floor(y1),
        source_to_window_floor(x2),
        source_to_window_floor(y2),
    );
}

unsafe fn draw_line(hdc: Hdc, color: Colorref, x1: i32, y1: i32, x2: i32, y2: i32) {
    let pen = CreatePen(0, 2, color);
    let old = SelectObject(hdc, pen);
    MoveToEx(hdc, x1, y1, null_mut());
    LineTo(hdc, x2, y2);
    SelectObject(hdc, old);
    DeleteObject(pen);
}

fn placeholder_design_to_source(value: i32) -> i32 {
    value * SOURCE_ASSET_SIZE / PLACEHOLDER_DESIGN_SIZE
}

fn source_to_window_floor(value: i32) -> i32 {
    value * WINDOW_SIZE / SOURCE_ASSET_SIZE
}

fn source_to_window_ceil(value: i32) -> i32 {
    (value * WINDOW_SIZE + SOURCE_ASSET_SIZE - 1) / SOURCE_ASSET_SIZE
}

fn is_settings_button(x: i32, y: i32) -> bool {
    (88..108).contains(&x) && (0..20).contains(&y)
}

fn is_close_button(x: i32, y: i32) -> bool {
    (108..128).contains(&x) && (0..20).contains(&y)
}

fn is_visible_drag_region(x: i32, y: i32) -> bool {
    let in_cat = (24..98).contains(&x) && (24..98).contains(&y);
    let in_keyboard = (30..104).contains(&x) && (90..112).contains(&y);
    in_cat || in_keyboard
}

unsafe fn initial_position() -> (i32, i32) {
    let mut work_area: Rect = zeroed();
    let ok = SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        &mut work_area as *mut Rect as *mut c_void,
        0,
    );

    if ok != 0 {
        (
            work_area.right - WINDOW_SIZE - 24,
            work_area.bottom - WINDOW_SIZE - 24,
        )
    } else {
        (100, 100)
    }
}

fn prepare_runtime_config() -> Result<PathBuf, String> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .ok_or_else(|| "TypingPet.exe 위치를 찾지 못했어요.".to_string())?;

    ensure_writable(&exe_dir)?;

    let config_dir = exe_dir.join("config");
    fs::create_dir_all(&config_dir).map_err(|_| cannot_save_message())?;

    ensure_writable(&config_dir)?;

    Ok(config_dir.join("settings.json"))
}

fn ensure_writable(dir: &Path) -> Result<(), String> {
    let probe = dir.join(".typingpet_write_test");
    match fs::File::create(&probe).and_then(|mut file| file.write_all(b"ok")) {
        Ok(()) => {
            let _ = fs::remove_file(probe);
            Ok(())
        }
        Err(_) => Err(cannot_save_message()),
    }
}

fn cannot_save_message() -> String {
    "여기엔 저장할 수 없어요.\nTypingPet.exe를 쓰기 가능한 폴더로 옮긴 뒤 다시 실행해주세요."
        .to_string()
}

fn read_saved_position(settings_path: &Path) -> Option<(i32, i32)> {
    let text = fs::read_to_string(settings_path).ok()?;
    let x = json_i32_after(&text, "\"mainWindow\"", "\"x\"")?;
    let y = json_i32_after(&text, "\"mainWindow\"", "\"y\"")?;
    if is_position_visible(x, y) {
        Some((x, y))
    } else {
        None
    }
}

fn json_i32_after(text: &str, section: &str, key: &str) -> Option<i32> {
    let section_index = text.find(section)?;
    let tail = &text[section_index..];
    let key_index = tail.find(key)?;
    let after_key = &tail[key_index + key.len()..];
    let colon_index = after_key.find(':')?;
    let after_colon = after_key[colon_index + 1..].trim_start();

    if after_colon.starts_with("null") {
        return None;
    }

    let number_len = after_colon
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '-')
        .count();
    if number_len == 0 {
        return None;
    }

    after_colon[..number_len].parse().ok()
}

fn is_position_visible(x: i32, y: i32) -> bool {
    unsafe {
        let mut work_area: Rect = zeroed();
        let ok = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut work_area as *mut Rect as *mut c_void,
            0,
        );

        if ok == 0 {
            return true;
        }

        x >= work_area.left - WINDOW_SIZE
            && y >= work_area.top - WINDOW_SIZE
            && x <= work_area.right
            && y <= work_area.bottom
    }
}

unsafe fn save_current_position(hwnd: Hwnd) {
    let Some(settings_path) = SETTINGS_PATH.get() else {
        return;
    };

    let mut rect: Rect = zeroed();
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return;
    }

    let settings = format!(
        concat!(
            "{{\n",
            "  \"schemaVersion\": 1,\n",
            "  \"selectedAnimal\": \"cat\",\n",
            "  \"useUserAssets\": false,\n",
            "  \"mainWindow\": {{\n",
            "    \"x\": {},\n",
            "    \"y\": {}\n",
            "  }},\n",
            "  \"settingsWindow\": {{\n",
            "    \"x\": null,\n",
            "    \"y\": null\n",
            "  }},\n",
            "  \"apiProvider\": \"replicate\",\n",
            "  \"fastTypingEffectEnabled\": false\n",
            "}}\n"
        ),
        rect.left, rect.top
    );

    let tmp_path = settings_path.with_extension("json.tmp");
    if fs::write(&tmp_path, settings).is_ok() {
        if fs::rename(&tmp_path, settings_path).is_err() {
            let _ = fs::remove_file(settings_path);
            let _ = fs::rename(&tmp_path, settings_path);
        }
    }
}

unsafe fn message_box(hwnd: Hwnd, text: &str, title: &str) {
    let text = wide(text);
    let title = wide(title);
    MessageBoxW(
        hwnd,
        text.as_ptr(),
        title.as_ptr(),
        MB_OK | MB_ICONINFORMATION,
    );
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

fn rgb(r: u8, g: u8, b: u8) -> Colorref {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn loword_signed(value: u32) -> i16 {
    (value & 0xffff) as u16 as i16
}

fn hiword_signed(value: u32) -> i16 {
    ((value >> 16) & 0xffff) as u16 as i16
}
