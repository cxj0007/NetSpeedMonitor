#![windows_subsystem = "windows"]
//! NetSpeedMonitor - 常驻 Windows 11 任务栏的实时网速监测小工具
//! 纯 Win32 + GDI+ 实现，无第三方依赖，单文件 exe。

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr;
use std::sync::OnceLock;

// ============================ 基础类型 ============================
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HDC = *mut c_void;
type HBITMAP = *mut c_void;
type HGDIOBJ = *mut c_void;
type HMENU = *mut c_void;
type HKEY = *mut c_void;
type HICON = *mut c_void;
type HCURSOR = *mut c_void;
type HBRUSH = *mut c_void;
type LPCWSTR = *const u16;
type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SIZE {
    cx: i32,
    cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RectF {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[repr(C)]
struct BLENDFUNCTION {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: u32,
    style: u32,
    lpfn_wndproc: Option<WNDPROC>,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: LPCWSTR,
    lpsz_class_name: LPCWSTR,
    h_icon_sm: HICON,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
    time: u32,
    pt: POINT,
}

#[repr(C)]
struct BITMAPINFOHEADER {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct MONITORINFO {
    cb_size: u32,
    rc_monitor: RECT,
    rc_work: RECT,
    dw_flags: u32,
}

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: *mut c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

// ============================ FFI 声明 ============================
#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(wc: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        ex_style: u32, class_name: LPCWSTR, window_name: LPCWSTR, style: u32,
        x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, instance: HINSTANCE, param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const MSG) -> i32;
    fn DispatchMessageW(msg: *const MSG) -> isize;
    fn PostQuitMessage(code: i32);
    fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
    fn UpdateLayeredWindow(
        hwnd: HWND, hdc_dst: HDC, ppt_dst: *const POINT, psize: *const SIZE, hdc_src: HDC,
        ppt_src: *const POINT, cr_key: u32, pblend: *const BLENDFUNCTION, flags: u32,
    ) -> i32;
    fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *mut c_void) -> usize;
    fn FindWindowW(class_name: LPCWSTR, window_name: LPCWSTR) -> HWND;
    fn FindWindowExW(parent: HWND, after: HWND, class_name: LPCWSTR, window_name: LPCWSTR) -> HWND;
    fn GetWindowRect(hwnd: HWND, rect: *mut RECT) -> i32;
    fn IsWindowVisible(hwnd: HWND) -> i32;
    fn GetCursorPos(pt: *mut POINT) -> i32;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, item: LPCWSTR) -> i32;
    fn TrackPopupMenuEx(menu: HMENU, flags: u32, x: i32, y: i32, hwnd: HWND, params: *mut c_void) -> u32;
    fn DestroyMenu(menu: HMENU) -> i32;
    fn SetForegroundWindow(hwnd: HWND) -> i32;
    fn PostMessageW(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> i32;
    fn SetWindowLongPtrW(hwnd: HWND, index: i32, new_long: isize) -> isize;
    fn SetWindowPos(hwnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn GetWindowLongPtrW(hwnd: HWND, index: i32) -> isize;
    fn GetModuleHandleW(name: LPCWSTR) -> HINSTANCE;
    fn GetModuleFileNameW(module: HINSTANCE, buf: *mut u16, size: u32) -> u32;
    fn LoadCursorW(instance: HINSTANCE, name: LPCWSTR) -> HCURSOR;
    fn GetForegroundWindow() -> HWND;
    fn GetClassNameW(hwnd: HWND, buf: *mut u16, max_count: i32) -> i32;
    fn MonitorFromWindow(hwnd: HWND, flags: u32) -> *mut c_void;
    fn GetMonitorInfoW(monitor: *mut c_void, info: *mut MONITORINFO) -> i32;
    fn GetDpiForWindow(hwnd: HWND) -> u32;
    fn SetProcessDpiAwarenessContext(ctx: isize) -> i32;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut u32) -> u32;
    fn AttachThreadInput(attach: u32, attach_to: u32, do_attach: i32) -> i32;
    fn BringWindowToTop(hwnd: HWND) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> i32;
    fn CreateDIBSection(hdc: HDC, bmi: *const BITMAPINFOHEADER, usage: u32, bits: *mut *mut c_void, section: *mut c_void, offset: u32) -> HBITMAP;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(obj: HGDIOBJ) -> i32;
}

#[link(name = "iphlpapi")]
extern "system" {
    fn GetIfTable2(table: *mut *mut c_void) -> u32;
    fn FreeMibTable(memory: *mut c_void);
}

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        key: HKEY, sub_key: LPCWSTR, reserved: u32, class: *mut u16, options: u32,
        sam: u32, security: *mut c_void, result: *mut HKEY, disposition: *mut u32,
    ) -> i32;
    fn RegOpenKeyExW(key: HKEY, sub_key: LPCWSTR, options: u32, sam: u32, result: *mut HKEY) -> i32;
    fn RegQueryValueExW(key: HKEY, value_name: LPCWSTR, reserved: *mut u32, typ: *mut u32, data: *mut u8, size: *mut u32) -> i32;
    fn RegSetValueExW(key: HKEY, value_name: LPCWSTR, reserved: u32, typ: u32, data: *const u8, size: u32) -> i32;
    fn RegDeleteValueW(key: HKEY, value_name: LPCWSTR) -> i32;
    fn RegCloseKey(key: HKEY) -> i32;
}

// GDI+ 通过 LoadLibrary/GetProcAddress 动态加载，避免依赖 mingw 的 gdiplus 导入库
type FnStartup = unsafe extern "system" fn(*mut usize, *const GdiplusStartupInput, *mut c_void) -> i32;
type FnCreateBitmapFromScan0 = unsafe extern "system" fn(i32, i32, i32, i32, *mut u8, *mut *mut c_void) -> i32;
type FnImage = unsafe extern "system" fn(*mut c_void) -> i32;
type FnGetGraphics = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
type FnGraphics = unsafe extern "system" fn(*mut c_void) -> i32;
type FnGraphicsClear = unsafe extern "system" fn(*mut c_void, u32) -> i32;
type FnSetHint = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnCreateFamily = unsafe extern "system" fn(LPCWSTR, *mut c_void, *mut *mut c_void) -> i32;
type FnCreateFont = unsafe extern "system" fn(*mut c_void, f32, i32, i32, *mut *mut c_void) -> i32;
type FnCreateFill = unsafe extern "system" fn(u32, *mut *mut c_void) -> i32;
type FnGetTypographic = unsafe extern "system" fn(*mut *mut c_void) -> i32;
type FnMeasure = unsafe extern "system" fn(*mut c_void, LPCWSTR, i32, *mut c_void, *const RectF, *mut c_void, *mut RectF, *mut i32, *mut i32) -> i32;
type FnDraw = unsafe extern "system" fn(*mut c_void, LPCWSTR, i32, *mut c_void, *const RectF, *mut c_void, *mut c_void) -> i32;
type FnFlush = unsafe extern "system" fn(*mut c_void, i32) -> i32;
type FnObj = unsafe extern "system" fn(*mut c_void) -> i32;
type FnCreatePath = unsafe extern "system" fn(i32, *mut *mut c_void) -> i32;
type FnAddPathArc = unsafe extern "system" fn(*mut c_void, f32, f32, f32, f32, f32, f32) -> i32;
type FnClosePathFigure = unsafe extern "system" fn(*mut c_void) -> i32;
type FnFillPath = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;
type FnCreatePen = unsafe extern "system" fn(u32, f32, i32, *mut *mut c_void) -> i32;
type FnDrawPath = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> i32;

struct GdiPlus {
    startup: FnStartup,
    create_bitmap_from_scan0: FnCreateBitmapFromScan0,
    dispose_image: FnImage,
    get_image_graphics_context: FnGetGraphics,
    delete_graphics: FnGraphics,
    graphics_clear: FnGraphicsClear,
    set_text_rendering_hint: FnSetHint,
    create_font_family_from_name: FnCreateFamily,
    delete_font_family: FnObj,
    create_font: FnCreateFont,
    delete_font: FnObj,
    create_solid_fill: FnCreateFill,
    delete_brush: FnObj,
    string_format_get_generic_typographic: FnGetTypographic,
    delete_string_format: FnObj,
    measure_string: FnMeasure,
    draw_string: FnDraw,
    flush: FnFlush,
    create_path: FnCreatePath,
    add_path_arc: FnAddPathArc,
    close_path_figure: FnClosePathFigure,
    fill_path: FnFillPath,
    create_pen: FnCreatePen,
    draw_path: FnDrawPath,
    delete_pen: FnObj,
    delete_path: FnObj,
}
unsafe impl Send for GdiPlus {}
unsafe impl Sync for GdiPlus {}

static GDIP: OnceLock<GdiPlus> = OnceLock::new();

fn gdip() -> &'static GdiPlus {
    GDIP.get().expect("gdiplus not loaded")
}

unsafe fn load_gdiplus() -> bool {
    let h = LoadLibraryW(wide("gdiplus.dll").as_ptr());
    if h.is_null() {
        return false;
    }
    unsafe fn sym<T: Copy>(h: *mut c_void, name: &str) -> Option<T> {
        let mut n: Vec<u8> = name.as_bytes().to_vec();
        n.push(0);
        let p = GetProcAddress(h, n.as_ptr());
        if p.is_null() { None } else { Some(std::mem::transmute_copy(&p)) }
    }
    macro_rules! get {
        ($name:literal) => {
            match sym(h, $name) { Some(f) => f, None => { debug_log(&format!("missing gdiplus symbol: {}", $name)); return false; } }
        };
    }
    let g = GdiPlus {
        startup: get!("GdiplusStartup"),
        create_bitmap_from_scan0: get!("GdipCreateBitmapFromScan0"),
        dispose_image: get!("GdipDisposeImage"),
        get_image_graphics_context: get!("GdipGetImageGraphicsContext"),
        delete_graphics: get!("GdipDeleteGraphics"),
        graphics_clear: get!("GdipGraphicsClear"),
        set_text_rendering_hint: get!("GdipSetTextRenderingHint"),
        create_font_family_from_name: get!("GdipCreateFontFamilyFromName"),
        delete_font_family: get!("GdipDeleteFontFamily"),
        create_font: get!("GdipCreateFont"),
        delete_font: get!("GdipDeleteFont"),
        create_solid_fill: get!("GdipCreateSolidFill"),
        delete_brush: get!("GdipDeleteBrush"),
        string_format_get_generic_typographic: get!("GdipStringFormatGetGenericTypographic"),
        delete_string_format: get!("GdipDeleteStringFormat"),
        measure_string: get!("GdipMeasureString"),
        draw_string: get!("GdipDrawString"),
        flush: get!("GdipFlush"),
        create_path: get!("GdipCreatePath"),
        add_path_arc: get!("GdipAddPathArc"),
        close_path_figure: get!("GdipClosePathFigure"),
        fill_path: get!("GdipFillPath"),
        create_pen: get!("GdipCreatePen1"),
        draw_path: get!("GdipDrawPath"),
        delete_pen: get!("GdipDeletePen"),
        delete_path: get!("GdipDeletePath"),
    };
    let _ = GDIP.set(g);
    true
}

// ============================ 常量 ============================
const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const SW_HIDE: i32 = 0;
const SW_SHOWNOACTIVATE: i32 = 4;
const GWLP_USERDATA: i32 = -21;
const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_SETTINGCHANGE: u32 = 0x001A;
const WM_DISPLAYCHANGE: u32 = 0x007E;
const WM_TIMER: u32 = 0x0113;
const WM_MOUSEACTIVATE: u32 = 0x0021;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_NULL: u32 = 0;
const MA_NOACTIVATE: isize = 3;
const HWND_TOPMOST: HWND = -1isize as HWND;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOACTIVATE: u32 = 0x0010;
const ULW_ALPHA: u32 = 2;
const AC_SRC_OVER: u8 = 0;
const AC_SRC_ALPHA: u8 = 1;
const DIB_RGB_COLORS: u32 = 0;
const PIXEL_FORMAT_PARGB: i32 = 0x000E_200B;

const MF_STRING: u32 = 0x0000;
const MF_CHECKED: u32 = 0x0008;
const MF_SEPARATOR: u32 = 0x0800;
const MF_POPUP: u32 = 0x0010;
const MF_GRAYED: u32 = 0x0001;
const TPM_RETURNCMD: u32 = 0x0100;
const TPM_RIGHTBUTTON: u32 = 0x0002;
const TPM_NONOTIFY: u32 = 0x0080;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001u32 as usize as HKEY;
const KEY_QUERY_VALUE: u32 = 0x0001;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const REG_DWORD: u32 = 4;
const ERROR_SUCCESS: i32 = 0;

const APP_REG_KEY: &str = "Software\\NetSpeedMonitor";
const RUN_REG_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
const RUN_VALUE: &str = "NetSpeedMonitor";

// 配色方案：每套主题各自提供深色 / 浅色两种变体
// 颜色均为 ARGB：up/down 为上传下载强调色，fg 主文字色，muted 单位弱化色，pill_* 为卡片背景与描边
#[derive(Clone, Copy)]
struct Colors {
    up: u32,
    down: u32,
    fg: u32,
    muted: u32,
    pill_bg: u32,
    pill_border: u32,
}

struct Palette {
    name: &'static str,
    dark: Colors,
    light: Colors,
}

const PALETTES: &[Palette] = &[
    Palette {
        name: "经典",
        dark: Colors { up: 0xFFFF_B454, down: 0xFF5C_C8FF, fg: 0xFFF2_F2F2, muted: 0xFFA8_A8A8, pill_bg: 0xCC17_1A21, pill_border: 0x33FF_FFFF },
        light: Colors { up: 0xFFC2_410C, down: 0xFF03_69A1, fg: 0xFF1A_1A1A, muted: 0xFF5E_5E5E, pill_bg: 0xD9FF_FFFF, pill_border: 0x2600_0000 },
    },
    Palette {
        name: "霓虹",
        dark: Colors { up: 0xFFFF_5CCF, down: 0xFF3C_E6FF, fg: 0xFFF7_F5FF, muted: 0xFFA9_A3C4, pill_bg: 0xCC14_122B, pill_border: 0x55FF_5CCF },
        light: Colors { up: 0xFFC2_188F, down: 0xFF00_83A8, fg: 0xFF1B_1633, muted: 0xFF63_5C80, pill_bg: 0xD9FF_FFFF, pill_border: 0x40C2_188F },
    },
    Palette {
        name: "森林",
        dark: Colors { up: 0xFFA8_E063, down: 0xFF3F_D9B0, fg: 0xFFF1_FAF2, muted: 0xFF9D_B8A6, pill_bg: 0xCC11_201A, pill_border: 0x403F_D9B0 },
        light: Colors { up: 0xFF3F_7F16, down: 0xFF0E_7C6B, fg: 0xFF10_231A, muted: 0xFF4F_6B5D, pill_bg: 0xD9FF_FFFF, pill_border: 0x3F3F_7F16 },
    },
    Palette {
        name: "暖阳",
        dark: Colors { up: 0xFFFF_C15E, down: 0xFFFF_7B72, fg: 0xFFFF_F6EA, muted: 0xFFC9_B49E, pill_bg: 0xCC27_1811, pill_border: 0x40FF_C15E },
        light: Colors { up: 0xFFB8_5C00, down: 0xFFC2_372E, fg: 0xFF2A_1A10, muted: 0xFF7A_6250, pill_bg: 0xD9FF_FDF9, pill_border: 0x3FB8_5C00 },
    },
    Palette {
        name: "樱花",
        dark: Colors { up: 0xFFFF_9EC7, down: 0xFFC9_A7FF, fg: 0xFFFF_F3F8, muted: 0xFFC4_A9BA, pill_bg: 0xCC24_1A22, pill_border: 0x40FF_9EC7 },
        light: Colors { up: 0xFFC9_3B78, down: 0xFF7A_4FD0, fg: 0xFF2A_1622, muted: 0xFF7C_5F70, pill_bg: 0xD9FF_FFFF, pill_border: 0x3FC9_3B78 },
    },
    Palette {
        name: "极光",
        dark: Colors { up: 0xFF63_F5B0, down: 0xFF6A_A8FF, fg: 0xFFF0_F7FF, muted: 0xFF9C_B0C4, pill_bg: 0xCC10_1C26, pill_border: 0x4063_F5B0 },
        light: Colors { up: 0xFF0E_8A62, down: 0xFF25_57C7, fg: 0xFF10_1C26, muted: 0xFF52_6A7E, pill_bg: 0xD9FF_FFFF, pill_border: 0x3F0E_8A62 },
    },
    Palette {
        name: "赛博",
        dark: Colors { up: 0xFFFF_E14D, down: 0xFF7A_5CFF, fg: 0xFFF4_F1FF, muted: 0xFFA6_A0C8, pill_bg: 0xCC17_122B, pill_border: 0x40FF_E14D },
        light: Colors { up: 0xFF9A_7B00, down: 0xFF4B_32C3, fg: 0xFF1A_1430, muted: 0xFF6B_6488, pill_bg: 0xD9FF_FFFF, pill_border: 0x3F9A_7B00 },
    },
    Palette {
        name: "极简",
        dark: Colors { up: 0xFFED_EDED, down: 0xFFB8_B8B8, fg: 0xFFF2_F2F2, muted: 0xFF96_9696, pill_bg: 0xCC1C_1C1C, pill_border: 0x33FF_FFFF },
        light: Colors { up: 0xFF22_2222, down: 0xFF66_6666, fg: 0xFF1A_1A1A, muted: 0xFF6A_6A6A, pill_bg: 0xD9FF_FFFF, pill_border: 0x2600_0000 },
    },
];

const TRAY_GAP: i32 = 10;

// ============================ 工具函数 ============================
fn wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn debug_log(msg: &str) {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    let enabled = *ENABLED.get_or_init(|| std::env::var_os("NETSPEED_DEBUG").is_some());
    if !enabled {
        return;
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("NetSpeedMonitor.log")) {
        let _ = writeln!(f, "{}", msg);
    }
}

// ============================ 注册表 ============================
fn reg_open(sub_key: &str, sam: u32) -> Option<HKEY> {
    let sub = wide(sub_key);
    let mut key: HKEY = ptr::null_mut();
    let rc = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, sam, &mut key) };
    if rc == ERROR_SUCCESS { Some(key) } else { None }
}

fn reg_get_string(sub_key: &str, value: &str) -> Option<String> {
    let key = reg_open(sub_key, KEY_QUERY_VALUE)?;
    let name = wide(value);
    let mut typ: u32 = 0;
    let mut size: u32 = 0;
    let mut rc = unsafe { RegQueryValueExW(key, name.as_ptr(), ptr::null_mut(), &mut typ, ptr::null_mut(), &mut size) };
    let mut out = None;
    if rc == ERROR_SUCCESS {
        let mut buf = vec![0u8; size as usize + 2];
        let mut size2 = buf.len() as u32;
        rc = unsafe { RegQueryValueExW(key, name.as_ptr(), ptr::null_mut(), &mut typ, buf.as_mut_ptr(), &mut size2) };
        if rc == ERROR_SUCCESS && typ == REG_SZ {
            let words: Vec<u16> = buf.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            let end = words.iter().position(|&c| c == 0).unwrap_or(words.len());
            out = Some(String::from_utf16_lossy(&words[..end]));
        }
    }
    unsafe { RegCloseKey(key) };
    out
}

fn reg_get_u32(sub_key: &str, value: &str) -> Option<u32> {
    let key = reg_open(sub_key, KEY_QUERY_VALUE)?;
    let name = wide(value);
    let mut typ: u32 = 0;
    let mut data: u32 = 0;
    let mut size: u32 = 4;
    let rc = unsafe {
        RegQueryValueExW(key, name.as_ptr(), ptr::null_mut(), &mut typ, &mut data as *mut u32 as *mut u8, &mut size)
    };
    unsafe { RegCloseKey(key) };
    if rc == ERROR_SUCCESS { Some(data) } else { None }
}

fn reg_set_string(sub_key: &str, value: &str, data: &str) -> bool {
    reg_write(sub_key, value, REG_SZ, wide(data).iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>().as_slice())
}

fn reg_set_u32(sub_key: &str, value: &str, data: u32) -> bool {
    reg_write(sub_key, value, REG_DWORD, &data.to_le_bytes())
}

fn reg_write(sub_key: &str, value: &str, typ: u32, bytes: &[u8]) -> bool {
    let sub = wide(sub_key);
    let mut key: HKEY = ptr::null_mut();
    let rc = unsafe {
        RegCreateKeyExW(HKEY_CURRENT_USER, sub.as_ptr(), 0, ptr::null_mut(), 0, KEY_QUERY_VALUE | KEY_SET_VALUE, ptr::null_mut(), &mut key, ptr::null_mut())
    };
    if rc != ERROR_SUCCESS {
        return false;
    }
    let name = wide(value);
    let rc2 = unsafe { RegSetValueExW(key, name.as_ptr(), 0, typ, bytes.as_ptr(), bytes.len() as u32) };
    unsafe { RegCloseKey(key) };
    rc2 == ERROR_SUCCESS
}

fn reg_delete_value(sub_key: &str, value: &str) -> bool {
    let Some(key) = reg_open(sub_key, KEY_SET_VALUE) else { return false };
    let name = wide(value);
    let rc = unsafe { RegDeleteValueW(key, name.as_ptr()) };
    unsafe { RegCloseKey(key) };
    rc == ERROR_SUCCESS
}

fn is_autostart_enabled() -> bool {
    reg_get_string(RUN_REG_KEY, RUN_VALUE).is_some()
}

fn set_autostart(enable: bool, exe_path: &str) -> bool {
    if enable {
        reg_set_string(RUN_REG_KEY, RUN_VALUE, &format!("\"{}\"", exe_path))
    } else {
        reg_delete_value(RUN_REG_KEY, RUN_VALUE)
    }
}

fn system_uses_light_theme() -> bool {
    reg_get_u32(PERSONALIZE_KEY, "SystemUsesLightTheme").map(|v| v != 0).unwrap_or(false)
}

// ============================ 网卡流量 (GetIfTable2) ============================
// MIB_IF_ROW2 布局（x64, 行跨度 1352 字节；表头 8 字节后为行数组）
const IF2_HEADER: usize = 8;
const IF2_STRIDE: usize = 1352;
const IF2_OFF_ALIAS: usize = 28;    // WCHAR[257]
const IF2_OFF_DESC: usize = 542;    // WCHAR[257]
const IF2_OFF_TYPE: usize = 1128;
const IF2_OFF_OPER: usize = 1156;
const IF2_OFF_IN: usize = 1208;     // ULONG64 InOctets
const IF2_OFF_OUT: usize = 1280;    // ULONG64 OutOctets

const IF_TYPE_SOFTWARE_LOOPBACK: u32 = 24;
const IF_TYPE_TUNNEL: u32 = 131;
const IF_OPER_STATUS_UP: u32 = 1;

struct IfRow {
    if_type: u32,
    oper: u32,
    desc: String,
    in_octets: u64,
    out_octets: u64,
}

unsafe fn read_wide_field(base: *const u8, offset: usize) -> String {
    let mut len = 0usize;
    while len < 257 {
        let c = *(base.add(offset + len * 2) as *const u16);
        if c == 0 { break; }
        len += 1;
    }
    let slice = std::slice::from_raw_parts(base.add(offset) as *const u16, len);
    String::from_utf16_lossy(slice).trim().to_string()
}

fn read_interface_rows() -> Vec<IfRow> {
    let mut rows: Vec<IfRow> = Vec::new();
    unsafe {
        let mut table: *mut c_void = ptr::null_mut();
        let rc = GetIfTable2(&mut table);
        if rc != 0 || table.is_null() {
            debug_log(&format!("GetIfTable2 failed rc={}", rc));
            return rows;
        }
        let base = table as *const u8;
        let count = ptr::read_unaligned(base as *const u32) as usize;
        for i in 0..count {
            let row = base.add(IF2_HEADER + i * IF2_STRIDE);
            let mut desc = read_wide_field(row, IF2_OFF_DESC);
            if desc.is_empty() {
                desc = read_wide_field(row, IF2_OFF_ALIAS);
            }
            rows.push(IfRow {
                if_type: ptr::read_unaligned(row.add(IF2_OFF_TYPE) as *const u32),
                oper: ptr::read_unaligned(row.add(IF2_OFF_OPER) as *const u32),
                desc,
                in_octets: ptr::read_unaligned(row.add(IF2_OFF_IN) as *const u64),
                out_octets: ptr::read_unaligned(row.add(IF2_OFF_OUT) as *const u64),
            });
        }
        FreeMibTable(table);
    }
    rows
}

fn is_virtual_adapter(desc_lower: &str) -> bool {
    const KEYS: &[&str] = &[
        "virtual", "vethernet", "hyper-v", "vmware", "virtualbox", "loopback", "tap-windows",
        "wintun", "wireguard", "tailscale", "zerotier", "vpn", "npcap", "bluetooth", "pseudo",
        "isatap", "teredo", "miniport", "ras async", "kernel debug", "wi-fi direct", "hosted network",
        "openvpn", "anyconnect", "sangfor", "easyconnect", "clash", "mihomo", "sing-box", "proxy",
        "unknown adapter", "kernel filter", "wan miniport", "wfp", "qos packet scheduler",
    ];
    KEYS.iter().any(|k| desc_lower.contains(k))
}

struct TrafficSample {
    in_octets: u64,
    out_octets: u64,
}

fn sample_traffic(selected: &str) -> TrafficSample {
    let rows = read_interface_rows();
    let mut total_in: u64 = 0;
    let mut total_out: u64 = 0;
    let manual = !selected.is_empty();
    for row in &rows {
        if row.oper != IF_OPER_STATUS_UP {
            continue;
        }
        if row.if_type == IF_TYPE_SOFTWARE_LOOPBACK || row.if_type == IF_TYPE_TUNNEL {
            continue;
        }
        if manual {
            if row.desc != selected {
                continue;
            }
        } else {
            let lower = row.desc.to_lowercase();
            if is_virtual_adapter(&lower) {
                continue;
            }
        }
        total_in = total_in.wrapping_add(row.in_octets);
        total_out = total_out.wrapping_add(row.out_octets);
    }
    TrafficSample { in_octets: total_in, out_octets: total_out }
}

/// 列出可供菜单选择的活动网卡（去重，不含回环/隧道）
fn list_active_interfaces() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for row in read_interface_rows() {
        if row.oper != IF_OPER_STATUS_UP {
            continue;
        }
        if row.if_type == IF_TYPE_SOFTWARE_LOOPBACK || row.if_type == IF_TYPE_TUNNEL {
            continue;
        }
        if row.desc.is_empty() || out.contains(&row.desc) {
            continue;
        }
        out.push(row.desc);
    }
    out
}

// ============================ 格式化 ============================
/// 固定单位下的数值格式：数值越大保留的小数位越少，避免位数过宽
fn fmt_scaled(v: f64) -> String {
    if v >= 100.0 {
        format!("{:.0}", v)
    } else if v >= 10.0 {
        format!("{:.1}", v)
    } else {
        format!("{:.2}", v)
    }
}

/// 返回 (数值文本, 单位)，数值与单位分开绘制以便分别着色、右对齐
/// unit_mode: 0 自动切换, 1 固定 KB/s, 2 固定 MB/s, 3 固定 GB/s
/// 自动切换：≥1 GB/s 用 GB/s，≥1 MB/s 用 MB/s，其余用 KB/s（不再显示 B/s）
fn fmt_rate(bytes_per_sec: f64, unit_mode: u32) -> (String, &'static str) {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let bytes = bytes_per_sec.max(0.0);
    match unit_mode {
        1 => (fmt_scaled(bytes / KB), "KB/s"),
        2 => (fmt_scaled(bytes / MB), "MB/s"),
        3 => (fmt_scaled(bytes / GB), "GB/s"),
        _ => {
            if bytes >= GB {
                (fmt_scaled(bytes / GB), "GB/s")
            } else if bytes >= MB {
                (fmt_scaled(bytes / MB), "MB/s")
            } else {
                (fmt_scaled(bytes / KB), "KB/s")
            }
        }
    }
}

// ============================ GDI+ 绘制 ============================
struct FontRes {
    family: *mut c_void,
    font: *mut c_void,
    px: i32,
}

fn create_font(px: i32, bold: bool) -> Option<FontRes> {
    unsafe {
        let mut family: *mut c_void = ptr::null_mut();
        let names = ["Segoe UI", "Microsoft YaHei UI", "Arial"];
        let mut ok = false;
        for n in names {
            let w = wide(n);
            if (gdip().create_font_family_from_name)(w.as_ptr(), ptr::null_mut(), &mut family) == 0 && !family.is_null() {
                ok = true;
                break;
            }
        }
        if !ok {
            return None;
        }
        let mut font: *mut c_void = ptr::null_mut();
        // UnitPixel = 2, FontStyleBold = 1 / FontStyleRegular = 0
        let style = if bold { 1 } else { 0 };
        if (gdip().create_font)(family, px as f32, style, 2, &mut font) != 0 || font.is_null() {
            (gdip().delete_font_family)(family);
            return None;
        }
        Some(FontRes { family, font, px })
    }
}

fn destroy_font(f: &FontRes) {
    unsafe {
        if !f.font.is_null() { (gdip().delete_font)(f.font); }
        if !f.family.is_null() { (gdip().delete_font_family)(f.family); }
    }
}

/// 测量文本墨迹宽高及相对布局原点的偏移；返回 (width, height, x, y)
fn measure_text(g: *mut c_void, font: *mut c_void, fmt: *mut c_void, text: &str) -> (f32, f32, f32, f32) {
    let w: Vec<u16> = text.encode_utf16().collect();
    let rect = RectF { x: 0.0, y: 0.0, width: 4000.0, height: 1000.0 };
    let mut bb = RectF { x: 0.0, y: 0.0, width: 0.0, height: 0.0 };
    unsafe {
        (gdip().measure_string)(g, w.as_ptr(), w.len() as i32, font, &rect, fmt, &mut bb, ptr::null_mut(), ptr::null_mut());
    }
    (bb.width, bb.height, bb.x, bb.y)
}

// ============================ 应用状态 ============================
struct State {
    hwnd: HWND,
    menu_owner: HWND,
    mode: u32,       // 0 双向, 1 仅上传, 2 仅下载
    unit: u32,       // 0 自动切换, 1 KB/s, 2 MB/s, 3 GB/s
    theme: u32,      // 明暗模式: 0 跟随系统, 1 深色, 2 浅色
    palette: u32,    // 配色主题索引 (PALETTES)
    layout: u32,     // 0 上下双行, 1 左右单行
    backdrop: u32,   // 0 透明, 1 卡片背景
    font_size: u32,  // 0 小, 1 标准, 2 大
    arrow_style: u32, // 0 箭头 ↑↓, 1 三角 ▲▼, 2 无符号
    iface: String,
    exe_path: String,

    has_prev: bool,
    prev_tick: u64,
    prev_in: u64,
    prev_out: u64,
    speed_in: f64,
    speed_out: f64,

    visible: bool,
    font: Option<FontRes>,
    arrow_font: Option<FontRes>,
    font_taskbar_h: i32,
    font_size_used: u32,

    memdc: HDC,
    hbmp: HBITMAP,
    bits: *mut u8,
    dib_w: i32,
    dib_h: i32,

    scratch_bmp: *mut c_void,
    scratch_g: *mut c_void,
    fmt: *mut c_void,
}

impl State {
    fn ensure_font(&mut self, taskbar_h: i32) -> bool {
        if self.font.is_some()
            && self.arrow_font.is_some()
            && self.font_taskbar_h == taskbar_h
            && self.font_size_used == self.font_size
        {
            return true;
        }
        if let Some(old) = self.font.take() {
            destroy_font(&old);
        }
        if let Some(old) = self.arrow_font.take() {
            destroy_font(&old);
        }
        // 字号为任务栏高度的比例：小 21.5% / 标准 24.5% / 大 28.5%（150% 缩放下标准约 18px）
        let ratio = match self.font_size {
            0 => 0.215,
            2 => 0.285,
            _ => 0.245,
        };
        let px = ((taskbar_h as f32) * ratio).round() as i32;
        let px = px.clamp(9, 34);
        self.font = create_font(px, false);
        self.arrow_font = create_font(px, true);
        self.font_taskbar_h = taskbar_h;
        self.font_size_used = self.font_size;
        self.font.is_some() && self.arrow_font.is_some()
    }

    fn free_dib(&mut self) {
        unsafe {
            if !self.memdc.is_null() {
                if !self.hbmp.is_null() {
                    SelectObject(self.memdc, ptr::null_mut());
                    DeleteObject(self.hbmp);
                }
                DeleteDC(self.memdc);
                self.memdc = ptr::null_mut();
                self.hbmp = ptr::null_mut();
            }
            self.bits = ptr::null_mut();
            self.dib_w = 0;
            self.dib_h = 0;
        }
    }

    fn ensure_dib(&mut self, w: i32, h: i32) -> bool {
        if !self.memdc.is_null() && self.dib_w == w && self.dib_h == h && !self.bits.is_null() {
            return true;
        }
        self.free_dib();
        unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() { return false; }
            let bmi = BITMAPINFOHEADER {
                bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                bi_width: w,
                bi_height: -h,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0, // BI_RGB
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            };
            let mut bits: *mut c_void = ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(dc);
                return false;
            }
            SelectObject(dc, bmp);
            self.memdc = dc;
            self.hbmp = bmp;
            self.bits = bits as *mut u8;
            self.dib_w = w;
            self.dib_h = h;
            true
        }
    }

    fn hide(&mut self) {
        if self.visible {
            unsafe { ShowWindow(self.hwnd, SW_HIDE); }
            self.visible = false;
        }
    }
}

// ============================ 任务栏定位 ============================
unsafe fn window_rect(hwnd: HWND) -> Option<RECT> {
    if hwnd.is_null() { return None; }
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    if GetWindowRect(hwnd, &mut r) == 0 { return None; }
    Some(r)
}

unsafe fn foreground_is_fullscreen(own_hwnd: HWND, taskbar: HWND) -> bool {
    let fg = GetForegroundWindow();
    if fg.is_null() || fg == own_hwnd || fg == taskbar {
        return false;
    }
    let mut class_buf = [0u16; 128];
    let n = GetClassNameW(fg, class_buf.as_mut_ptr(), class_buf.len() as i32);
    let class = String::from_utf16_lossy(&class_buf[..n.max(0) as usize]);
    if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow") {
        return false;
    }
    let Some(fr) = window_rect(fg) else { return false };
    let mon = MonitorFromWindow(fg, 2); // MONITOR_DEFAULTTONEAREST
    if mon.is_null() { return false; }
    let mut mi = MONITORINFO { cb_size: std::mem::size_of::<MONITORINFO>() as u32, rc_monitor: RECT { left: 0, top: 0, right: 0, bottom: 0 }, rc_work: RECT { left: 0, top: 0, right: 0, bottom: 0 }, dw_flags: 0 };
    if GetMonitorInfoW(mon, &mut mi) == 0 { return false; }
    let m = mi.rc_monitor;
    fr.left <= m.left && fr.top <= m.top && fr.right >= m.right && fr.bottom >= m.bottom
}

/// 计算挂靠位置：返回 Some((x, y, taskbar_h))
unsafe fn compute_anchor(state: &State) -> Option<(i32, i32)> {
    let taskbar = FindWindowW(wide("Shell_TrayWnd").as_ptr(), ptr::null());
    if taskbar.is_null() || IsWindowVisible(taskbar) == 0 {
        return None;
    }
    let tb = window_rect(taskbar)?;
    let tb_h = tb.bottom - tb.top;
    let tb_w = tb.right - tb.left;
    if tb_h < 20 || tb_w < 100 {
        // 任务栏自动隐藏（只剩极窄边缘）
        return None;
    }
    if foreground_is_fullscreen(state.hwnd, taskbar) {
        return None;
    }
    let dpi = {
        let d = GetDpiForWindow(taskbar);
        if d == 0 { 96 } else { d }
    };
    // 托盘区域左边界
    let tray = FindWindowExW(taskbar, ptr::null_mut(), wide("TrayNotifyWnd").as_ptr(), ptr::null());
    let mut right_edge;
    if !tray.is_null() {
        if let Some(tr) = window_rect(tray) {
            let tw = tr.right - tr.left;
            if tw > 40 && tw < tb_w / 2 {
                right_edge = tr.left - (TRAY_GAP as i64 * dpi as i64 / 96) as i32;
                return Some((right_edge.max(tb.left + 2), tb_h)); // x 在调用处按窗口宽度调整
            }
        }
    }
    // 回退：按系统托盘估算宽度
    right_edge = tb.right - (230i64 * dpi as i64 / 96) as i32;
    let _ = &mut right_edge;
    Some((right_edge.max(tb.left + 2), tb_h))
}

// ============================ 渲染 ============================
/// 绘制一段文字：x/y 为墨迹包围盒左上角（已考虑字形偏移），由调用方换算成布局矩形
unsafe fn draw_label(g: *mut c_void, font: *mut c_void, fmt: *mut c_void, text: &str, x: f32, y: f32, color: u32) {
    let w: Vec<u16> = text.encode_utf16().collect();
    let mut brush: *mut c_void = ptr::null_mut();
    if (gdip().create_solid_fill)(color, &mut brush) == 0 && !brush.is_null() {
        let rect = RectF { x: x.round(), y, width: w.len() as f32 * 120.0 + 60.0, height: 240.0 };
        (gdip().draw_string)(g, w.as_ptr(), w.len() as i32, font, &rect, fmt, brush);
        (gdip().delete_brush)(brush);
    }
}

/// 构造圆角矩形路径（胶囊形），调用方负责 GdipDeletePath
unsafe fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> *mut c_void {
    let mut path: *mut c_void = ptr::null_mut();
    if (gdip().create_path)(0, &mut path) != 0 || path.is_null() {
        return ptr::null_mut();
    }
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let d = r * 2.0;
    let g = gdip();
    (g.add_path_arc)(path, x, y, d, d, 180.0, 90.0);
    (g.add_path_arc)(path, x + w - d, y, d, d, 270.0, 90.0);
    (g.add_path_arc)(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
    (g.add_path_arc)(path, x, y + h - d, d, d, 90.0, 90.0);
    (g.close_path_figure)(path);
    path
}

unsafe fn render(state: &mut State) {
    let Some((right_edge, taskbar_h)) = compute_anchor(state) else {
        state.hide();
        return;
    };
    let taskbar = FindWindowW(wide("Shell_TrayWnd").as_ptr(), ptr::null());
    let tb = window_rect(taskbar).unwrap_or(RECT { left: 0, top: 0, right: 0, bottom: 0 });

    if !state.ensure_font(taskbar_h) || state.fmt.is_null() || state.scratch_g.is_null() {
        return;
    }
    let (font_ptr, font_px) = match state.font.as_ref() { Some(f) => (f.font, f.px), None => return };
    let arrow_font_ptr = match state.arrow_font.as_ref() { Some(f) => f.font, None => return };
    let f = font_px as f32;
    let sg = state.scratch_g;
    let fmt = state.fmt;

    // 明暗模式 + 配色主题
    let light = match state.theme {
        1 => false,
        2 => true,
        _ => system_uses_light_theme(),
    };
    let pal_idx = (state.palette as usize).min(PALETTES.len() - 1);
    let colors = if light { PALETTES[pal_idx].light } else { PALETTES[pal_idx].dark };

    // 组装条目：上行上传，下行下载
    let unit_mode = state.unit;
    let (up_val, up_unit) = fmt_rate(state.speed_out, unit_mode);
    let (down_val, down_unit) = fmt_rate(state.speed_in, unit_mode);
    let (up_arrow, down_arrow) = match state.arrow_style {
        1 => ("▲", "▼"),
        2 => ("", ""),
        _ => ("↑", "↓"),
    };
    let show_arrows = state.arrow_style != 2;
    struct Item {
        arrow: &'static str,
        accent: u32,
        value: String,
        unit: &'static str,
    }
    let up_item = Item { arrow: up_arrow, accent: colors.up, value: up_val, unit: up_unit };
    let down_item = Item { arrow: down_arrow, accent: colors.down, value: down_val, unit: down_unit };
    let items: Vec<Item> = match state.mode {
        1 => vec![up_item],
        2 => vec![down_item],
        _ => vec![up_item, down_item],
    };

    // 度量：全部基于墨迹包围盒，保证视觉对齐
    let (_rw, ref_h, _rx, ref_y) = measure_text(sg, font_ptr, fmt, "↑ 888.8 KB/s");
    let (up_aw, up_ax) = if show_arrows {
        let (w, _, x, _) = measure_text(sg, arrow_font_ptr, fmt, up_arrow);
        (w, x)
    } else {
        (0.0, 0.0)
    };
    let (down_aw, down_ax) = if show_arrows {
        let (w, _, x, _) = measure_text(sg, arrow_font_ptr, fmt, down_arrow);
        (w, x)
    } else {
        (0.0, 0.0)
    };
    let arrow_col_w = if show_arrows { up_aw.max(down_aw).ceil() } else { 0.0 };
    // 数值列按参考宽度固定（像位图字体一样不随数字跳动）；异常大值时动态扩展
    let (ref_vw, _rh, _rx2, _ry2) = measure_text(sg, font_ptr, fmt, "888.8");
    let mut value_col_w = ref_vw;
    let mut unit_col_w: f32 = 0.0;
    for u in ["KB/s", "MB/s", "GB/s"] {
        let (uw, _, _, _) = measure_text(sg, font_ptr, fmt, u);
        if uw > unit_col_w { unit_col_w = uw; }
    }
    // (数值宽, 数值 x 偏移, 单位 x 偏移, 符号 x 偏移)
    let mut metrics: Vec<(f32, f32, f32, f32)> = Vec::new();
    for it in &items {
        let (vw, _, vx, _) = measure_text(sg, font_ptr, fmt, &it.value);
        let (_uw, _, ux, _) = measure_text(sg, font_ptr, fmt, it.unit);
        let ax = if !show_arrows {
            0.0
        } else if it.arrow == up_arrow {
            up_ax
        } else {
            down_ax
        };
        if vw > value_col_w { value_col_w = vw; }
        metrics.push((vw, vx, ux, ax));
    }
    let value_col_w = value_col_w.ceil();
    let unit_col_w = unit_col_w.ceil();

    // 间距全部随字号等比缩放；卡片背景时加宽左右/上下留白
    let card = state.backdrop == 1;
    let pad_x = (f * if card { 0.62 } else { 0.36 }).round().max(4.0);
    let pad_y = (f * if card { 0.36 } else { 0.30 }).round().max(3.0);
    let gap_arrow = if show_arrows { (f * 0.26).round().max(2.0) } else { 0.0 };
    let gap_unit = (f * 0.20).round().max(2.0);
    let pitch = (f * 1.18).round().max(f + 2.0);
    let gap_item = (f * 0.72).round().max(4.0);

    let inline = state.layout == 1 && items.len() == 2;
    let block_w = arrow_col_w + gap_arrow + value_col_w + gap_unit + unit_col_w;
    let content_w = if inline { block_w * 2.0 + gap_item } else { block_w };
    let line_count = if inline { 1 } else { items.len() };
    let content_h = (line_count as f32 - 1.0) * pitch + ref_h;
    let win_w = (pad_x * 2.0 + content_w).ceil().max(30.0) as i32;
    let win_h = (pad_y * 2.0 + content_h).ceil().max(14.0) as i32;

    if !state.ensure_dib(win_w, win_h) {
        return;
    }
    // 清空位图（全透明）
    ptr::write_bytes(state.bits, 0u8, (win_w * win_h * 4) as usize);

    // GDI+ 在位图内存上绘制
    let mut bmp: *mut c_void = ptr::null_mut();
    if (gdip().create_bitmap_from_scan0)(win_w, win_h, win_w * 4, PIXEL_FORMAT_PARGB, state.bits, &mut bmp) != 0 || bmp.is_null() {
        return;
    }
    let mut g: *mut c_void = ptr::null_mut();
    if (gdip().get_image_graphics_context)(bmp, &mut g) == 0 && !g.is_null() {
        (gdip().graphics_clear)(g, 0x0000_0000);
        (gdip().set_text_rendering_hint)(g, 3); // TextRenderingHintAntiAliasGridFit：小字号更锐利

        // 半透明圆角卡片背景（可选）
        if card {
            let path = rounded_rect_path(0.5, 0.5, win_w as f32 - 1.0, win_h as f32 - 1.0, (win_h as f32 - 1.0) * 0.5);
            if !path.is_null() {
                let mut brush: *mut c_void = ptr::null_mut();
                if (gdip().create_solid_fill)(colors.pill_bg, &mut brush) == 0 && !brush.is_null() {
                    (gdip().fill_path)(g, brush, path);
                    (gdip().delete_brush)(brush);
                }
                let mut pen: *mut c_void = ptr::null_mut();
                if (gdip().create_pen)(colors.pill_border, 1.0, 2, &mut pen) == 0 && !pen.is_null() {
                    (gdip().draw_path)(g, pen, path);
                    (gdip().delete_pen)(pen);
                }
                (gdip().delete_path)(path);
            }
        }

        for (i, it) in items.iter().enumerate() {
            let (vw, vx, ux, ax) = metrics[i];
            let x0 = if inline { pad_x + i as f32 * (block_w + gap_item) } else { pad_x };
            let line_top = if inline { pad_y } else { pad_y + i as f32 * pitch };
            let rect_y = line_top - ref_y;
            let x_val_right = x0 + arrow_col_w + gap_arrow + value_col_w;
            let x_unit = x_val_right + gap_unit;
            // 符号：强调色（粗体，视觉重量与数字平衡）
            if show_arrows {
                draw_label(g, arrow_font_ptr, fmt, it.arrow, x0 - ax, rect_y, it.accent);
            }
            // 数值：主文字色，右对齐到数值列右边界
            draw_label(g, font_ptr, fmt, &it.value, x_val_right - vw - vx, rect_y, colors.fg);
            // 单位：弱化色
            draw_label(g, font_ptr, fmt, it.unit, x_unit - ux, rect_y, colors.muted);
        }
        (gdip().flush)(g, 1); // FlushIntentionSync
        (gdip().delete_graphics)(g);
    }
    (gdip().dispose_image)(bmp);

    // 让整块区域都可接收鼠标点击（alpha=1 几乎不可见）
    let total_px = (win_w * win_h) as usize;
    for i in 0..total_px {
        let p = state.bits.add(i * 4 + 3);
        if *p == 0 { *p = 1; }
    }

    let win_x = (right_edge - win_w).max(tb.left + 2);
    let win_y = tb.top + (taskbar_h - win_h) / 2;
    let dst = POINT { x: win_x, y: win_y };
    let size = SIZE { cx: win_w, cy: win_h };
    let src = POINT { x: 0, y: 0 };
    let blend = BLENDFUNCTION { blend_op: AC_SRC_OVER, blend_flags: 0, source_constant_alpha: 255, alpha_format: AC_SRC_ALPHA };
    let ok = UpdateLayeredWindow(state.hwnd, ptr::null_mut(), &dst, &size, state.memdc, &src, 0, &blend, ULW_ALPHA);
    if ok == 0 {
        debug_log(&format!("UpdateLayeredWindow failed err={}", std::io::Error::last_os_error()));
        return;
    }
    // 任务栏同为置顶窗口，时不时会重新抢到最上层，这里每次刷新都把挂件提到置顶组最前面
    SetWindowPos(state.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    if !state.visible {
        ShowWindow(state.hwnd, SW_SHOWNOACTIVATE);
        state.visible = true;
    }
    let items_desc: Vec<String> = items.iter().map(|r| format!("{} {} {}", r.arrow, r.value, r.unit)).collect();
    debug_log(&format!(
        "render: font={}px pal={} light={} layout={} card={} win={}x{} at ({},{}) rows=[{}]",
        font_px, PALETTES[pal_idx].name, light, if inline { "inline" } else { "stack" }, card, win_w, win_h, win_x, win_y, items_desc.join(" | ")
    ));
}

// ============================ 数据采集 ============================
unsafe fn poll_traffic(state: &mut State) {
    let now = GetTickCount64();
    let sample = sample_traffic(&state.iface);
    if state.has_prev {
        let dt_ms = now.saturating_sub(state.prev_tick);
        if dt_ms > 0 {
            let dt = dt_ms as f64 / 1000.0;
            let din = sample.in_octets.wrapping_sub(state.prev_in);
            let dout = sample.out_octets.wrapping_sub(state.prev_out);
            // 计数器重置/网卡切换保护（单周期 > 8GB 视为异常）
            let din = if din > 8 * 1024 * 1024 * 1024 { 0 } else { din };
            let dout = if dout > 8 * 1024 * 1024 * 1024 { 0 } else { dout };
            state.speed_in = din as f64 / dt;
            state.speed_out = dout as f64 / dt;
        }
        state.prev_tick = now;
        state.prev_in = sample.in_octets;
        state.prev_out = sample.out_octets;
    } else {
        state.has_prev = true;
        state.prev_tick = now;
        state.prev_in = sample.in_octets;
        state.prev_out = sample.out_octets;
        state.speed_in = 0.0;
        state.speed_out = 0.0;
    }
}

// ============================ 菜单 ============================
const CMD_MODE_BOTH: u32 = 101;
const CMD_MODE_UP: u32 = 102;
const CMD_MODE_DOWN: u32 = 103;
const CMD_IFACE_AUTO: u32 = 200;
const CMD_IFACE_BASE: u32 = 210;
const CMD_UNIT_AUTO: u32 = 351;
const CMD_UNIT_KB: u32 = 352;
const CMD_UNIT_MB: u32 = 353;
const CMD_UNIT_GB: u32 = 354;
const CMD_THEME_AUTO: u32 = 301;
const CMD_THEME_DARK: u32 = 302;
const CMD_THEME_LIGHT: u32 = 303;
const CMD_AUTOSTART: u32 = 401;
const CMD_EXIT: u32 = 499;
const CMD_PALETTE_BASE: u32 = 500;   // 500..500+配色数量
const CMD_LAYOUT_STACK: u32 = 520;
const CMD_LAYOUT_INLINE: u32 = 521;
const CMD_BACKDROP_NONE: u32 = 530;
const CMD_BACKDROP_CARD: u32 = 531;
const CMD_SIZE_SMALL: u32 = 540;
const CMD_SIZE_NORMAL: u32 = 541;
const CMD_SIZE_LARGE: u32 = 542;
const CMD_ARROW_GLYPH: u32 = 550;
const CMD_ARROW_TRI: u32 = 551;
const CMD_ARROW_NONE: u32 = 552;

fn menu_item_text(s: &str, max_chars: usize) -> Vec<u16> {
    let mut t: String = s.chars().take(max_chars).collect();
    if s.chars().count() > max_chars { t.push('…'); }
    t = t.replace('&', "&&");
    wide(&t)
}

unsafe fn append_item(menu: HMENU, flags: u32, id: usize, text: &str) {
    let w = wide(text);
    AppendMenuW(menu, flags | MF_STRING, id, w.as_ptr());
}

unsafe fn append_submenu(menu: HMENU, sub: HMENU, text: &str) {
    let w = wide(text);
    AppendMenuW(menu, MF_POPUP | MF_STRING, sub as usize, w.as_ptr());
}

/// 把属主窗口强制带到前台（必要时临时附加到当前前台线程的输入队列）
unsafe fn force_foreground(owner: HWND) {
    let fg = GetForegroundWindow();
    let fg_tid = if fg.is_null() { 0 } else { GetWindowThreadProcessId(fg, ptr::null_mut()) };
    let cur_tid = GetCurrentThreadId();
    let attached = fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, 1) != 0;
    BringWindowToTop(owner);
    SetForegroundWindow(owner);
    if attached {
        AttachThreadInput(cur_tid, fg_tid, 0);
    }
}

unsafe fn show_menu(state: &mut State) {
    let main = CreatePopupMenu();
    if main.is_null() { return; }

    // 显示项目
    let show_menu = CreatePopupMenu();
    append_item(show_menu, if state.mode == 0 { MF_CHECKED } else { 0 }, CMD_MODE_BOTH as usize, "上传 + 下载");
    append_item(show_menu, if state.mode == 1 { MF_CHECKED } else { 0 }, CMD_MODE_UP as usize, "仅上传");
    append_item(show_menu, if state.mode == 2 { MF_CHECKED } else { 0 }, CMD_MODE_DOWN as usize, "仅下载");
    append_submenu(main, show_menu, "显示项目");

    // 速度单位
    let unit_menu = CreatePopupMenu();
    append_item(unit_menu, if state.unit == 0 { MF_CHECKED } else { 0 }, CMD_UNIT_AUTO as usize, "自动切换（按速度）");
    append_item(unit_menu, MF_GRAYED, 0, "≥1 MB/s 用 MB/s，否则用 KB/s");
    let _ = AppendMenuW(unit_menu, MF_SEPARATOR, 0, ptr::null());
    append_item(unit_menu, if state.unit == 1 { MF_CHECKED } else { 0 }, CMD_UNIT_KB as usize, "固定 KB/s");
    append_item(unit_menu, if state.unit == 2 { MF_CHECKED } else { 0 }, CMD_UNIT_MB as usize, "固定 MB/s");
    append_item(unit_menu, if state.unit == 3 { MF_CHECKED } else { 0 }, CMD_UNIT_GB as usize, "固定 GB/s");
    append_submenu(main, unit_menu, "速度单位");

    // 网卡
    let iface_menu = CreatePopupMenu();
    append_item(iface_menu, if state.iface.is_empty() { MF_CHECKED } else { 0 }, CMD_IFACE_AUTO as usize, "自动（全部活动网卡）");
    let _ = AppendMenuW(iface_menu, MF_SEPARATOR, 0, ptr::null());
    let interfaces = list_active_interfaces();
    let mut id_map: Vec<(u32, String)> = Vec::new();
    for (i, desc) in interfaces.iter().enumerate() {
        let id = CMD_IFACE_BASE + i as u32;
        let checked = if state.iface == *desc { MF_CHECKED } else { 0 };
        let txt = menu_item_text(desc, 46);
        AppendMenuW(iface_menu, MF_STRING | checked, id as usize, txt.as_ptr());
        id_map.push((id, desc.clone()));
    }
    if interfaces.is_empty() {
        append_item(iface_menu, MF_GRAYED, 0, "（无活动网卡）");
    }
    append_submenu(main, iface_menu, "监测网卡");

    // 外观样式：配色主题 / 明暗模式 / 排版布局 / 背景 / 字号 / 符号
    let look_menu = CreatePopupMenu();

    let palette_menu = CreatePopupMenu();
    for (i, p) in PALETTES.iter().enumerate() {
        let checked = if state.palette as usize == i { MF_CHECKED } else { 0 };
        append_item(palette_menu, checked, (CMD_PALETTE_BASE + i as u32) as usize, p.name);
    }
    append_submenu(look_menu, palette_menu, "配色主题");

    let lum_menu = CreatePopupMenu();
    append_item(lum_menu, if state.theme == 0 { MF_CHECKED } else { 0 }, CMD_THEME_AUTO as usize, "跟随系统");
    append_item(lum_menu, if state.theme == 1 { MF_CHECKED } else { 0 }, CMD_THEME_DARK as usize, "深色");
    append_item(lum_menu, if state.theme == 2 { MF_CHECKED } else { 0 }, CMD_THEME_LIGHT as usize, "浅色");
    append_submenu(look_menu, lum_menu, "明暗模式");

    let layout_menu = CreatePopupMenu();
    append_item(layout_menu, if state.layout == 0 { MF_CHECKED } else { 0 }, CMD_LAYOUT_STACK as usize, "上下双行");
    append_item(layout_menu, if state.layout == 1 { MF_CHECKED } else { 0 }, CMD_LAYOUT_INLINE as usize, "左右单行");
    append_submenu(look_menu, layout_menu, "排版布局");

    let bg_menu = CreatePopupMenu();
    append_item(bg_menu, if state.backdrop == 0 { MF_CHECKED } else { 0 }, CMD_BACKDROP_NONE as usize, "透明");
    append_item(bg_menu, if state.backdrop == 1 { MF_CHECKED } else { 0 }, CMD_BACKDROP_CARD as usize, "半透明卡片");
    append_submenu(look_menu, bg_menu, "背景");

    let size_menu = CreatePopupMenu();
    append_item(size_menu, if state.font_size == 0 { MF_CHECKED } else { 0 }, CMD_SIZE_SMALL as usize, "小");
    append_item(size_menu, if state.font_size == 1 { MF_CHECKED } else { 0 }, CMD_SIZE_NORMAL as usize, "标准");
    append_item(size_menu, if state.font_size == 2 { MF_CHECKED } else { 0 }, CMD_SIZE_LARGE as usize, "大");
    append_submenu(look_menu, size_menu, "字号");

    let arrow_menu = CreatePopupMenu();
    append_item(arrow_menu, if state.arrow_style == 0 { MF_CHECKED } else { 0 }, CMD_ARROW_GLYPH as usize, "箭头 ↑ ↓");
    append_item(arrow_menu, if state.arrow_style == 1 { MF_CHECKED } else { 0 }, CMD_ARROW_TRI as usize, "三角 ▲ ▼");
    append_item(arrow_menu, if state.arrow_style == 2 { MF_CHECKED } else { 0 }, CMD_ARROW_NONE as usize, "无符号");
    append_submenu(look_menu, arrow_menu, "符号");

    append_submenu(main, look_menu, "外观样式");

    let _ = AppendMenuW(main, MF_SEPARATOR, 0, ptr::null());

    // 开机自启
    append_item(main, if is_autostart_enabled() { MF_CHECKED } else { 0 }, CMD_AUTOSTART as usize, "开机自动启动");
    append_item(main, 0, CMD_EXIT as usize, "退出");

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    // 用一个可激活的隐藏属主窗口托管弹出菜单，保证菜单可获得键盘/鼠标焦点
    let owner = if state.menu_owner.is_null() { state.hwnd } else { state.menu_owner };
    if !state.menu_owner.is_null() {
        ShowWindow(state.menu_owner, SW_SHOWNOACTIVATE);
        force_foreground(state.menu_owner);
    } else {
        force_foreground(state.hwnd);
    }
    let cmd = TrackPopupMenuEx(main, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY, pt.x, pt.y, owner, ptr::null_mut());
    PostMessageW(owner, WM_NULL, 0, 0);
    if !state.menu_owner.is_null() {
        ShowWindow(state.menu_owner, SW_HIDE);
    }
    DestroyMenu(main);

    match cmd {
        0 => {}
        CMD_MODE_BOTH => { state.mode = 0; reg_set_u32(APP_REG_KEY, "Mode", 0); }
        CMD_MODE_UP => { state.mode = 1; reg_set_u32(APP_REG_KEY, "Mode", 1); }
        CMD_MODE_DOWN => { state.mode = 2; reg_set_u32(APP_REG_KEY, "Mode", 2); }
        CMD_UNIT_AUTO => { state.unit = 0; reg_set_u32(APP_REG_KEY, "Unit", 0); }
        CMD_UNIT_KB => { state.unit = 1; reg_set_u32(APP_REG_KEY, "Unit", 1); }
        CMD_UNIT_MB => { state.unit = 2; reg_set_u32(APP_REG_KEY, "Unit", 2); }
        CMD_UNIT_GB => { state.unit = 3; reg_set_u32(APP_REG_KEY, "Unit", 3); }
        CMD_IFACE_AUTO => { state.iface.clear(); let _ = reg_delete_value(APP_REG_KEY, "Interface"); }
        CMD_THEME_AUTO => { state.theme = 0; reg_set_u32(APP_REG_KEY, "Theme", 0); }
        CMD_THEME_DARK => { state.theme = 1; reg_set_u32(APP_REG_KEY, "Theme", 1); }
        CMD_THEME_LIGHT => { state.theme = 2; reg_set_u32(APP_REG_KEY, "Theme", 2); }
        CMD_LAYOUT_STACK => { state.layout = 0; reg_set_u32(APP_REG_KEY, "Layout", 0); }
        CMD_LAYOUT_INLINE => { state.layout = 1; reg_set_u32(APP_REG_KEY, "Layout", 1); }
        CMD_BACKDROP_NONE => { state.backdrop = 0; reg_set_u32(APP_REG_KEY, "Backdrop", 0); }
        CMD_BACKDROP_CARD => { state.backdrop = 1; reg_set_u32(APP_REG_KEY, "Backdrop", 1); }
        CMD_SIZE_SMALL => { state.font_size = 0; reg_set_u32(APP_REG_KEY, "FontSize", 0); }
        CMD_SIZE_NORMAL => { state.font_size = 1; reg_set_u32(APP_REG_KEY, "FontSize", 1); }
        CMD_SIZE_LARGE => { state.font_size = 2; reg_set_u32(APP_REG_KEY, "FontSize", 2); }
        CMD_ARROW_GLYPH => { state.arrow_style = 0; reg_set_u32(APP_REG_KEY, "ArrowStyle", 0); }
        CMD_ARROW_TRI => { state.arrow_style = 1; reg_set_u32(APP_REG_KEY, "ArrowStyle", 1); }
        CMD_ARROW_NONE => { state.arrow_style = 2; reg_set_u32(APP_REG_KEY, "ArrowStyle", 2); }
        CMD_AUTOSTART => {
            let enable = !is_autostart_enabled();
            set_autostart(enable, &state.exe_path);
        }
        CMD_EXIT => {
            PostQuitMessage(0);
            return;
        }
        other => {
            if other >= CMD_PALETTE_BASE && other < CMD_PALETTE_BASE + PALETTES.len() as u32 {
                state.palette = other - CMD_PALETTE_BASE;
                reg_set_u32(APP_REG_KEY, "Palette", state.palette);
            } else if let Some((_, desc)) = id_map.iter().find(|(id, _)| *id == other) {
                state.iface = desc.clone();
                state.has_prev = false;
                reg_set_string(APP_REG_KEY, "Interface", desc);
            }
        }
    }
    // 立即按新设置刷新
    render(state);
}

// ============================ 窗口过程 ============================
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut State;
    match msg {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE,
        WM_TIMER => {
            if !state_ptr.is_null() && wparam == 1 {
                let state = &mut *state_ptr;
                poll_traffic(state);
                render(state);
            }
            return 0;
        }
        WM_LBUTTONUP | WM_RBUTTONUP => {
            if !state_ptr.is_null() {
                show_menu(&mut *state_ptr);
            }
            return 0;
        }
        WM_SETTINGCHANGE | WM_DISPLAYCHANGE => {
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                state.font_taskbar_h = 0; // 任务栏尺寸/DPI 可能变化，下一帧重建字体
                render(state);
            }
            return 0;
        }
        WM_PAINT => {
            // 分层窗口由 UpdateLayeredWindow 呈现，无需默认绘制
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

// ============================ 入口 ============================
fn main() {
    unsafe {
        // Per-Monitor V2 DPI 感知
        let _ = SetProcessDpiAwarenessContext(-4isize);

        // 加载并启动 GDI+
        if !load_gdiplus() {
            return;
        }
        let mut token: usize = 0;
        let input = GdiplusStartupInput { gdiplus_version: 1, debug_event_callback: ptr::null_mut(), suppress_background_thread: 0, suppress_external_codecs: 0 };
        if (gdip().startup)(&mut token, &input, ptr::null_mut()) != 0 {
            return;
        }

        // 单实例互斥（命名内核对象）；已存在则直接退出
        let mutex_name = wide("Local\\NetSpeedMonitor_SingleInstance_Mutex");
        let _mutex = CreateMutexW(ptr::null_mut(), 0, mutex_name.as_ptr());
        if GetLastError() == 183 { // ERROR_ALREADY_EXISTS
            return;
        }

        // 当前 exe 路径
        let mut path_buf = [0u16; 1024];
        let n = GetModuleFileNameW(ptr::null_mut(), path_buf.as_mut_ptr(), path_buf.len() as u32) as usize;
        let exe_path = String::from_utf16_lossy(&path_buf[..n]);

        // 窗口类
        let hinstance = GetModuleHandleW(ptr::null());
        let class_name = wide("NetSpeedMonitorWidgetClass");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wndproc: Some(wndproc),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: ptr::null_mut(),
            h_cursor: LoadCursorW(ptr::null_mut(), 32512usize as LPCWSTR), // IDC_ARROW
            hbr_background: ptr::null_mut(),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: ptr::null_mut(),
        };
        RegisterClassExW(&wc);

        let ex_style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(
            ex_style, class_name.as_ptr(), wide("NetSpeedMonitor").as_ptr(), WS_POPUP,
            0, 0, 10, 10, ptr::null_mut(), ptr::null_mut(), hinstance, ptr::null_mut(),
        );
        if hwnd.is_null() {
            return;
        }

        // 测量用 1x1 位图与图形上下文
        let mut scratch_bmp: *mut c_void = ptr::null_mut();
        (gdip().create_bitmap_from_scan0)(1, 1, 4, PIXEL_FORMAT_PARGB, ptr::null_mut(), &mut scratch_bmp);
        let mut scratch_g: *mut c_void = ptr::null_mut();
        if !scratch_bmp.is_null() {
            (gdip().get_image_graphics_context)(scratch_bmp, &mut scratch_g);
            if !scratch_g.is_null() {
                (gdip().set_text_rendering_hint)(scratch_g, 3);
            }
        }
        let mut fmt: *mut c_void = ptr::null_mut();
        (gdip().string_format_get_generic_typographic)(&mut fmt);

        // 读取配置
        let mode = reg_get_u32(APP_REG_KEY, "Mode").unwrap_or(0).min(2);
        let unit = reg_get_u32(APP_REG_KEY, "Unit").unwrap_or(0).min(3); // 默认自动切换（≥1 MB/s 用 MB/s，否则 KB/s）
        let theme = reg_get_u32(APP_REG_KEY, "Theme").unwrap_or(0).min(2);
        let palette = reg_get_u32(APP_REG_KEY, "Palette").unwrap_or(0).min(PALETTES.len() as u32 - 1);
        let layout = reg_get_u32(APP_REG_KEY, "Layout").unwrap_or(0).min(1);
        let backdrop = reg_get_u32(APP_REG_KEY, "Backdrop").unwrap_or(0).min(1);
        let font_size = reg_get_u32(APP_REG_KEY, "FontSize").unwrap_or(1).min(2);
        let arrow_style = reg_get_u32(APP_REG_KEY, "ArrowStyle").unwrap_or(0).min(2);
        let iface = reg_get_string(APP_REG_KEY, "Interface").unwrap_or_default();

        // 独立的隐藏属主窗口类（普通可激活窗口，仅用于托管弹出菜单）
        let owner_class = wide("NetSpeedMonitorMenuOwnerClass");
        let wc_owner = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfn_wndproc: Some(DefWindowProcW),
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: ptr::null_mut(),
            h_cursor: ptr::null_mut(),
            hbr_background: ptr::null_mut(),
            lpsz_menu_name: ptr::null(),
            lpsz_class_name: owner_class.as_ptr(),
            h_icon_sm: ptr::null_mut(),
        };
        RegisterClassExW(&wc_owner);
        let menu_owner = CreateWindowExW(
            WS_EX_TOOLWINDOW, owner_class.as_ptr(), wide("NetSpeedMonitorMenuOwner").as_ptr(), WS_POPUP,
            0, 0, 0, 0, ptr::null_mut(), ptr::null_mut(), hinstance, ptr::null_mut(),
        );

        let state = Box::new(State {
            hwnd,
            menu_owner,
            mode,
            unit,
            theme,
            palette,
            layout,
            backdrop,
            font_size,
            arrow_style,
            iface,
            exe_path,
            has_prev: false,
            prev_tick: 0,
            prev_in: 0,
            prev_out: 0,
            speed_in: 0.0,
            speed_out: 0.0,
            visible: false,
            font: None,
            arrow_font: None,
            font_taskbar_h: 0,
            font_size_used: 0,
            memdc: ptr::null_mut(),
            hbmp: ptr::null_mut(),
            bits: ptr::null_mut(),
            dib_w: 0,
            dib_h: 0,
            scratch_bmp,
            scratch_g,
            fmt,
        });
        let state_ptr = Box::into_raw(state);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        // 首帧渲染 + 建立流量基线
        render(&mut *state_ptr);
        poll_traffic(&mut *state_ptr);
        render(&mut *state_ptr);
        SetTimer(hwnd, 1, 1000, ptr::null_mut());

        // 消息循环
        let mut msg = MSG { hwnd: ptr::null_mut(), message: 0, wparam: 0, lparam: 0, time: 0, pt: POINT { x: 0, y: 0 } };
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // 清理
        let state = &mut *state_ptr;
        state.free_dib();
        if let Some(f) = state.font.take() { destroy_font(&f); }
        if let Some(f) = state.arrow_font.take() { destroy_font(&f); }
        if !state.fmt.is_null() { (gdip().delete_string_format)(state.fmt); }
        if !state.scratch_g.is_null() { (gdip().delete_graphics)(state.scratch_g); }
        if !state.scratch_bmp.is_null() { (gdip().dispose_image)(state.scratch_bmp); }
        let _ = Box::from_raw(state_ptr);
    }
}

// 额外需要的 kernel32 声明
#[link(name = "kernel32")]
extern "system" {
    fn GetTickCount64() -> u64;
    fn CreateMutexW(attributes: *mut c_void, initial_owner: i32, name: LPCWSTR) -> *mut c_void;
    fn GetLastError() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn LoadLibraryW(name: LPCWSTR) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}
