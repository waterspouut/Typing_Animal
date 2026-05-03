#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::ffi::c_void;
use std::fs;
use std::io::Write;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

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
const SETTINGS_CLASS_NAME: &str = "TypingPetSettingsWindow";
const WINDOW_TITLE: &str = "TypingPet";
const SETTINGS_WINDOW_TITLE: &str = "TypingPet Settings";

const WS_POPUP: Dword = 0x8000_0000;
const WS_CAPTION: Dword = 0x00c0_0000;
const WS_SYSMENU: Dword = 0x0008_0000;
const WS_CHILD: Dword = 0x4000_0000;
const WS_VISIBLE: Dword = 0x1000_0000;
const WS_TABSTOP: Dword = 0x0001_0000;
const WS_GROUP: Dword = 0x0002_0000;
const WS_DISABLED: Dword = 0x0800_0000;
const WS_BORDER: Dword = 0x0080_0000;
const WS_EX_LAYERED: Dword = 0x0008_0000;
const WS_EX_TOPMOST: Dword = 0x0000_0008;
const WS_EX_APPWINDOW: Dword = 0x0004_0000;
const WS_EX_CLIENTEDGE: Dword = 0x0000_0200;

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
const WM_SETFONT: Uint = 0x0030;
const WM_COMMAND: Uint = 0x0111;
const WM_CLOSE: Uint = 0x0010;
const WM_CTLCOLORBTN: Uint = 0x0135;
const WM_CTLCOLOREDIT: Uint = 0x0133;
const WM_CTLCOLORSTATIC: Uint = 0x0138;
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

const BS_PUSHBUTTON: Dword = 0x0000_0000;
const BS_AUTORADIOBUTTON: Dword = 0x0000_0009;
const BS_GROUPBOX: Dword = 0x0000_0007;
const ES_PASSWORD: Dword = 0x0000_0020;
const ES_AUTOHSCROLL: Dword = 0x0000_0080;
const BM_SETCHECK: Uint = 0x00f1;
const BST_UNCHECKED: Wparam = 0;
const BST_CHECKED: Wparam = 1;

const WH_KEYBOARD_LL: i32 = 13;
const TIMER_ID: usize = 1;
const TIMER_MS: Uint = 50;
const SETTINGS_WINDOW_WIDTH: i32 = 360;
const SETTINGS_WINDOW_HEIGHT: i32 = 480;
const DEFAULT_GUI_FONT: i32 = 17;
const SETTINGS_BG_COLOR: Colorref = 0x00f7f7f7;
const SETTINGS_INPUT_BG_COLOR: Colorref = 0x00ffffff;
const SETTINGS_TEXT_COLOR: Colorref = 0x00181818;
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
static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);
static SETTINGS_PATH: OnceLock<PathBuf> = OnceLock::new();
static APP_SETTINGS: OnceLock<Mutex<AppSettings>> = OnceLock::new();
static ASSET_CACHE: OnceLock<Mutex<Option<AssetSet>>> = OnceLock::new();
static SETTINGS_BG_BRUSH: OnceLock<Hbrush> = OnceLock::new();
static SETTINGS_INPUT_BG_BRUSH: OnceLock<Hbrush> = OnceLock::new();

const ID_ANIMAL_CAT: i32 = 1001;
const ID_ANIMAL_DOG: i32 = 1002;
const ID_ANIMAL_HEDGEHOG: i32 = 1003;
const ID_ANIMAL_USER: i32 = 1004;
const ID_RESTORE_DEFAULTS: i32 = 1010;
const ID_PROVIDER_REPLICATE: i32 = 1020;
const ID_PROVIDER_LOCAL: i32 = 1021;
const ID_API_KEY_EDIT: i32 = 1030;
const ID_API_KEY_SAVE: i32 = 1031;
const ID_API_KEY_DELETE: i32 = 1032;
const ID_AI_GENERATE: i32 = 1033;
const ID_STATUS_LABEL: i32 = 1040;

const REQUIRED_FRAME_FILES: [&str; FRAME_COUNT] = [
    "idle.png",
    "press_left.png",
    "press_right.png",
    "nod_off_1.png",
    "nod_off_2.png",
    "sleep_1.png",
    "sleep_2.png",
];

#[derive(Clone)]
struct AppSettings {
    selected_animal: String,
    use_user_assets: bool,
    main_window_x: Option<i32>,
    main_window_y: Option<i32>,
    settings_window_x: Option<i32>,
    settings_window_y: Option<i32>,
    api_provider: String,
    fast_typing_effect_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            selected_animal: "cat".to_string(),
            use_user_assets: false,
            main_window_x: None,
            main_window_y: None,
            settings_window_x: None,
            settings_window_y: None,
            api_provider: "replicate".to_string(),
            fast_typing_effect_enabled: false,
        }
    }
}

impl AppSettings {
    fn main_window_position(&self) -> Option<(i32, i32)> {
        let x = self.main_window_x?;
        let y = self.main_window_y?;

        if is_position_visible(x, y) {
            Some((x, y))
        } else {
            None
        }
    }

    fn set_main_window_position(&mut self, x: i32, y: i32) {
        self.main_window_x = Some(x);
        self.main_window_y = Some(y);
    }

    fn settings_window_position(&self) -> Option<(i32, i32)> {
        let x = self.settings_window_x?;
        let y = self.settings_window_y?;

        if is_window_position_visible(x, y, SETTINGS_WINDOW_WIDTH, SETTINGS_WINDOW_HEIGHT) {
            Some((x, y))
        } else {
            None
        }
    }

    fn set_settings_window_position(&mut self, x: i32, y: i32) {
        self.settings_window_x = Some(x);
        self.settings_window_y = Some(y);
    }

    fn to_json(&self) -> String {
        format!(
            concat!(
                "{{\n",
                "  \"schemaVersion\": 1,\n",
                "  \"selectedAnimal\": \"{}\",\n",
                "  \"useUserAssets\": {},\n",
                "  \"mainWindow\": {{\n",
                "    \"x\": {},\n",
                "    \"y\": {}\n",
                "  }},\n",
                "  \"settingsWindow\": {{\n",
                "    \"x\": {},\n",
                "    \"y\": {}\n",
                "  }},\n",
                "  \"apiProvider\": \"{}\",\n",
                "  \"fastTypingEffectEnabled\": {}\n",
                "}}\n"
            ),
            escape_json_string(&sanitize_animal_name(&self.selected_animal)),
            json_bool(self.use_user_assets),
            json_optional_i32(self.main_window_x),
            json_optional_i32(self.main_window_y),
            json_optional_i32(self.settings_window_x),
            json_optional_i32(self.settings_window_y),
            escape_json_string(&sanitize_api_provider(&self.api_provider)),
            json_bool(self.fast_typing_effect_enabled),
        )
    }
}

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

#[repr(C)]
struct DataBlob {
    cb_data: Dword,
    pb_data: *mut u8,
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
    fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
    fn SetWindowTextW(hwnd: Hwnd, lp_string: *const u16) -> Bool;
    fn GetWindowTextW(hwnd: Hwnd, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn EnableWindow(hwnd: Hwnd, b_enable: Bool) -> Bool;
    fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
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
    fn GetStockObject(i: i32) -> Hgdiobj;
    fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: Hbrush) -> i32;
    fn SetBkColor(hdc: Hdc, color: Colorref) -> Colorref;
    fn SetTextColor(hdc: Hdc, color: Colorref) -> Colorref;
    fn CreatePen(style: i32, width: i32, color: Colorref) -> Hgdiobj;
    fn SelectObject(hdc: Hdc, h: Hgdiobj) -> Hgdiobj;
    fn MoveToEx(hdc: Hdc, x: i32, y: i32, lppt: *mut Point) -> Bool;
    fn LineTo(hdc: Hdc, x: i32, y: i32) -> Bool;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> Hinstance;
    fn GetTickCount64() -> u64;
    fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *mut DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *mut DataBlob,
        pv_reserved: *mut c_void,
        p_prompt_struct: *mut c_void,
        dw_flags: Dword,
        p_data_out: *mut DataBlob,
    ) -> Bool;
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
    let settings = load_or_recover_settings(&settings_path)?;
    let _ = SETTINGS_PATH.set(settings_path.clone());
    let _gdiplus = start_gdiplus()?;
    let _ = APP_SETTINGS.set(Mutex::new(settings.clone()));
    let _ = ASSET_CACHE.set(Mutex::new(load_asset_cache(&settings)));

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

    let settings_class_name = wide(SETTINGS_CLASS_NAME);
    let settings_wnd_class = WndClassW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfn_wnd_proc: Some(settings_wnd_proc),
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: instance,
        h_icon: class_icon,
        h_cursor: LoadCursorW(0, IDC_ARROW as *const u16),
        hbr_background: settings_background_brush(),
        lpsz_menu_name: null(),
        lpsz_class_name: settings_class_name.as_ptr(),
    };

    if RegisterClassW(&settings_wnd_class) == 0 {
        return Err("설정창을 만들 준비를 못 했어요.".to_string());
    }

    let (x, y) = settings
        .main_window_position()
        .unwrap_or_else(|| initial_position());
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

unsafe fn open_settings_window(owner: Hwnd) {
    let existing = SETTINGS_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        ShowWindow(existing, SW_SHOW);
        keep_window_topmost(existing, SWP_SHOWWINDOW);
        SetForegroundWindow(existing);
        return;
    }

    let instance = GetModuleHandleW(null());
    if instance == 0 {
        message_box(owner, "설정창을 열 준비를 못 했어요.", "TypingPet");
        return;
    }

    let class_name = wide(SETTINGS_CLASS_NAME);
    let title = wide(SETTINGS_WINDOW_TITLE);
    let (x, y) = settings_window_initial_position(owner);
    let hwnd = CreateWindowExW(
        WS_EX_TOPMOST,
        class_name.as_ptr(),
        title.as_ptr(),
        WS_POPUP | WS_CAPTION | WS_SYSMENU,
        x,
        y,
        SETTINGS_WINDOW_WIDTH,
        SETTINGS_WINDOW_HEIGHT,
        owner,
        0,
        instance,
        null_mut(),
    );

    if hwnd == 0 {
        message_box(owner, "설정창이 살짝 숨어버렸어요.", "TypingPet");
        return;
    }

    SETTINGS_HWND.store(hwnd, Ordering::SeqCst);
    apply_window_icons(hwnd);
    create_settings_controls(hwnd);
    sync_settings_controls(hwnd);
    set_status(hwnd, &current_asset_status_message());
    keep_window_topmost(hwnd, SWP_SHOWWINDOW);
    ShowWindow(hwnd, SW_SHOW);
    UpdateWindow(hwnd);
}

unsafe fn settings_window_initial_position(owner: Hwnd) -> (i32, i32) {
    if let Some((x, y)) = current_settings_clone().settings_window_position() {
        return (x, y);
    }

    let mut owner_rect: Rect = zeroed();
    if owner != 0 && GetWindowRect(owner, &mut owner_rect) != 0 {
        let right_side = (owner_rect.right + 8, owner_rect.top);
        if is_window_position_visible(
            right_side.0,
            right_side.1,
            SETTINGS_WINDOW_WIDTH,
            SETTINGS_WINDOW_HEIGHT,
        ) {
            return right_side;
        }

        let left_side = (owner_rect.left - SETTINGS_WINDOW_WIDTH - 8, owner_rect.top);
        if is_window_position_visible(
            left_side.0,
            left_side.1,
            SETTINGS_WINDOW_WIDTH,
            SETTINGS_WINDOW_HEIGHT,
        ) {
            return left_side;
        }
    }

    let mut work_area: Rect = zeroed();
    if SystemParametersInfoW(
        SPI_GETWORKAREA,
        0,
        &mut work_area as *mut Rect as *mut c_void,
        0,
    ) != 0
    {
        (
            work_area.right - SETTINGS_WINDOW_WIDTH - 24,
            work_area.bottom - SETTINGS_WINDOW_HEIGHT - 24,
        )
    } else {
        (160, 160)
    }
}

unsafe fn create_settings_controls(hwnd: Hwnd) {
    create_control(hwnd, "BUTTON", "동물", BS_GROUPBOX, 12, 12, 320, 126, 0, 0);
    create_control(
        hwnd,
        "BUTTON",
        "고양이",
        BS_AUTORADIOBUTTON | WS_TABSTOP | WS_GROUP,
        30,
        42,
        130,
        24,
        ID_ANIMAL_CAT,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "강아지",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        180,
        42,
        120,
        24,
        ID_ANIMAL_DOG,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "고슴도치",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        30,
        72,
        130,
        24,
        ID_ANIMAL_HEDGEHOG,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "내 반려동물",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        180,
        72,
        130,
        24,
        ID_ANIMAL_USER,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "기본 에셋으로 복구",
        BS_PUSHBUTTON | WS_TABSTOP,
        30,
        102,
        160,
        28,
        ID_RESTORE_DEFAULTS,
        0,
    );

    create_control(
        hwnd,
        "BUTTON",
        "AI 에셋 생성",
        BS_GROUPBOX,
        12,
        154,
        320,
        218,
        0,
        0,
    );
    create_control(hwnd, "STATIC", "Provider", 0, 30, 182, 120, 20, 0, 0);
    create_control(
        hwnd,
        "BUTTON",
        "Replicate",
        BS_AUTORADIOBUTTON | WS_TABSTOP | WS_GROUP,
        30,
        206,
        130,
        24,
        ID_PROVIDER_REPLICATE,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "Local",
        BS_AUTORADIOBUTTON | WS_TABSTOP,
        180,
        206,
        120,
        24,
        ID_PROVIDER_LOCAL,
        0,
    );
    create_control(hwnd, "STATIC", "API 키", 0, 30, 240, 120, 20, 0, 0);
    create_control(
        hwnd,
        "EDIT",
        "",
        WS_TABSTOP | WS_BORDER | ES_PASSWORD | ES_AUTOHSCROLL,
        30,
        264,
        280,
        24,
        ID_API_KEY_EDIT,
        WS_EX_CLIENTEDGE,
    );
    create_control(
        hwnd,
        "BUTTON",
        "저장",
        BS_PUSHBUTTON | WS_TABSTOP,
        30,
        302,
        82,
        28,
        ID_API_KEY_SAVE,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "삭제",
        BS_PUSHBUTTON | WS_TABSTOP,
        122,
        302,
        82,
        28,
        ID_API_KEY_DELETE,
        0,
    );
    create_control(
        hwnd,
        "BUTTON",
        "P7에서 만들기",
        BS_PUSHBUTTON | WS_TABSTOP | WS_DISABLED,
        214,
        302,
        96,
        28,
        ID_AI_GENERATE,
        0,
    );
    create_control(
        hwnd,
        "STATIC",
        "사진 업로드와 7장 자동 생성은 P7에서 연결할게요.",
        0,
        30,
        342,
        280,
        24,
        0,
        0,
    );

    create_control(hwnd, "STATIC", "", 0, 18, 388, 312, 46, ID_STATUS_LABEL, 0);
}

unsafe fn create_control(
    parent: Hwnd,
    class_name: &str,
    text: &str,
    style: Dword,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    id: i32,
    ex_style: Dword,
) -> Hwnd {
    let class_name = wide(class_name);
    let text = wide(text);
    let hwnd = CreateWindowExW(
        ex_style,
        class_name.as_ptr(),
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        width,
        height,
        parent,
        id as Hmenu,
        GetModuleHandleW(null()),
        null_mut(),
    );

    apply_default_font(hwnd);
    hwnd
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: Hwnd,
    msg: Uint,
    w_param: Wparam,
    l_param: Lparam,
) -> Lresult {
    match msg {
        WM_ERASEBKGND => {
            paint_settings_background(w_param as Hdc);
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            SetTextColor(w_param as Hdc, SETTINGS_TEXT_COLOR);
            SetBkColor(w_param as Hdc, SETTINGS_BG_COLOR);
            settings_background_brush() as Lresult
        }
        WM_CTLCOLOREDIT => {
            SetTextColor(w_param as Hdc, SETTINGS_TEXT_COLOR);
            SetBkColor(w_param as Hdc, SETTINGS_INPUT_BG_COLOR);
            settings_input_background_brush() as Lresult
        }
        WM_COMMAND => {
            handle_settings_command(hwnd, loword(w_param) as i32);
            0
        }
        WM_CLOSE => {
            save_settings_window_position(hwnd);
            SETTINGS_HWND.store(0, Ordering::SeqCst);
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            SETTINGS_HWND
                .compare_exchange(hwnd, 0, Ordering::SeqCst, Ordering::SeqCst)
                .ok();
            0
        }
        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

unsafe fn paint_settings_background(hdc: Hdc) {
    let rect = Rect {
        left: 0,
        top: 0,
        right: SETTINGS_WINDOW_WIDTH,
        bottom: SETTINGS_WINDOW_HEIGHT,
    };
    FillRect(hdc, &rect, settings_background_brush());
}

unsafe fn settings_background_brush() -> Hbrush {
    *SETTINGS_BG_BRUSH.get_or_init(|| CreateSolidBrush(SETTINGS_BG_COLOR))
}

unsafe fn settings_input_background_brush() -> Hbrush {
    *SETTINGS_INPUT_BG_BRUSH.get_or_init(|| CreateSolidBrush(SETTINGS_INPUT_BG_COLOR))
}

unsafe fn apply_default_font(hwnd: Hwnd) {
    if hwnd != 0 {
        let font = GetStockObject(DEFAULT_GUI_FONT);
        if font != 0 {
            SendMessageW(hwnd, WM_SETFONT, font as Wparam, 1);
        }
    }
}

unsafe fn handle_settings_command(hwnd: Hwnd, id: i32) {
    match id {
        ID_ANIMAL_CAT => select_default_animal(hwnd, "cat"),
        ID_ANIMAL_DOG => select_default_animal(hwnd, "dog"),
        ID_ANIMAL_HEDGEHOG => select_default_animal(hwnd, "hedgehog"),
        ID_ANIMAL_USER => select_user_assets(hwnd),
        ID_RESTORE_DEFAULTS => restore_default_assets(hwnd),
        ID_PROVIDER_REPLICATE => select_api_provider(hwnd, "replicate"),
        ID_PROVIDER_LOCAL => select_api_provider(hwnd, "local"),
        ID_API_KEY_SAVE => save_api_key_from_ui(hwnd),
        ID_API_KEY_DELETE => delete_api_key_from_ui(hwnd),
        ID_AI_GENERATE => set_status(hwnd, "AI 생성은 P7에서 만나요. 조금만 기다려줘요!"),
        _ => {}
    }
}

unsafe fn select_default_animal(hwnd: Hwnd, animal: &str) {
    if !asset_set_available(animal) {
        set_status(
            hwnd,
            &format!("{} 에셋은 아직 준비 중이에요.", animal_label(animal)),
        );
        sync_settings_controls(hwnd);
        return;
    }

    match update_settings(|settings| {
        settings.selected_animal = animal.to_string();
        settings.use_user_assets = false;
    }) {
        Ok(_) => {
            reload_asset_cache();
            sync_settings_controls(hwnd);
            set_status(hwnd, &format!("{} 친구로 바꿨어요.", animal_label(animal)));
        }
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn select_user_assets(hwnd: Hwnd) {
    if !asset_set_available("user") {
        set_status(hwnd, "내 반려동물 에셋 7장이 아직 없어요.");
        sync_settings_controls(hwnd);
        return;
    }

    match update_settings(|settings| {
        settings.selected_animal = "user".to_string();
        settings.use_user_assets = true;
    }) {
        Ok(_) => {
            reload_asset_cache();
            sync_settings_controls(hwnd);
            set_status(hwnd, "내 반려동물 에셋을 적용했어요.");
        }
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn restore_default_assets(hwnd: Hwnd) {
    let current = current_settings_clone();
    let next_animal =
        if current.selected_animal != "user" && asset_set_available(&current.selected_animal) {
            current.selected_animal
        } else {
            first_available_default_animal()
        };

    match update_settings(|settings| {
        settings.selected_animal = next_animal.clone();
        settings.use_user_assets = false;
    }) {
        Ok(_) => {
            reload_asset_cache();
            sync_settings_controls(hwnd);
            set_status(hwnd, "기본 에셋으로 돌아왔어요.");
        }
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn select_api_provider(hwnd: Hwnd, provider: &str) {
    match update_settings(|settings| {
        settings.api_provider = provider.to_string();
    }) {
        Ok(_) => {
            sync_settings_controls(hwnd);
            set_status(hwnd, "AI Provider를 기억해둘게요.");
        }
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn save_api_key_from_ui(hwnd: Hwnd) {
    let edit = GetDlgItem(hwnd, ID_API_KEY_EDIT);
    let api_key = window_text(edit).trim().to_string();
    if api_key.is_empty() {
        set_status(hwnd, "API 키가 비어 있어요.");
        return;
    }

    match save_api_key_secret(&api_key) {
        Ok(()) => {
            set_text(edit, "");
            set_status(hwnd, "API 키를 안전하게 저장했어요.");
        }
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn delete_api_key_from_ui(hwnd: Hwnd) {
    match delete_api_key_secret() {
        Ok(()) => set_status(hwnd, "저장된 API 키를 지웠어요."),
        Err(message) => set_status(hwnd, &message),
    }
}

unsafe fn sync_settings_controls(hwnd: Hwnd) {
    let settings = current_settings_clone();
    let cat_available = asset_set_available("cat");
    let dog_available = asset_set_available("dog");
    let hedgehog_available = asset_set_available("hedgehog");
    let user_available = asset_set_available("user");

    set_enabled(hwnd, ID_ANIMAL_CAT, cat_available);
    set_enabled(hwnd, ID_ANIMAL_DOG, dog_available);
    set_enabled(hwnd, ID_ANIMAL_HEDGEHOG, hedgehog_available);
    set_enabled(hwnd, ID_ANIMAL_USER, user_available);

    let checked_animal = if settings.use_user_assets && user_available {
        "user".to_string()
    } else if asset_set_available(&settings.selected_animal) {
        settings.selected_animal.clone()
    } else {
        first_available_default_animal()
    };

    set_radio_checked(hwnd, ID_ANIMAL_CAT, checked_animal == "cat");
    set_radio_checked(hwnd, ID_ANIMAL_DOG, checked_animal == "dog");
    set_radio_checked(hwnd, ID_ANIMAL_HEDGEHOG, checked_animal == "hedgehog");
    set_radio_checked(hwnd, ID_ANIMAL_USER, checked_animal == "user");

    let provider = sanitize_api_provider(&settings.api_provider);
    set_radio_checked(hwnd, ID_PROVIDER_REPLICATE, provider == "replicate");
    set_radio_checked(hwnd, ID_PROVIDER_LOCAL, provider == "local");
}

unsafe fn set_radio_checked(parent: Hwnd, id: i32, checked: bool) {
    let control = GetDlgItem(parent, id);
    if control != 0 {
        SendMessageW(
            control,
            BM_SETCHECK,
            if checked { BST_CHECKED } else { BST_UNCHECKED },
            0,
        );
    }
}

unsafe fn set_enabled(parent: Hwnd, id: i32, enabled: bool) {
    let control = GetDlgItem(parent, id);
    if control != 0 {
        EnableWindow(control, if enabled { 1 } else { 0 });
    }
}

unsafe fn set_status(parent: Hwnd, text: &str) {
    let status = GetDlgItem(parent, ID_STATUS_LABEL);
    if status != 0 {
        set_text(status, text);
    }
}

unsafe fn set_text(hwnd: Hwnd, text: &str) {
    let text = wide(text);
    SetWindowTextW(hwnd, text.as_ptr());
}

unsafe fn window_text(hwnd: Hwnd) -> String {
    if hwnd == 0 {
        return String::new();
    }

    let mut buffer = vec![0u16; 4096];
    let len = GetWindowTextW(hwnd, buffer.as_mut_ptr(), buffer.len() as i32);
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buffer[..len as usize])
    }
}

unsafe fn reload_asset_cache() {
    let settings = current_settings_clone();
    let next = load_asset_cache(&settings);

    if let Some(cache) = ASSET_CACHE.get() {
        if let Ok(mut cache) = cache.lock() {
            *cache = next;
        }
    }

    LAST_VISUAL_FRAME_INDEX.store(u64::MAX, Ordering::Relaxed);
    let hwnd = MAIN_HWND.load(Ordering::SeqCst);
    if hwnd != 0 {
        render_layered_window(hwnd);
    }
}

unsafe fn asset_set_available(animal: &str) -> bool {
    let animal = sanitize_animal_name(animal);
    find_asset_roots().iter().any(|root| {
        let dir = root.join(&animal);
        AssetSet::load(animal.clone(), &dir).is_ok()
    })
}

unsafe fn first_available_default_animal() -> String {
    for animal in ["cat", "dog", "hedgehog"] {
        if asset_set_available(animal) {
            return animal.to_string();
        }
    }

    "cat".to_string()
}

fn animal_label(animal: &str) -> &'static str {
    match sanitize_animal_name(animal).as_str() {
        "cat" => "고양이",
        "dog" => "강아지",
        "hedgehog" => "고슴도치",
        "user" => "내 반려동물",
        _ => "친구",
    }
}

unsafe fn current_asset_status_message() -> String {
    let settings = current_settings_clone();
    if settings.use_user_assets && asset_set_available("user") {
        "내 반려동물 에셋을 쓰고 있어요.".to_string()
    } else {
        let selected_animal = if asset_set_available(&settings.selected_animal) {
            settings.selected_animal
        } else {
            first_available_default_animal()
        };
        format!(
            "{} 친구가 키보드 앞에 있어요.",
            animal_label(&selected_animal)
        )
    }
}

fn current_settings_clone() -> AppSettings {
    if let Some(settings) = APP_SETTINGS.get() {
        if let Ok(settings) = settings.lock() {
            return settings.clone();
        }
    }

    SETTINGS_PATH
        .get()
        .and_then(|path| read_settings(path))
        .unwrap_or_default()
}

fn update_settings(mutator: impl FnOnce(&mut AppSettings)) -> Result<AppSettings, String> {
    let settings_path = SETTINGS_PATH.get().ok_or_else(cannot_save_message)?;

    if let Some(settings) = APP_SETTINGS.get() {
        let mut settings = settings
            .lock()
            .map_err(|_| "설정을 잠깐 만질 수 없어요.".to_string())?;
        mutator(&mut settings);
        write_settings(settings_path, &settings)?;
        Ok(settings.clone())
    } else {
        let mut settings = read_settings(settings_path).unwrap_or_default();
        mutator(&mut settings);
        write_settings(settings_path, &settings)?;
        Ok(settings)
    }
}

unsafe fn save_settings_window_position(hwnd: Hwnd) {
    let mut rect: Rect = zeroed();
    if GetWindowRect(hwnd, &mut rect) != 0 {
        let _ = update_settings(|settings| {
            settings.set_settings_window_position(rect.left, rect.top);
        });
    }
}

unsafe fn save_api_key_secret(api_key: &str) -> Result<(), String> {
    let path = secret_path().ok_or_else(cannot_save_message)?;
    let mut input_bytes = api_key.as_bytes().to_vec();
    let mut input = DataBlob {
        cb_data: input_bytes.len() as Dword,
        pb_data: input_bytes.as_mut_ptr(),
    };
    let mut output = DataBlob {
        cb_data: 0,
        pb_data: null_mut(),
    };
    let description = wide("TypingPet API Key");

    let ok = CryptProtectData(
        &mut input,
        description.as_ptr(),
        null_mut(),
        null_mut(),
        null_mut(),
        0,
        &mut output,
    );

    if ok == 0 || output.pb_data.is_null() || output.cb_data == 0 {
        return Err("API 키를 저장하지 못했어요.".to_string());
    }

    let protected = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize);
    let result = fs::write(path, protected).map_err(|_| cannot_save_message());
    let _ = LocalFree(output.pb_data as *mut c_void);
    result
}

fn delete_api_key_secret() -> Result<(), String> {
    let path = secret_path().ok_or_else(cannot_save_message)?;
    if path.exists() {
        fs::remove_file(path).map_err(|_| cannot_save_message())?;
    }

    Ok(())
}

fn secret_path() -> Option<PathBuf> {
    SETTINGS_PATH
        .get()
        .and_then(|path| path.parent().map(|dir| dir.join("secret.dat")))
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

unsafe fn load_asset_cache(settings: &AppSettings) -> Option<AssetSet> {
    let mut animals = Vec::new();

    if settings.use_user_assets {
        push_unique_animal(&mut animals, "user".to_string());
    }

    push_unique_animal(&mut animals, settings.selected_animal.clone());

    for animal in ["cat", "dog", "hedgehog"] {
        push_unique_animal(&mut animals, animal.to_string());
    }

    let asset_roots = find_asset_roots();
    if asset_roots.is_empty() {
        return None;
    }

    for animal in animals {
        for assets_root in &asset_roots {
            let dir = assets_root.join(&animal);
            if let Ok(asset_set) = AssetSet::load(animal.clone(), &dir) {
                return Some(asset_set);
            }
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

fn find_asset_roots() -> Vec<PathBuf> {
    runtime_root_candidates()
        .into_iter()
        .map(|root| root.join("assets"))
        .filter(|path| path.is_dir())
        .fold(Vec::new(), |mut roots, path| {
            push_unique_path(&mut roots, path);
            roots
        })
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
                open_settings_window(hwnd);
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
    let Some(cache) = ASSET_CACHE.get() else {
        return false;
    };

    let Ok(asset_set) = cache.lock() else {
        return false;
    };

    let Some(asset_set) = asset_set.as_ref() else {
        return false;
    };

    asset_set.draw(hdc, frame).is_ok()
}

unsafe fn draw_asset_frame_graphics(graphics: *mut GpGraphics, frame: Frame) -> bool {
    let Some(cache) = ASSET_CACHE.get() else {
        return false;
    };

    let Ok(asset_set) = cache.lock() else {
        return false;
    };

    let Some(asset_set) = asset_set.as_ref() else {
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

    let assets_dir = exe_dir.join("assets");
    fs::create_dir_all(&assets_dir).map_err(|_| cannot_save_message())?;
    for animal_dir in ["cat", "dog", "hedgehog", "user"] {
        fs::create_dir_all(assets_dir.join(animal_dir)).map_err(|_| cannot_save_message())?;
    }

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

fn load_or_recover_settings(settings_path: &Path) -> Result<AppSettings, String> {
    if settings_path.exists() {
        if let Some(settings) = read_settings(settings_path) {
            return Ok(settings);
        }

        backup_broken_settings(settings_path);
    }

    let settings = AppSettings::default();
    write_settings(settings_path, &settings)?;
    Ok(settings)
}

fn read_settings(settings_path: &Path) -> Option<AppSettings> {
    let text = fs::read_to_string(settings_path).ok()?;
    parse_settings(&text)
}

fn parse_settings(text: &str) -> Option<AppSettings> {
    let trimmed = text.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }

    if json_i32_at_root(text, "\"schemaVersion\"")? != 1 {
        return None;
    }

    let mut settings = AppSettings::default();
    if let Some(selected_animal) = json_string_after(text, "\"selectedAnimal\"") {
        settings.selected_animal = sanitize_animal_name(&selected_animal);
    }
    if let Some(use_user_assets) = json_bool_after(text, "\"useUserAssets\"") {
        settings.use_user_assets = use_user_assets;
    }
    if let Some(api_provider) = json_string_after(text, "\"apiProvider\"") {
        settings.api_provider = sanitize_api_provider(&api_provider);
    }
    if let Some(fast_typing_effect_enabled) = json_bool_after(text, "\"fastTypingEffectEnabled\"") {
        settings.fast_typing_effect_enabled = fast_typing_effect_enabled;
    }

    settings.main_window_x = json_i32_after(text, "\"mainWindow\"", "\"x\"");
    settings.main_window_y = json_i32_after(text, "\"mainWindow\"", "\"y\"");
    settings.settings_window_x = json_i32_after(text, "\"settingsWindow\"", "\"x\"");
    settings.settings_window_y = json_i32_after(text, "\"settingsWindow\"", "\"y\"");

    Some(settings)
}

fn backup_broken_settings(settings_path: &Path) {
    if !settings_path.exists() {
        return;
    }

    let broken_path = settings_path.with_extension("json.broken");
    let _ = fs::remove_file(&broken_path);
    let _ = fs::rename(settings_path, broken_path);
}

fn write_settings(settings_path: &Path, settings: &AppSettings) -> Result<(), String> {
    let tmp_path = settings_path.with_extension("json.tmp");
    fs::write(&tmp_path, settings.to_json()).map_err(|_| cannot_save_message())?;

    if fs::rename(&tmp_path, settings_path).is_err() {
        let _ = fs::remove_file(settings_path);
        fs::rename(&tmp_path, settings_path).map_err(|_| cannot_save_message())?;
    }

    Ok(())
}

fn json_i32_at_root(text: &str, key: &str) -> Option<i32> {
    let key_index = text.find(key)?;
    let after_key = &text[key_index + key.len()..];
    let colon_index = after_key.find(':')?;
    parse_json_i32(after_key[colon_index + 1..].trim_start())
}

fn json_i32_after(text: &str, section: &str, key: &str) -> Option<i32> {
    let section_index = text.find(section)?;
    let tail = &text[section_index..];
    let key_index = tail.find(key)?;
    let after_key = &tail[key_index + key.len()..];
    let colon_index = after_key.find(':')?;
    let after_colon = after_key[colon_index + 1..].trim_start();

    parse_json_i32(after_colon)
}

fn parse_json_i32(text: &str) -> Option<i32> {
    if text.starts_with("null") {
        return None;
    }

    let number_len = text
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '-')
        .count();
    if number_len == 0 {
        return None;
    }

    text[..number_len].parse().ok()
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

fn json_bool_after(text: &str, key: &str) -> Option<bool> {
    let key_index = text.find(key)?;
    let after_key = &text[key_index + key.len()..];
    let colon_index = after_key.find(':')?;
    let after_colon = after_key[colon_index + 1..].trim_start();

    if after_colon.starts_with("true") {
        Some(true)
    } else if after_colon.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn is_position_visible(x: i32, y: i32) -> bool {
    is_window_position_visible(x, y, WINDOW_SIZE, WINDOW_SIZE)
}

fn is_window_position_visible(x: i32, y: i32, width: i32, height: i32) -> bool {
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

        x >= work_area.left - width
            && y >= work_area.top - height
            && x <= work_area.right
            && y <= work_area.bottom
    }
}

unsafe fn save_current_position(hwnd: Hwnd) {
    let mut rect: Rect = zeroed();
    if GetWindowRect(hwnd, &mut rect) == 0 {
        return;
    }

    let _ = update_settings(|settings| {
        settings.set_main_window_position(rect.left, rect.top);
    });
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

fn sanitize_animal_name(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "cat" => "cat".to_string(),
        "dog" => "dog".to_string(),
        "hedgehog" => "hedgehog".to_string(),
        "user" => "user".to_string(),
        _ => "cat".to_string(),
    }
}

fn sanitize_api_provider(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "replicate" => "replicate".to_string(),
        "local" => "local".to_string(),
        _ => "replicate".to_string(),
    }
}

fn json_optional_i32(value: Option<i32>) -> String {
    value
        .map(|number| number.to_string())
        .unwrap_or_else(|| "null".to_string())
}

fn json_bool(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

fn escape_json_string(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if ch.is_control() => {}
            ch => escaped.push(ch),
        }
    }
    escaped
}

fn rgb(r: u8, g: u8, b: u8) -> Colorref {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn argb(a: u8, r: u8, g: u8, b: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

fn loword(value: usize) -> u16 {
    (value & 0xffff) as u16
}

fn loword_signed(value: u32) -> i16 {
    (value & 0xffff) as u16 as i16
}

fn hiword_signed(value: u32) -> i16 {
    ((value >> 16) & 0xffff) as u16 as i16
}
