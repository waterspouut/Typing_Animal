#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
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
type GpStatus = u32;
type GpImage = c_void;
type GpGraphics = c_void;
type GpBitmap = c_void;
type GpBrush = c_void;
type GpPen = c_void;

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
const SWP_NOACTIVATE: Uint = 0x0010;
const SWP_SHOWWINDOW: Uint = 0x0040;

const WM_DESTROY: Uint = 0x0002;
const WM_ERASEBKGND: Uint = 0x0014;
const WM_PAINT: Uint = 0x000f;
const WM_TIMER: Uint = 0x0113;
const WM_LBUTTONDOWN: Uint = 0x0201;
const WM_NCHITTEST: Uint = 0x0084;
const WM_SETICON: Uint = 0x0080;
const WM_KEY_PULSE: Uint = 0x8000 + 1;
const WM_KEYDOWN: Wparam = 0x0100;
const WM_SYSKEYDOWN: Wparam = 0x0104;
const ICON_SMALL: Wparam = 0;
const ICON_BIG: Wparam = 1;

const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;
const ULW_ALPHA: Dword = 0x0000_0002;

const HTTRANSPARENT: Lresult = -1;
const HTCLIENT: Lresult = 1;
const HTCAPTION: Lresult = 2;

const WH_KEYBOARD_LL: i32 = 13;
const TIMER_ID: usize = 1;
const TIMER_MS: Uint = 50;
const RECENT_KEY_WINDOW_MS: u64 = 2_000;
const RECENT_KEY_BUFFER_SIZE: usize = 64;
const FRAME_COUNT: usize = 7;
const FAST_TYPING_THRESHOLD: usize = 10;
const NORMAL_PRESS_HOLD_MS: u64 = 130;
const FAST_PRESS_HOLD_MS: u64 = 90;
const IDI_APPLICATION: usize = 32512;
const IDC_ARROW: usize = 32512;
const IMAGE_ICON: Uint = 1;
const LR_LOADFROMFILE: Uint = 0x0010;
const GDIPLUS_OK: GpStatus = 0;
const INTERPOLATION_MODE_NEAREST_NEIGHBOR: i32 = 5;
const PIXEL_OFFSET_MODE_HALF: i32 = 4;
const COMPOSITING_QUALITY_HIGH_SPEED: i32 = 1;
const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000e_200b;
const UNIT_PIXEL: i32 = 2;
const BI_RGB: Dword = 0;
const DIB_RGB_COLORS: Uint = 0;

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
static LAST_VISUAL_FRAME_INDEX: AtomicU64 = AtomicU64::new(u64::MAX);
static SETTINGS_PATH: OnceLock<PathBuf> = OnceLock::new();
static ASSET_CACHE: OnceLock<Option<AssetSet>> = OnceLock::new();

const REQUIRED_FRAME_FILES: [&str; FRAME_COUNT] = [
    "idle.png",
    "press_left.png",
    "press_right.png",
    "nod_off_1.png",
    "nod_off_2.png",
    "sleep_1.png",
    "sleep_2.png",
];

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: Long,
    y: Long,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Size {
    cx: Long,
    cy: Long,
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

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: Bool,
    suppress_external_codecs: Bool,
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: Dword,
    bi_width: Long,
    bi_height: Long,
    bi_planes: Word,
    bi_bit_count: Word,
    bi_compression: Dword,
    bi_size_image: Dword,
    bi_x_pels_per_meter: Long,
    bi_y_pels_per_meter: Long,
    bi_clr_used: Dword,
    bi_clr_important: Dword,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [Dword; 1],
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
    fn SetWindowPos(
        hwnd: Hwnd,
        hwnd_insert_after: Hwnd,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: Uint,
    ) -> Bool;
    fn UpdateLayeredWindow(
        hwnd: Hwnd,
        hdc_dst: Hdc,
        ppt_dst: *const Point,
        psize: *const Size,
        hdc_src: Hdc,
        ppt_src: *const Point,
        cr_key: Colorref,
        pblend: *const BlendFunction,
        dw_flags: Dword,
    ) -> Bool;
    fn GetDC(hwnd: Hwnd) -> Hdc;
    fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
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
    fn SendMessageW(hwnd: Hwnd, msg: Uint, w_param: Wparam, l_param: Lparam) -> Lresult;
    fn BeginPaint(hwnd: Hwnd, lp_paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, lp_paint: *const PaintStruct) -> Bool;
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
    fn LoadIconW(h_instance: Hinstance, lp_icon_name: *const u16) -> Hicon;
    fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: *const u16) -> Hcursor;
    fn LoadImageW(
        hinst: Hinstance,
        name: *const u16,
        image_type: Uint,
        cx: i32,
        cy: i32,
        fu_load: Uint,
    ) -> isize;
    fn SetProcessDPIAware() -> Bool;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: Colorref) -> Hbrush;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn CreateDIBSection(
        hdc: Hdc,
        pbmi: *const BitmapInfo,
        usage: Uint,
        ppv_bits: *mut *mut c_void,
        h_section: isize,
        offset: Dword,
    ) -> Hgdiobj;
    fn DeleteDC(hdc: Hdc) -> Bool;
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

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> GpStatus;
    fn GdiplusShutdown(token: usize);
    fn GdipLoadImageFromFile(filename: *const u16, image: *mut *mut GpImage) -> GpStatus;
    fn GdipDisposeImage(image: *mut GpImage) -> GpStatus;
    fn GdipGetImageWidth(image: *mut GpImage, width: *mut u32) -> GpStatus;
    fn GdipGetImageHeight(image: *mut GpImage, height: *mut u32) -> GpStatus;
    fn GdipCreateFromHDC(hdc: Hdc, graphics: *mut *mut GpGraphics) -> GpStatus;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut GpBitmap,
    ) -> GpStatus;
    fn GdipGetImageGraphicsContext(
        image: *mut GpBitmap,
        graphics: *mut *mut GpGraphics,
    ) -> GpStatus;
    fn GdipGraphicsClear(graphics: *mut GpGraphics, color: u32) -> GpStatus;
    fn GdipDeleteGraphics(graphics: *mut GpGraphics) -> GpStatus;
    fn GdipSetInterpolationMode(graphics: *mut GpGraphics, interpolation_mode: i32) -> GpStatus;
    fn GdipSetPixelOffsetMode(graphics: *mut GpGraphics, pixel_offset_mode: i32) -> GpStatus;
    fn GdipSetCompositingQuality(graphics: *mut GpGraphics, compositing_quality: i32) -> GpStatus;
    fn GdipCreateSolidFill(color: u32, brush: *mut *mut GpBrush) -> GpStatus;
    fn GdipDeleteBrush(brush: *mut GpBrush) -> GpStatus;
    fn GdipFillRectangleI(
        graphics: *mut GpGraphics,
        brush: *mut GpBrush,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> GpStatus;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut *mut GpPen) -> GpStatus;
    fn GdipDeletePen(pen: *mut GpPen) -> GpStatus;
    fn GdipDrawLineI(
        graphics: *mut GpGraphics,
        pen: *mut GpPen,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    ) -> GpStatus;
    fn GdipDrawImageRectI(
        graphics: *mut GpGraphics,
        image: *mut GpImage,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> GpStatus;
}

struct GdiplusSession {
    token: usize,
}

impl Drop for GdiplusSession {
    fn drop(&mut self) {
        unsafe {
            GdiplusShutdown(self.token);
        }
    }
}

struct PngFrame {
    image: *mut GpImage,
}

unsafe impl Send for PngFrame {}
unsafe impl Sync for PngFrame {}

impl Drop for PngFrame {
    fn drop(&mut self) {
        unsafe {
            if !self.image.is_null() {
                GdipDisposeImage(self.image);
            }
        }
    }
}

struct AssetSet {
    animal: String,
    frames: Vec<PngFrame>,
}

unsafe impl Send for AssetSet {}
unsafe impl Sync for AssetSet {}

impl PngFrame {
    unsafe fn load(path: &Path) -> Result<Self, String> {
        let path = wide_path(path);
        let mut image: *mut GpImage = null_mut();
        let status = GdipLoadImageFromFile(path.as_ptr(), &mut image);

        if status != GDIPLUS_OK || image.is_null() {
            return Err("PNG를 읽을 수 없어요.".to_string());
        }

        let frame = PngFrame { image };
        let (width, height) = frame.dimensions()?;
        if width != SOURCE_ASSET_SIZE as u32 || height != SOURCE_ASSET_SIZE as u32 {
            return Err("512x512 PNG가 아니에요.".to_string());
        }

        Ok(frame)
    }

    unsafe fn dimensions(&self) -> Result<(u32, u32), String> {
        let mut width = 0u32;
        let mut height = 0u32;

        if GdipGetImageWidth(self.image, &mut width) != GDIPLUS_OK
            || GdipGetImageHeight(self.image, &mut height) != GDIPLUS_OK
        {
            return Err("PNG 크기를 확인하지 못했어요.".to_string());
        }

        Ok((width, height))
    }

    unsafe fn draw(&self, hdc: Hdc) -> Result<(), String> {
        let mut graphics: *mut GpGraphics = null_mut();
        if GdipCreateFromHDC(hdc, &mut graphics) != GDIPLUS_OK || graphics.is_null() {
            return Err("이미지를 그릴 준비를 못 했어요.".to_string());
        }

        GdipSetInterpolationMode(graphics, INTERPOLATION_MODE_NEAREST_NEIGHBOR);
        GdipSetPixelOffsetMode(graphics, PIXEL_OFFSET_MODE_HALF);
        GdipSetCompositingQuality(graphics, COMPOSITING_QUALITY_HIGH_SPEED);

        let status = GdipDrawImageRectI(graphics, self.image, 0, 0, WINDOW_SIZE, WINDOW_SIZE);
        GdipDeleteGraphics(graphics);

        if status == GDIPLUS_OK {
            Ok(())
        } else {
            Err("이미지를 그리지 못했어요.".to_string())
        }
    }

    unsafe fn draw_to_graphics(&self, graphics: *mut GpGraphics) -> Result<(), String> {
        GdipSetInterpolationMode(graphics, INTERPOLATION_MODE_NEAREST_NEIGHBOR);
        GdipSetPixelOffsetMode(graphics, PIXEL_OFFSET_MODE_HALF);
        GdipSetCompositingQuality(graphics, COMPOSITING_QUALITY_HIGH_SPEED);

        let status = GdipDrawImageRectI(graphics, self.image, 0, 0, WINDOW_SIZE, WINDOW_SIZE);
        if status == GDIPLUS_OK {
            Ok(())
        } else {
            Err("이미지를 그리지 못했어요.".to_string())
        }
    }
}

impl AssetSet {
    unsafe fn load(animal: String, dir: &Path) -> Result<Self, String> {
        let mut frames = Vec::with_capacity(FRAME_COUNT);

        for file_name in REQUIRED_FRAME_FILES {
            frames.push(PngFrame::load(&dir.join(file_name))?);
        }

        Ok(AssetSet { animal, frames })
    }

    unsafe fn draw(&self, hdc: Hdc, frame: Frame) -> Result<(), String> {
        let _ = &self.animal;
        let frame = self
            .frames
            .get(frame.asset_index())
            .or_else(|| self.frames.first())
            .ok_or_else(|| "표시할 에셋이 없어요.".to_string())?;

        frame.draw(hdc)
    }

    unsafe fn draw_to_graphics(
        &self,
        graphics: *mut GpGraphics,
        frame: Frame,
    ) -> Result<(), String> {
        let _ = &self.animal;
        let frame = self
            .frames
            .get(frame.asset_index())
            .or_else(|| self.frames.first())
            .ok_or_else(|| "표시할 에셋이 없어요.".to_string())?;

        frame.draw_to_graphics(graphics)
    }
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
    let _ = SetProcessDPIAware();

    let settings_path = prepare_runtime_config()?;
    let _ = SETTINGS_PATH.set(settings_path.clone());
    let _gdiplus = start_gdiplus()?;
    let _ = ASSET_CACHE.set(load_asset_cache(&settings_path));

    let instance = GetModuleHandleW(null());
    if instance == 0 {
        return Err("TypingPet이 시작 준비를 못 했어요.".to_string());
    }

    let class_name = wide(CLASS_NAME);
    let window_title = wide(WINDOW_TITLE);
    let class_icon = load_app_icon_or_default(32);
    let wnd_class = WndClassW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfn_wnd_proc: Some(wnd_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: instance,
        h_icon: class_icon,
        h_cursor: LoadCursorW(0, IDC_ARROW as *const u16),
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
    apply_window_icons(hwnd);
    keep_window_topmost(hwnd, SWP_SHOWWINDOW);
    render_layered_window(hwnd);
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

unsafe fn apply_window_icons(hwnd: Hwnd) {
    SendMessageW(
        hwnd,
        WM_SETICON,
        ICON_SMALL,
        load_app_icon_or_default(16) as Lparam,
    );
    SendMessageW(
        hwnd,
        WM_SETICON,
        ICON_BIG,
        load_app_icon_or_default(32) as Lparam,
    );
}

unsafe fn load_app_icon_or_default(size: i32) -> Hicon {
    if let Some(path) = find_app_icon_path() {
        let path = wide_path(&path);
        let icon = LoadImageW(0, path.as_ptr(), IMAGE_ICON, size, size, LR_LOADFROMFILE) as Hicon;
        if icon != 0 {
            return icon;
        }
    }

    LoadIconW(0, IDI_APPLICATION as *const u16)
}

fn find_app_icon_path() -> Option<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(exe_dir.join("resources").join("app.ico"));

            if let Some(project_root) = exe_dir.parent().and_then(Path::parent) {
                candidates.push(project_root.join("resources").join("app.ico"));
            }
        }
    }

    if let Ok(current_dir) = std::env::current_dir() {
        candidates.push(current_dir.join("resources").join("app.ico"));
    }

    candidates.into_iter().find(|path| path.is_file())
}

unsafe fn start_gdiplus() -> Result<GdiplusSession, String> {
    let input = GdiplusStartupInput {
        gdiplus_version: 1,
        debug_event_callback: null_mut(),
        suppress_background_thread: 0,
        suppress_external_codecs: 0,
    };
    let mut token = 0usize;
    let status = GdiplusStartup(&mut token, &input, null_mut());

    if status == GDIPLUS_OK && token != 0 {
        Ok(GdiplusSession { token })
    } else {
        Err("이미지를 준비하지 못했어요.".to_string())
    }
}

unsafe fn load_asset_cache(settings_path: &Path) -> Option<AssetSet> {
    let selected = read_selected_animal(settings_path);
    let mut animals = Vec::new();

    if let Some(animal) = selected {
        push_unique_animal(&mut animals, animal);
    }

    for animal in ["cat", "dog", "hedgehog"] {
        push_unique_animal(&mut animals, animal.to_string());
    }

    let assets_root = find_assets_root()?;
    for animal in animals {
        let dir = assets_root.join(&animal);
        if let Ok(asset_set) = AssetSet::load(animal, &dir) {
            return Some(asset_set);
        }
    }

    None
}

fn push_unique_animal(animals: &mut Vec<String>, animal: String) {
    let animal = animal.trim().to_ascii_lowercase();
    if animal.is_empty() {
        return;
    }

    if !animals.iter().any(|existing| existing == &animal) {
        animals.push(animal);
    }
}

fn find_assets_root() -> Option<PathBuf> {
    runtime_root_candidates()
        .into_iter()
        .map(|root| root.join("assets"))
        .find(|path| path.is_dir())
}

fn runtime_root_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            push_unique_path(&mut candidates, exe_dir.to_path_buf());

            if let Some(project_root) = exe_dir.parent().and_then(Path::parent) {
                push_unique_path(&mut candidates, project_root.to_path_buf());
            }
        }
    }

    if let Ok(current_dir) = std::env::current_dir() {
        push_unique_path(&mut candidates, current_dir);
    }

    candidates
}

fn push_unique_path(paths: &mut Vec<PathBuf>, path: PathBuf) {
    if !paths.iter().any(|existing| existing == &path) {
        paths.push(path);
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, w_param: Wparam, _l_param: Lparam) -> Lresult {
    if code >= 0 && (w_param == WM_KEYDOWN || w_param == WM_SYSKEYDOWN) {
        let pulse = KeyboardPulse {
            occurred_at_ms: GetTickCount64(),
        };
        let event = record_key_pulse(pulse);

        let hwnd = MAIN_HWND.load(Ordering::Relaxed);
        if hwnd != 0 {
            post_typing_event(hwnd, event);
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
            render_layered_window(hwnd);
            0
        }
        WM_TIMER => {
            if w_param == TIMER_ID {
                keep_window_topmost(hwnd, SWP_NOACTIVATE);
                let hover_changed = update_hover(hwnd);
                let frame_changed = update_visual_frame_marker();
                if hover_changed || frame_changed {
                    render_layered_window(hwnd);
                }
            }
            0
        }
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_ERASEBKGND => 1,
        WM_DESTROY => {
            KillTimer(hwnd, TIMER_ID);
            save_current_position(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

unsafe fn keep_window_topmost(hwnd: Hwnd, extra_flags: Uint) {
    SetWindowPos(hwnd, -1, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | extra_flags);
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

unsafe fn update_hover(hwnd: Hwnd) -> bool {
    let mut cursor = Point { x: 0, y: 0 };
    let mut rect: Rect = zeroed();
    if GetCursorPos(&mut cursor) == 0 || GetWindowRect(hwnd, &mut rect) == 0 {
        return false;
    }

    let hovered = cursor.x >= rect.left
        && cursor.x < rect.right
        && cursor.y >= rect.top
        && cursor.y < rect.bottom;

    IS_HOVERED.swap(hovered, Ordering::Relaxed) != hovered
}

unsafe fn update_visual_frame_marker() -> bool {
    let frame_index = current_frame().asset_index() as u64;
    LAST_VISUAL_FRAME_INDEX.swap(frame_index, Ordering::Relaxed) != frame_index
}

unsafe fn paint(hwnd: Hwnd) {
    let mut ps: PaintStruct = zeroed();
    BeginPaint(hwnd, &mut ps);
    EndPaint(hwnd, &ps);
    render_layered_window(hwnd);
}

unsafe fn render_layered_window(hwnd: Hwnd) -> bool {
    let screen_hdc = GetDC(0);
    if screen_hdc == 0 {
        return false;
    }

    let buffer_hdc = CreateCompatibleDC(screen_hdc);
    if buffer_hdc == 0 {
        ReleaseDC(0, screen_hdc);
        return false;
    }

    let mut bits: *mut c_void = null_mut();
    let bitmap_info = BitmapInfo {
        bmi_header: BitmapInfoHeader {
            bi_size: std::mem::size_of::<BitmapInfoHeader>() as Dword,
            bi_width: WINDOW_SIZE,
            bi_height: -WINDOW_SIZE,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: BI_RGB,
            bi_size_image: (WINDOW_SIZE * WINDOW_SIZE * 4) as Dword,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0],
    };

    let bitmap = CreateDIBSection(screen_hdc, &bitmap_info, DIB_RGB_COLORS, &mut bits, 0, 0);

    if bitmap == 0 || bits.is_null() {
        DeleteDC(buffer_hdc);
        ReleaseDC(0, screen_hdc);
        return false;
    }

    let old_bitmap = SelectObject(buffer_hdc, bitmap);
    std::ptr::write_bytes(bits as *mut u8, 0, (WINDOW_SIZE * WINDOW_SIZE * 4) as usize);

    let frame = current_frame();
    let rendered_alpha = render_alpha_scene(bits as *mut u8, frame);
    if !rendered_alpha {
        paint_scene(buffer_hdc);
        color_key_to_alpha(bits as *mut u8);
    }

    let mut rect: Rect = zeroed();
    let destination = if GetWindowRect(hwnd, &mut rect) != 0 {
        Point {
            x: rect.left,
            y: rect.top,
        }
    } else {
        Point { x: 0, y: 0 }
    };
    let size = Size {
        cx: WINDOW_SIZE,
        cy: WINDOW_SIZE,
    };
    let source = Point { x: 0, y: 0 };
    let blend = BlendFunction {
        blend_op: AC_SRC_OVER,
        blend_flags: 0,
        source_constant_alpha: 255,
        alpha_format: AC_SRC_ALPHA,
    };

    let ok = UpdateLayeredWindow(
        hwnd,
        screen_hdc,
        &destination,
        &size,
        buffer_hdc,
        &source,
        0,
        &blend,
        ULW_ALPHA,
    ) != 0;

    SelectObject(buffer_hdc, old_bitmap);
    DeleteObject(bitmap);
    DeleteDC(buffer_hdc);
    ReleaseDC(0, screen_hdc);

    ok
}

unsafe fn render_alpha_scene(bits: *mut u8, frame: Frame) -> bool {
    let stride = WINDOW_SIZE * 4;
    let mut bitmap: *mut GpBitmap = null_mut();
    if GdipCreateBitmapFromScan0(
        WINDOW_SIZE,
        WINDOW_SIZE,
        stride,
        PIXEL_FORMAT_32BPP_PARGB,
        bits,
        &mut bitmap,
    ) != GDIPLUS_OK
        || bitmap.is_null()
    {
        return false;
    }

    let mut graphics: *mut GpGraphics = null_mut();
    let graphics_ok =
        GdipGetImageGraphicsContext(bitmap, &mut graphics) == GDIPLUS_OK && !graphics.is_null();
    if !graphics_ok {
        GdipDisposeImage(bitmap as *mut GpImage);
        return false;
    }

    GdipGraphicsClear(graphics, argb(0, 0, 0, 0));
    let rendered = draw_asset_frame_graphics(graphics, frame);
    if rendered && IS_HOVERED.load(Ordering::Relaxed) {
        draw_hover_buttons_alpha(graphics);
    }

    GdipDeleteGraphics(graphics);
    GdipDisposeImage(bitmap as *mut GpImage);
    rendered
}

unsafe fn color_key_to_alpha(bits: *mut u8) {
    let pixel_count = (WINDOW_SIZE * WINDOW_SIZE) as usize;
    for index in 0..pixel_count {
        let offset = index * 4;
        let b = *bits.add(offset);
        let g = *bits.add(offset + 1);
        let r = *bits.add(offset + 2);

        if r == 255 && g == 0 && b == 255 {
            *bits.add(offset) = 0;
            *bits.add(offset + 1) = 0;
            *bits.add(offset + 2) = 0;
            *bits.add(offset + 3) = 0;
        } else {
            *bits.add(offset + 3) = 255;
        }
    }
}

unsafe fn paint_scene(hdc: Hdc) {
    let background = CreateSolidBrush(TRANSPARENT_COLOR);
    fill(hdc, background, 0, 0, WINDOW_SIZE, WINDOW_SIZE);
    DeleteObject(background);

    let frame = current_frame();
    if !draw_asset_frame(hdc, frame) {
        draw_keyboard(hdc, frame);
        draw_cat(hdc, frame);
    }

    if IS_HOVERED.load(Ordering::Relaxed) {
        draw_hover_buttons(hdc);
    }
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

impl Frame {
    fn asset_index(self) -> usize {
        match self {
            Frame::Idle => 0,
            Frame::PressLeft => 1,
            Frame::PressRight => 2,
            Frame::NodLeft => 3,
            Frame::NodRight => 4,
            Frame::SleepIn => 5,
            Frame::SleepOut => 6,
        }
    }
}

unsafe fn draw_asset_frame(hdc: Hdc, frame: Frame) -> bool {
    let Some(Some(asset_set)) = ASSET_CACHE.get() else {
        return false;
    };

    asset_set.draw(hdc, frame).is_ok()
}

unsafe fn draw_asset_frame_graphics(graphics: *mut GpGraphics, frame: Frame) -> bool {
    let Some(Some(asset_set)) = ASSET_CACHE.get() else {
        return false;
    };

    asset_set.draw_to_graphics(graphics, frame).is_ok()
}

unsafe fn draw_hover_buttons_alpha(graphics: *mut GpGraphics) {
    fill_alpha(graphics, argb(255, 42, 45, 50), 88, 0, 20, 20);
    fill_alpha(graphics, argb(255, 42, 45, 50), 108, 0, 20, 20);

    fill_alpha(graphics, argb(255, 220, 225, 230), 94, 5, 8, 2);
    fill_alpha(graphics, argb(255, 220, 225, 230), 94, 9, 8, 2);
    fill_alpha(graphics, argb(255, 220, 225, 230), 94, 13, 8, 2);

    draw_line_alpha(graphics, argb(255, 240, 245, 250), 114, 6, 122, 14);
    draw_line_alpha(graphics, argb(255, 240, 245, 250), 122, 6, 114, 14);
}

unsafe fn fill_alpha(graphics: *mut GpGraphics, color: u32, x: i32, y: i32, w: i32, h: i32) {
    let mut brush: *mut GpBrush = null_mut();
    if GdipCreateSolidFill(color, &mut brush) == GDIPLUS_OK && !brush.is_null() {
        GdipFillRectangleI(graphics, brush, x, y, w, h);
        GdipDeleteBrush(brush);
    }
}

unsafe fn draw_line_alpha(
    graphics: *mut GpGraphics,
    color: u32,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) {
    let mut pen: *mut GpPen = null_mut();
    if GdipCreatePen1(color, 2.0, UNIT_PIXEL, &mut pen) == GDIPLUS_OK && !pen.is_null() {
        GdipDrawLineI(graphics, pen, x1, y1, x2, y2);
        GdipDeletePen(pen);
    }
}

#[derive(Clone, Copy)]
struct KeyboardPulse {
    occurred_at_ms: u64,
}

#[derive(Clone, Copy)]
struct TypingEvent {
    occurred_at_ms: u64,
    recent_count_2s: usize,
    pulse_index: u64,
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

fn record_key_pulse(pulse: KeyboardPulse) -> TypingEvent {
    LAST_TYPED_AT_MS.store(pulse.occurred_at_ms, Ordering::Relaxed);
    let pulse_index = KEY_PULSE_COUNT.fetch_add(1, Ordering::Relaxed) + 1;

    let index = RECENT_KEY_WRITE_INDEX.fetch_add(1, Ordering::Relaxed) as usize;
    let slot = index % RECENT_KEY_BUFFER_SIZE;
    RECENT_KEY_TIMES_MS[slot].store(pulse.occurred_at_ms, Ordering::Relaxed);

    TypingEvent {
        occurred_at_ms: pulse.occurred_at_ms,
        recent_count_2s: recent_key_count_2s(pulse.occurred_at_ms),
        pulse_index,
    }
}

unsafe fn post_typing_event(hwnd: Hwnd, event: TypingEvent) {
    debug_assert!(event.occurred_at_ms > 0);
    PostMessageW(
        hwnd,
        WM_KEY_PULSE,
        event.recent_count_2s,
        event.pulse_index as Lparam,
    );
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

fn read_selected_animal(settings_path: &Path) -> Option<String> {
    let text = fs::read_to_string(settings_path).ok()?;
    json_string_after(&text, "\"selectedAnimal\"")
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

fn json_string_after(text: &str, key: &str) -> Option<String> {
    let key_index = text.find(key)?;
    let after_key = &text[key_index + key.len()..];
    let colon_index = after_key.find(':')?;
    let after_colon = after_key[colon_index + 1..].trim_start();
    let after_quote = after_colon.strip_prefix('"')?;
    let end_quote = after_quote.find('"')?;
    Some(after_quote[..end_quote].to_string())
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

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn rgb(r: u8, g: u8, b: u8) -> Colorref {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn loword_signed(value: u32) -> i16 {
    (value & 0xffff) as u16 as i16
}

fn hiword_signed(value: u32) -> i16 {
    ((value >> 16) & 0xffff) as u16 as i16
}
