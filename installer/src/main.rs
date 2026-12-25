#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod install;
#[allow(dead_code)]
#[path = "../../src/language.rs"]
mod language;
mod shortcut;
mod words;

use install::{
    APP_NAME, APP_VERSION, InstallOptions, default_install_dir, is_elevated, launch_installed_app,
    needs_elevation, perform_install, perform_uninstall, relaunch_elevated, remove_uninstaller,
};
use language::Language;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::Win32::Foundation::{D2DERR_RECREATE_TARGET, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_HOLLOW,
    D2D1_FIGURE_END_OPEN, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_LINE_JOIN_ROUND, D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE, D2D1CreateFactory, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWRITE_WORD_WRAPPING_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, InvalidateRect, PAINTSTRUCT};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, OpenClipboard};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
    GetSystemMetricsForDpi, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};
use windows_numerics::Vector2;

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_AUTO_RUN: u32 = WM_APP + 1;
const WM_WORK_DONE: u32 = WM_APP + 2;
const WIN_W: f32 = 540.0;

const fn win_height(mode: Mode) -> f32 {
    match mode {
        Mode::Install => 454.0,
        Mode::Uninstall => 366.0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Install,
    Uninstall,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Ready,
    Busy,
    Done,
    Failed,
}

enum WorkResult {
    Install(Result<PathBuf, String>),
    Uninstall(Result<(), String>),
}

static WORK_RESULT: Mutex<Option<WorkResult>> = Mutex::new(None);

enum PrimaryAction {
    None,
    FinishAndClose(Option<PathBuf>),
    Elevate(String),
    RunInstall(InstallOptions),
    RunUninstall(PathBuf),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Hit {
    Lang,
    LangItem(Language),
    PathInput,
    Browse,
    ChkStartMenu,
    ChkDesktop,
    ChkLaunch,
    Primary,
    Cancel,
}

struct CliArgs {
    mode: Mode,
    auto_run: bool,
    language: Language,
    dir: Option<PathBuf>,
    start_menu: bool,
    desktop: bool,
    launch: bool,
}

impl CliArgs {
    fn parse() -> Self {
        let self_is_uninstaller = std::env::current_exe()
            .ok()
            .and_then(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase())
            })
            .map(|n| n.contains("uninstall"))
            .unwrap_or(false);
        let args: Vec<String> = std::env::args().skip(1).collect();
        Self::parse_from(self_is_uninstaller, &args)
    }

    fn parse_from(self_is_uninstaller: bool, args: &[String]) -> Self {
        let mut out = CliArgs {
            mode: if self_is_uninstaller {
                Mode::Uninstall
            } else {
                Mode::Install
            },
            auto_run: false,
            language: Language::installed(),
            dir: None,
            start_menu: true,
            desktop: true,
            launch: true,
        };
        let mut i = 0;
        while i < args.len() {
            match args[i].as_str() {
                "--uninstall" => out.mode = Mode::Uninstall,
                "--auto-install" => {
                    out.mode = Mode::Install;
                    out.auto_run = true;
                }
                "--auto-uninstall" => {
                    out.mode = Mode::Uninstall;
                    out.auto_run = true;
                }
                "--dir" if i + 1 < args.len() => {
                    i += 1;
                    out.dir = Some(PathBuf::from(&args[i]));
                }
                "--startmenu=0" => out.start_menu = false,
                "--startmenu=1" => out.start_menu = true,
                "--desktop=0" => out.desktop = false,
                "--desktop=1" => out.desktop = true,
                "--launch=0" => out.launch = false,
                "--launch=1" => out.launch = true,
                "--lang" if i + 1 < args.len() => {
                    i += 1;
                    out.language = Language::from_code(&args[i]);
                }
                _ => {}
            }
            i += 1;
        }
        out
    }
}

fn build_elevate_args(mode: Mode, language: Language, opts: &InstallOptions) -> String {
    let lang = language.code();
    let raw_dir = opts.install_dir.display().to_string().replace('"', "");
    let trimmed = raw_dir.trim_end_matches('\\');
    let dir_escaped = if trimmed.ends_with(':') {
        format!("{trimmed}\\\\")
    } else {
        trimmed.to_string()
    };
    match mode {
        Mode::Install => format!(
            "--auto-install --lang {lang} --dir \"{dir_escaped}\" --startmenu={} --desktop={} --launch={}",
            opts.create_start_menu as u8, opts.create_desktop as u8, opts.launch_after as u8
        ),
        Mode::Uninstall => format!("--auto-uninstall --lang {lang} --dir \"{dir_escaped}\""),
    }
}

fn is_windows_dark_mode() -> bool {
    let mut val = 1u32;
    let mut size = size_of::<u32>() as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut val as *mut u32).cast()),
            Some(&mut size),
        )
    };
    ok.is_ok() && val == 0
}

const fn rgb(r: u8, g: u8, b: u8) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
}

#[derive(Clone, Copy)]
struct RectF {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}

const fn rect(l: f32, t: f32, r: f32, b: f32) -> RectF {
    RectF {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

impl From<RectF> for D2D_RECT_F {
    fn from(r: RectF) -> Self {
        Self {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
        }
    }
}

const LANG_BUTTON: RectF = rect(WIN_W - 22.0 - 132.0, 22.0, WIN_W - 22.0, 50.0);
const LANG_ROW: f32 = 30.0;
const LANG_LIST: RectF = rect(
    LANG_BUTTON.left,
    LANG_BUTTON.bottom + 2.0,
    LANG_BUTTON.right,
    LANG_BUTTON.bottom + 2.0 + 8.0 + LANG_ROW * Language::ALL.len() as f32,
);
fn lang_item(language: Language) -> RectF {
    let top = LANG_LIST.top + 4.0 + LANG_ROW * language as usize as f32;
    rect(
        LANG_LIST.left + 4.0,
        top,
        LANG_LIST.right - 4.0,
        top + LANG_ROW,
    )
}

fn contains(r: RectF, x: f32, y: f32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

#[derive(Clone, Copy)]
enum TextStyle {
    Title,
    Bold,
    Body,
    Small,
    Btn,
    Name,
    NameOf(Language),
}

struct D2dGfx {
    d2d: ID2D1Factory,
    rt: ID2D1HwndRenderTarget,
    brush: ID2D1SolidColorBrush,
    round_stroke: ID2D1StrokeStyle,
    dwrite: IDWriteFactory,
    fmt: Formats,
    fmt_names: [IDWriteTextFormat; Language::ALL.len()],
}

struct Formats {
    title: IDWriteTextFormat,
    bold: IDWriteTextFormat,
    body: IDWriteTextFormat,
    small: IDWriteTextFormat,
    btn: IDWriteTextFormat,
    name: IDWriteTextFormat,
}

impl Formats {
    fn new(dwrite: &IDWriteFactory, language: Language) -> Self {
        Self {
            title: text_format(dwrite, language, 20.0, true, false, false),
            bold: text_format(dwrite, language, 13.0, true, false, false),
            body: text_format(dwrite, language, 13.0, false, false, false),
            small: text_format(dwrite, language, 11.5, false, false, true),
            btn: text_format(dwrite, language, 13.0, true, true, false),
            name: name_format(dwrite, language, true),
        }
    }
}

fn text_format(
    dwrite: &IDWriteFactory,
    language: Language,
    size: f32,
    bold: bool,
    centered: bool,
    wrap: bool,
) -> IDWriteTextFormat {
    unsafe {
        let weight = if bold {
            DWRITE_FONT_WEIGHT_SEMI_BOLD
        } else {
            DWRITE_FONT_WEIGHT_NORMAL
        };
        let fmt = dwrite
            .CreateTextFormat(
                &HSTRING::from(language.font_family()),
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size,
                w!(""),
            )
            .expect("CreateTextFormat failed");
        let _ = fmt.SetTextAlignment(if centered {
            DWRITE_TEXT_ALIGNMENT_CENTER
        } else {
            DWRITE_TEXT_ALIGNMENT_LEADING
        });
        let _ = fmt.SetParagraphAlignment(if centered {
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER
        } else {
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR
        });
        let _ = fmt.SetWordWrapping(if wrap {
            DWRITE_WORD_WRAPPING_WRAP
        } else {
            DWRITE_WORD_WRAPPING_NO_WRAP
        });
        if !wrap
            && !centered
            && let Ok(ellipsis) = dwrite.CreateEllipsisTrimmingSign(&fmt)
        {
            let _ = fmt.SetTrimming(
                &DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                },
                Some(&ellipsis),
            );
        }
        fmt
    }
}

fn name_format(dwrite: &IDWriteFactory, language: Language, bold: bool) -> IDWriteTextFormat {
    let fmt = text_format(dwrite, language, 13.0, bold, false, false);
    unsafe {
        let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
    }
    fmt
}

impl D2dGfx {
    fn new(hwnd: HWND, px_w: i32, px_h: i32, dpi: f32, language: Language) -> Self {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                .expect("D2D1CreateFactory failed");
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .expect("DWriteCreateFactory failed");
            let round_stroke = d2d
                .CreateStrokeStyle(
                    &D2D1_STROKE_STYLE_PROPERTIES {
                        startCap: D2D1_CAP_STYLE_ROUND,
                        endCap: D2D1_CAP_STYLE_ROUND,
                        lineJoin: D2D1_LINE_JOIN_ROUND,
                        ..Default::default()
                    },
                    None,
                )
                .expect("CreateStrokeStyle failed");

            let (rt, brush) = Self::create_target(&d2d, hwnd, px_w, px_h, dpi);
            Self {
                d2d,
                rt,
                brush,
                round_stroke,
                fmt: Formats::new(&dwrite, language),
                fmt_names: Language::ALL.map(|l| name_format(&dwrite, l, false)),
                dwrite,
            }
        }
    }

    fn create_target(
        d2d: &ID2D1Factory,
        hwnd: HWND,
        px_w: i32,
        px_h: i32,
        dpi: f32,
    ) -> (ID2D1HwndRenderTarget, ID2D1SolidColorBrush) {
        unsafe {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: dpi,
                dpiY: dpi,
                ..Default::default()
            };
            let hwnd_props = D2D1_HWND_RENDER_TARGET_PROPERTIES {
                hwnd,
                pixelSize: D2D_SIZE_U {
                    width: px_w.max(1) as u32,
                    height: px_h.max(1) as u32,
                },
                presentOptions: D2D1_PRESENT_OPTIONS_NONE,
            };
            let rt = d2d
                .CreateHwndRenderTarget(&props, &hwnd_props)
                .expect("CreateHwndRenderTarget failed");
            rt.SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            rt.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
            let brush = rt
                .CreateSolidColorBrush(&rgb(255, 255, 255), None)
                .expect("CreateSolidColorBrush failed");
            (rt, brush)
        }
    }

    fn recreate(&mut self, hwnd: HWND, px_w: i32, px_h: i32, dpi: f32) {
        let (rt, brush) = Self::create_target(&self.d2d, hwnd, px_w, px_h, dpi);
        self.rt = rt;
        self.brush = brush;
    }

    fn resize(&mut self, px_w: i32, px_h: i32, dpi: f32) {
        unsafe {
            self.rt.SetDpi(dpi, dpi);
            let _ = self.rt.Resize(&D2D_SIZE_U {
                width: px_w.max(1) as u32,
                height: px_h.max(1) as u32,
            });
        }
    }

    fn text(&self, s: &str, style: TextStyle, r: RectF, c: D2D1_COLOR_F) {
        let wide: Vec<u16> = s.encode_utf16().collect();
        let fmt = match style {
            TextStyle::Title => &self.fmt.title,
            TextStyle::Bold => &self.fmt.bold,
            TextStyle::Body => &self.fmt.body,
            TextStyle::Small => &self.fmt.small,
            TextStyle::Btn => &self.fmt.btn,
            TextStyle::Name => &self.fmt.name,
            TextStyle::NameOf(language) => &self.fmt_names[language as usize],
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.DrawText(
                &wide,
                fmt,
                &D2D_RECT_F::from(r),
                &self.brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
                Default::default(),
            );
        }
    }

    fn fill_rrect(&self, r: RectF, rad: f32, c: D2D1_COLOR_F) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r.into(),
            radiusX: rad,
            radiusY: rad,
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.FillRoundedRectangle(&rr, &self.brush);
        }
    }

    fn stroke_rrect(&self, r: RectF, rad: f32, c: D2D1_COLOR_F, w: f32) {
        let inset = w * 0.5;
        let rr = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: r.left + inset,
                top: r.top + inset,
                right: r.right - inset,
                bottom: r.bottom - inset,
            },
            radiusX: rad,
            radiusY: rad,
        };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.DrawRoundedRectangle(&rr, &self.brush, w, None);
        }
    }

    fn line(&self, from: (f32, f32), to: (f32, f32), c: D2D1_COLOR_F, w: f32) {
        let point = |(x, y): (f32, f32)| Vector2 { X: x, Y: y };
        unsafe {
            self.brush.SetColor(&c);
            self.rt.DrawLine(
                point(from),
                point(to),
                &self.brush,
                w,
                Some(&self.round_stroke),
            );
        }
    }

    fn globe(&self, x: f32, y: f32, c: D2D1_COLOR_F) {
        const R: f32 = 6.0;
        unsafe {
            self.brush.SetColor(&c);
            for width in [R, 2.6] {
                let ring = D2D1_ELLIPSE {
                    point: Vector2 { X: x, Y: y },
                    radiusX: width,
                    radiusY: R,
                };
                self.rt.DrawEllipse(&ring, &self.brush, 1.2, None);
            }
        }
        self.line((x - R, y), (x + R, y), c, 1.2);
    }

    fn checkmark(&self, box_r: RectF, c: D2D1_COLOR_F) {
        unsafe {
            if let Ok(geo) = self.d2d.CreatePathGeometry()
                && let Ok(sink) = geo.Open()
            {
                let p1 = Vector2 {
                    X: box_r.left + 3.8,
                    Y: box_r.top + 8.3,
                };
                let p2 = Vector2 {
                    X: box_r.left + 6.8,
                    Y: box_r.top + 11.4,
                };
                let p3 = Vector2 {
                    X: box_r.left + 12.4,
                    Y: box_r.top + 5.0,
                };
                sink.BeginFigure(p1, D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddLine(p2);
                sink.AddLine(p3);
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                let _ = sink.Close();
                self.brush.SetColor(&c);
                self.rt
                    .DrawGeometry(&geo, &self.brush, 1.85, Some(&self.round_stroke));
            }
        }
    }
}

struct App {
    hwnd: HWND,
    dpi: f32,
    px_w: i32,
    px_h: i32,
    gfx: D2dGfx,
    mode: Mode,
    language: Language,
    lang_open: bool,
    dark: bool,
    elevated: bool,
    install_dir: PathBuf,
    path_text: String,
    editing_path: bool,
    create_start_menu: bool,
    create_desktop: bool,
    launch_after: bool,
    status: Status,
    error: String,
    uac_refused: bool,
    installed_exe: Option<PathBuf>,
    hovered: Option<Hit>,
    tracking: bool,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

impl App {
    fn win_h(&self) -> f32 {
        win_height(self.mode)
    }

    fn options(&self) -> InstallOptions {
        InstallOptions {
            install_dir: self.install_dir.clone(),
            create_start_menu: self.create_start_menu,
            create_desktop: self.create_desktop,
            language: self.language,
            launch_after: self.launch_after,
        }
    }

    fn layout_hits(&self) -> Vec<(Hit, RectF)> {
        if self.status == Status::Busy {
            return Vec::new();
        }
        let mut out = vec![(Hit::Lang, LANG_BUTTON)];
        if self.lang_open {
            out.extend(Language::ALL.map(|l| (Hit::LangItem(l), lang_item(l))));
            return out;
        }
        if self.mode == Mode::Install {
            out.push((Hit::PathInput, rect(36.0, 114.0, WIN_W - 160.0, 144.0)));
            out.push((Hit::Browse, rect(WIN_W - 152.0, 114.0, WIN_W - 36.0, 144.0)));
            out.push((Hit::ChkStartMenu, rect(36.0, 154.0, WIN_W - 36.0, 178.0)));
            out.push((Hit::ChkDesktop, rect(36.0, 180.0, WIN_W - 36.0, 204.0)));
            out.push((Hit::ChkLaunch, rect(36.0, 206.0, WIN_W - 36.0, 230.0)));
        }
        let by = self.win_h() - 22.0 - 34.0;
        if self.status == Status::Done {
            out.push((
                Hit::Primary,
                rect(WIN_W - 22.0 - 116.0, by, WIN_W - 22.0, by + 34.0),
            ));
        } else {
            out.push((
                Hit::Cancel,
                rect(WIN_W - 22.0 - 92.0, by, WIN_W - 22.0, by + 34.0),
            ));
            out.push((
                Hit::Primary,
                rect(
                    WIN_W - 22.0 - 92.0 - 10.0 - 150.0,
                    by,
                    WIN_W - 22.0 - 92.0 - 10.0,
                    by + 34.0,
                ),
            ));
        }
        out
    }

    fn hit_at(&self, px_x: i32, px_y: i32) -> Option<Hit> {
        let (x, y) = (px_x as f32 * 96.0 / self.dpi, px_y as f32 * 96.0 / self.dpi);
        self.layout_hits()
            .into_iter()
            .find(|(_, r)| contains(*r, x, y))
            .map(|(h, _)| h)
    }

    fn repaint(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.hwnd), None, false);
        }
    }

    fn draw(&mut self) {
        let (
            bg,
            card,
            border,
            input_bg,
            btn_bg,
            btn_hov,
            text_pri,
            text_sec,
            accent,
            accent_hov,
            warn_col,
            ok_col,
            err_col,
        ) = if self.dark {
            (
                rgb(24, 24, 24),
                rgb(35, 35, 35),
                rgb(58, 58, 58),
                rgb(28, 28, 28),
                rgb(48, 48, 48),
                rgb(62, 62, 62),
                rgb(243, 243, 243),
                rgb(168, 168, 168),
                rgb(76, 194, 255),
                rgb(104, 206, 255),
                rgb(252, 200, 90),
                rgb(108, 214, 134),
                rgb(255, 110, 110),
            )
        } else {
            (
                rgb(243, 243, 243),
                rgb(255, 255, 255),
                rgb(220, 220, 220),
                rgb(249, 249, 249),
                rgb(240, 240, 240),
                rgb(228, 228, 228),
                rgb(24, 24, 24),
                rgb(96, 96, 96),
                rgb(0, 103, 192),
                rgb(18, 118, 206),
                rgb(176, 104, 0),
                rgb(20, 130, 56),
                rgb(196, 43, 28),
            )
        };
        let accent_ink = if self.dark {
            rgb(12, 18, 24)
        } else {
            rgb(255, 255, 255)
        };

        let g = &self.gfx;
        unsafe {
            g.rt.BeginDraw();
            g.rt.Clear(Some(&bg));
        }

        g.text(
            &format!("{APP_NAME} v{APP_VERSION} Setup"),
            TextStyle::Title,
            rect(22.0, 18.0, 460.0, 46.0),
            text_pri,
        );
        let say = |text| words::pick(self.language, text);
        let sub = match self.mode {
            Mode::Install => words::ABOUT,
            Mode::Uninstall => words::UNINSTALL_TITLE,
        };
        g.text(
            say(sub),
            TextStyle::Small,
            rect(22.0, 46.0, LANG_BUTTON.left - 8.0, 66.0),
            text_sec,
        );

        if self.status != Status::Busy {
            let r = LANG_BUTTON;
            let y = (r.top + r.bottom) / 2.0;
            g.fill_rrect(
                r,
                6.0,
                if self.hovered == Some(Hit::Lang) {
                    btn_hov
                } else {
                    btn_bg
                },
            );
            g.stroke_rrect(r, 6.0, border, 1.0);
            g.globe(r.left + 17.0, y, text_pri);
            g.text(
                self.language.native_name(),
                TextStyle::Name,
                rect(r.left + 31.0, r.top, r.right - 24.0, r.bottom),
                text_pri,
            );
            let tip = (r.right - 15.0, y + 2.0);
            g.line((tip.0 - 4.0, tip.1 - 4.0), tip, text_pri, 1.4);
            g.line(tip, (tip.0 + 4.0, tip.1 - 4.0), text_pri, 1.4);
        }

        let card1_b = if self.mode == Mode::Install {
            242.0
        } else {
            140.0
        };
        let card1 = rect(22.0, 76.0, WIN_W - 22.0, card1_b);
        g.fill_rrect(card1, 8.0, card);
        g.stroke_rrect(card1, 8.0, border, 1.0);

        if self.mode == Mode::Install {
            g.text(
                say(words::INSTALL_DIR),
                TextStyle::Bold,
                rect(36.0, 90.0, 360.0, 110.0),
                text_pri,
            );
            let path_r = rect(36.0, 114.0, WIN_W - 160.0, 144.0);
            g.fill_rrect(path_r, 6.0, input_bg);
            let path_border = if self.editing_path || self.hovered == Some(Hit::PathInput) {
                accent
            } else {
                border
            };
            let path_bw = if self.editing_path { 1.5 } else { 1.0 };
            g.stroke_rrect(path_r, 6.0, path_border, path_bw);
            let shown_path = if self.editing_path {
                format!("{}|", self.path_text)
            } else {
                self.path_text.clone()
            };
            g.text(
                &shown_path,
                TextStyle::Body,
                rect(
                    path_r.left + 10.0,
                    path_r.top + 6.5,
                    path_r.right - 8.0,
                    path_r.bottom - 4.0,
                ),
                text_pri,
            );
            let browse_r = rect(WIN_W - 152.0, 114.0, WIN_W - 36.0, 144.0);
            g.fill_rrect(
                browse_r,
                6.0,
                if self.hovered == Some(Hit::Browse) {
                    btn_hov
                } else {
                    btn_bg
                },
            );
            g.stroke_rrect(browse_r, 6.0, border, 1.0);
            g.text(say(words::BROWSE), TextStyle::Btn, browse_r, text_pri);

            let checkboxes = [
                (
                    Hit::ChkStartMenu,
                    154.0,
                    self.create_start_menu,
                    say(words::START_MENU),
                ),
                (
                    Hit::ChkDesktop,
                    180.0,
                    self.create_desktop,
                    say(words::DESKTOP),
                ),
                (Hit::ChkLaunch, 206.0, self.launch_after, say(words::LAUNCH)),
            ];
            for (hit, y, checked, label) in checkboxes {
                let box_r = rect(36.0, y + 3.0, 52.0, y + 19.0);
                if checked {
                    g.fill_rrect(box_r, 4.0, accent);
                    g.checkmark(box_r, accent_ink);
                } else {
                    g.fill_rrect(box_r, 4.0, input_bg);
                    g.stroke_rrect(
                        box_r,
                        4.0,
                        if self.hovered == Some(hit) {
                            accent
                        } else {
                            border
                        },
                        1.2,
                    );
                }
                g.text(
                    label,
                    TextStyle::Body,
                    rect(62.0, y + 3.0, WIN_W - 36.0, y + 22.0),
                    text_pri,
                );
            }
        } else {
            g.text(
                say(words::UNINSTALL_TITLE),
                TextStyle::Bold,
                rect(36.0, 90.0, WIN_W - 36.0, 110.0),
                text_pri,
            );
            g.text(
                &format!("{}: {}", say(words::FOLDER), self.install_dir.display()),
                TextStyle::Small,
                rect(36.0, 112.0, WIN_W - 36.0, 127.0),
                text_sec,
            );
        }

        let opts = self.options();
        let need_uac = needs_elevation(&opts);
        let c2_top = card1_b + 10.0;
        let c2_bot = c2_top
            + if self.mode == Mode::Install {
                80.0
            } else {
                96.0
            };
        let card2 = rect(22.0, c2_top, WIN_W - 22.0, c2_bot);
        g.fill_rrect(card2, 8.0, card);
        g.stroke_rrect(card2, 8.0, border, 1.0);

        g.text(
            say(words::CHANGES),
            TextStyle::Bold,
            rect(36.0, c2_top + 10.0, WIN_W - 36.0, c2_top + 28.0),
            text_pri,
        );
        let (uac_txt, uac_col) = if self.elevated {
            (say(words::UAC_GRANTED), ok_col)
        } else if need_uac {
            (say(words::UAC_ASKS), warn_col)
        } else {
            (say(words::UAC_NOT_NEEDED), ok_col)
        };
        g.text(
            uac_txt,
            TextStyle::Small,
            rect(36.0, c2_top + 31.0, WIN_W - 36.0, c2_top + 48.0),
            uac_col,
        );

        let detail_txt = match self.mode {
            Mode::Install => say(words::REGISTERS).to_string(),
            Mode::Uninstall => format!("{}\n{}", say(words::REMOVES), say(words::KEEPS)),
        };
        g.text(
            &detail_txt,
            TextStyle::Small,
            rect(36.0, c2_top + 50.0, WIN_W - 36.0, c2_bot - 6.0),
            text_sec,
        );

        g.text(
            say(words::UNSIGNED),
            TextStyle::Small,
            rect(22.0, c2_bot + 8.0, WIN_W - 22.0, c2_bot + 24.0),
            text_sec,
        );

        let message = self.message();
        if !message.is_empty() {
            let col = match self.status {
                Status::Done => accent,
                Status::Failed => err_col,
                Status::Ready | Status::Busy => text_sec,
            };
            g.text(
                &message,
                TextStyle::Small,
                rect(22.0, c2_bot + 28.0, WIN_W - 22.0, self.win_h() - 62.0),
                col,
            );
        }

        let by = self.win_h() - 22.0 - 34.0;
        if self.status == Status::Done {
            let fin_r = rect(WIN_W - 22.0 - 116.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(
                fin_r,
                6.0,
                if self.hovered == Some(Hit::Primary) {
                    accent_hov
                } else {
                    accent
                },
            );
            g.text(say(words::FINISH), TextStyle::Btn, fin_r, accent_ink);
        } else if self.status == Status::Busy {
            let busy_r = rect(WIN_W - 22.0 - 148.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(busy_r, 6.0, btn_bg);
            g.stroke_rrect(busy_r, 6.0, border, 1.0);
            let busy_txt = say(match self.mode {
                Mode::Install => words::INSTALLING,
                Mode::Uninstall => words::UNINSTALLING,
            });
            g.text(busy_txt, TextStyle::Btn, busy_r, text_sec);
        } else {
            let pri_r = rect(
                WIN_W - 22.0 - 92.0 - 10.0 - 150.0,
                by,
                WIN_W - 22.0 - 92.0 - 10.0,
                by + 34.0,
            );
            g.fill_rrect(
                pri_r,
                6.0,
                if self.hovered == Some(Hit::Primary) {
                    accent_hov
                } else {
                    accent
                },
            );
            let mut pri_txt = say(match self.mode {
                Mode::Install => words::INSTALL,
                Mode::Uninstall => words::UNINSTALL,
            })
            .to_string();
            if need_uac && !self.elevated {
                pri_txt.push_str(" (UAC)");
            }
            g.text(&pri_txt, TextStyle::Btn, pri_r, accent_ink);

            let can_r = rect(WIN_W - 22.0 - 92.0, by, WIN_W - 22.0, by + 34.0);
            g.fill_rrect(
                can_r,
                6.0,
                if self.hovered == Some(Hit::Cancel) {
                    btn_hov
                } else {
                    btn_bg
                },
            );
            g.stroke_rrect(can_r, 6.0, border, 1.0);
            g.text(say(words::CLOSE), TextStyle::Btn, can_r, text_pri);
        }

        if self.lang_open {
            g.fill_rrect(LANG_LIST, 8.0, card);
            g.stroke_rrect(LANG_LIST, 8.0, border, 1.0);
            for language in Language::ALL {
                let r = lang_item(language);
                let current = language == self.language;
                if current || self.hovered == Some(Hit::LangItem(language)) {
                    g.fill_rrect(r, 6.0, btn_hov);
                }
                g.text(
                    language.native_name(),
                    TextStyle::NameOf(language),
                    rect(r.left + 8.0, r.top, r.right - 24.0, r.bottom),
                    text_pri,
                );
                if current {
                    g.checkmark(
                        rect(r.right - 24.0, r.top + 7.0, r.right - 8.0, r.top + 23.0),
                        text_pri,
                    );
                }
            }
        }

        let end_res = unsafe { g.rt.EndDraw(None, None) };
        if let Err(err) = end_res
            && err.code() == D2DERR_RECREATE_TARGET
        {
            self.gfx.recreate(self.hwnd, self.px_w, self.px_h, self.dpi);
            self.repaint();
        }
    }

    fn message(&self) -> String {
        let say = |text| words::pick(self.language, text);
        match (self.status, self.mode) {
            (Status::Ready, _) => String::new(),
            (Status::Busy, Mode::Install) => say(words::INSTALL_WAIT).into(),
            (Status::Busy, Mode::Uninstall) => say(words::UNINSTALL_WAIT).into(),
            (Status::Done, Mode::Install) => {
                let dir = self
                    .installed_exe
                    .as_deref()
                    .and_then(Path::parent)
                    .unwrap_or(&self.install_dir);
                say(words::INSTALLED)
                    .replace("{app}", &format!("{APP_NAME} v{APP_VERSION}"))
                    .replace("{}", &dir.display().to_string())
            }
            (Status::Done, Mode::Uninstall) => say(words::UNINSTALLED).into(),
            (Status::Failed, _) if self.uac_refused => {
                say(words::UAC_REFUSED).replace("{}", &self.error)
            }
            (Status::Failed, _) => self.error.clone(),
        }
    }

    fn fail(&mut self, error: String, uac_refused: bool) {
        self.status = Status::Failed;
        self.error = error;
        self.uac_refused = uac_refused;
        self.repaint();
    }

    fn prepare_primary(&mut self) -> PrimaryAction {
        if self.status == Status::Busy {
            return PrimaryAction::None;
        }
        if self.status == Status::Done {
            let exe = if self.mode == Mode::Install && self.launch_after {
                self.installed_exe.clone()
            } else {
                None
            };
            return PrimaryAction::FinishAndClose(exe);
        }
        let opts = self.options();
        let need_uac = needs_elevation(&opts);
        if need_uac && !self.elevated {
            let args = build_elevate_args(self.mode, self.language, &opts);
            return PrimaryAction::Elevate(args);
        }

        self.status = Status::Busy;
        self.hovered = None;
        self.repaint();

        match self.mode {
            Mode::Install => PrimaryAction::RunInstall(opts),
            Mode::Uninstall => PrimaryAction::RunUninstall(opts.install_dir),
        }
    }

    fn apply_work_result(&mut self, res: WorkResult) {
        match res {
            WorkResult::Install(Ok(exe)) => {
                self.installed_exe = Some(exe);
                self.status = Status::Done;
            }
            WorkResult::Uninstall(Ok(())) => self.status = Status::Done,
            WorkResult::Install(Err(err)) | WorkResult::Uninstall(Err(err)) => {
                return self.fail(err, false);
            }
        }
        self.repaint();
    }

    fn set_path_from_text(&mut self) {
        let trimmed = self.path_text.trim();
        if !trimmed.is_empty() {
            self.install_dir = PathBuf::from(trimmed);
        }
    }

    fn click_away(&mut self) {
        self.lang_open = false;
        if self.editing_path {
            self.editing_path = false;
            self.set_path_from_text();
            self.path_text = self.install_dir.display().to_string();
        }
    }

    fn on_char(&mut self, ch: char) {
        if ch == '\u{1B}' && self.lang_open {
            self.lang_open = false;
            return self.repaint();
        }
        if !self.editing_path || self.status == Status::Busy || self.status == Status::Done {
            return;
        }
        match ch {
            '\u{08}' => {
                self.path_text.pop();
                self.set_path_from_text();
            }
            '\u{7F}' => {
                self.path_text.clear();
            }
            '\r' | '\u{1B}' => self.click_away(),
            '\u{16}' => {
                if let Some(clip) = read_clipboard_text(self.hwnd) {
                    let clean: String = clip
                        .chars()
                        .filter(|c| !c.is_control() && *c != '"')
                        .collect();
                    if !clean.is_empty() {
                        if self.path_text == self.install_dir.display().to_string() {
                            self.path_text = clean;
                        } else {
                            self.path_text.push_str(&clean);
                        }
                        self.set_path_from_text();
                    }
                }
            }
            c if !c.is_control() && c != '"' => {
                self.path_text.push(c);
                self.set_path_from_text();
            }
            _ => return,
        }
        self.repaint();
    }

    fn on_click(&mut self, hit: Hit) -> PrimaryAction {
        let was_open = self.lang_open;
        if hit != Hit::PathInput {
            self.click_away();
        }
        match hit {
            Hit::Lang => self.lang_open = !was_open,
            Hit::LangItem(language) => {
                self.language = language;
                self.gfx.fmt = Formats::new(&self.gfx.dwrite, language);
            }
            Hit::PathInput => {
                if self.status != Status::Done && self.status != Status::Busy {
                    self.editing_path = true;
                }
            }
            Hit::Browse => return PrimaryAction::None,
            Hit::ChkStartMenu => self.create_start_menu = !self.create_start_menu,
            Hit::ChkDesktop => self.create_desktop = !self.create_desktop,
            Hit::ChkLaunch => self.launch_after = !self.launch_after,
            Hit::Primary => return self.prepare_primary(),
            Hit::Cancel => {
                unsafe {
                    let _ = PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                }
                return PrimaryAction::None;
            }
        }
        self.repaint();
        PrimaryAction::None
    }
}

fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    const CF_UNICODETEXT: u32 = 13;
    unsafe {
        if OpenClipboard(Some(hwnd)).is_err() {
            return None;
        }
        let result = (|| {
            let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
            let hglobal = windows::Win32::Foundation::HGLOBAL(handle.0);
            let ptr = GlobalLock(hglobal) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while len < 4096 && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let s = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(hglobal);
            Some(s)
        })();
        let _ = CloseClipboard();
        result
    }
}

fn execute_primary_action(hwnd: HWND, action: PrimaryAction) {
    match action {
        PrimaryAction::None => {}
        PrimaryAction::FinishAndClose(exe) => {
            if let Some(exe) = exe {
                launch_installed_app(&exe);
            }
            unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        PrimaryAction::Elevate(args) => match relaunch_elevated(&args) {
            Ok(()) => unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            Err(err) => {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.fail(err.to_string(), true);
                    }
                });
            }
        },
        PrimaryAction::RunInstall(opts) => {
            let hwnd_raw = hwnd.0 as isize;
            std::thread::spawn(move || {
                let res = perform_install(&opts);
                if let Ok(mut slot) = WORK_RESULT.lock() {
                    *slot = Some(WorkResult::Install(res));
                }
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                        WM_WORK_DONE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
        }
        PrimaryAction::RunUninstall(dir) => {
            let hwnd_raw = hwnd.0 as isize;
            std::thread::spawn(move || {
                let res = perform_uninstall(&dir);
                if let Ok(mut slot) = WORK_RESULT.lock() {
                    *slot = Some(WorkResult::Uninstall(res));
                }
                unsafe {
                    let _ = PostMessageW(
                        Some(HWND(hwnd_raw as *mut core::ffi::c_void)),
                        WM_WORK_DONE,
                        WPARAM(0),
                        LPARAM(0),
                    );
                }
            });
        }
    }
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_PAINT => {
            unsafe {
                let mut ps = PAINTSTRUCT::default();
                let _ = BeginPaint(hwnd, &mut ps);
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.draw();
                    }
                });
                let _ = EndPaint(hwnd, &ps);
            }
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEMOVE => {
            let x = (lp.0 & 0xFFFF) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as i32;
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if !app.tracking {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        app.tracking = unsafe { TrackMouseEvent(&mut tme) }.is_ok();
                    }
                    let h = app.hit_at(x, y);
                    if h != app.hovered {
                        app.hovered = h;
                        app.repaint();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.tracking = false;
                    if app.hovered.take().is_some() {
                        app.repaint();
                    }
                }
            });
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let hov = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().and_then(|app| app.hovered))
            });
            if let Some(h) = hov
                && (lp.0 & 0xFFFF) as u32 == HTCLIENT
            {
                let cur_id = if h == Hit::PathInput {
                    IDC_IBEAM
                } else {
                    IDC_HAND
                };
                unsafe {
                    if let Ok(cur) = LoadCursorW(None, cur_id) {
                        SetCursor(Some(cur));
                        return LRESULT(1);
                    }
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_LBUTTONDOWN => {
            let x = (lp.0 & 0xFFFF) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xFFFF) as i16 as i32;
            let hit = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().and_then(|app| app.hit_at(x, y)))
            });
            if let Some(h) = hit {
                if h == Hit::Browse {
                    let info = APP.with(|a| {
                        a.try_borrow_mut().ok().and_then(|mut g| {
                            g.as_mut().map(|app| {
                                app.editing_path = false;
                                (app.hwnd, app.install_dir.clone(), app.language)
                            })
                        })
                    });
                    if let Some((owner, cur_dir, language)) = info {
                        let title = words::pick(language, words::PICK_DIR);
                        if let Some(chosen) = shortcut::pick_folder(Some(owner), &cur_dir, title) {
                            APP.with(|a| {
                                if let Ok(mut guard) = a.try_borrow_mut()
                                    && let Some(app) = guard.as_mut()
                                {
                                    app.path_text = chosen.display().to_string();
                                    app.install_dir = chosen;
                                    app.repaint();
                                }
                            });
                        }
                    }
                } else {
                    let action = APP.with(|a| {
                        a.try_borrow_mut()
                            .ok()
                            .and_then(|mut g| g.as_mut().map(|app| app.on_click(h)))
                            .unwrap_or(PrimaryAction::None)
                    });
                    execute_primary_action(hwnd, action);
                }
            } else {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.click_away();
                        app.repaint();
                    }
                });
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wp.0 as u32) {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.on_char(ch);
                    }
                });
            }
            LRESULT(0)
        }
        WM_AUTO_RUN => {
            let action = APP.with(|a| {
                a.try_borrow_mut()
                    .ok()
                    .and_then(|mut g| g.as_mut().map(|app| app.prepare_primary()))
                    .unwrap_or(PrimaryAction::None)
            });
            execute_primary_action(hwnd, action);
            LRESULT(0)
        }
        WM_WORK_DONE => {
            if let Some(res) = WORK_RESULT.lock().ok().and_then(|mut slot| slot.take()) {
                APP.with(|a| {
                    if let Ok(mut guard) = a.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.apply_work_result(res);
                    }
                });
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = ((wp.0 & 0xFFFF) as u32).max(96) as f32;
            let suggested = lp.0 as *const RECT;
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.dpi = new_dpi;
                    app.px_w = (WIN_W * new_dpi / 96.0).round() as i32;
                    app.px_h = (app.win_h() * new_dpi / 96.0).round() as i32;
                    app.gfx.resize(app.px_w, app.px_h, new_dpi);
                    if !suggested.is_null() {
                        let r = unsafe { *suggested };
                        let _ = unsafe {
                            SetWindowPos(
                                hwnd,
                                None,
                                r.left,
                                r.top,
                                r.right - r.left,
                                r.bottom - r.top,
                                SWP_NOZORDER | SWP_NOACTIVATE,
                            )
                        };
                    }
                    app.repaint();
                }
            });
            LRESULT(0)
        }
        WM_CLOSE => {
            let busy = APP.with(|a| {
                a.try_borrow()
                    .ok()
                    .and_then(|g| g.as_ref().map(|app| app.status == Status::Busy))
                    .unwrap_or(false)
            });
            if busy {
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_DESTROY => {
            APP.with(|a| {
                if let Ok(mut guard) = a.try_borrow_mut()
                    && let Some(app) = guard.take()
                    && app.mode == Mode::Uninstall
                    && app.status == Status::Done
                {
                    remove_uninstaller(&app.install_dir);
                }
            });
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let cli = CliArgs::parse();
    let dark = is_windows_dark_mode();
    let win_h = win_height(cli.mode);

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class = w!("PuwPlayerSetup");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: hinst.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            hIcon: LoadIconW(Some(hinst.into()), PCWSTR(101 as *const u16)).unwrap_or_default(),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&wc);

        let title = HSTRING::from(format!("{APP_NAME} v{APP_VERSION} Setup"));
        let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class,
            &title,
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            WIN_W as i32,
            win_h as i32,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("CreateWindowExW failed");

        let dark_flag = dark as i32;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_flag as *const i32).cast(),
            size_of::<i32>() as u32,
        );

        let dpi_u32 = GetDpiForWindow(hwnd).max(96);
        let dpi = dpi_u32 as f32;
        let px_w = (WIN_W * dpi / 96.0).round() as i32;
        let px_h = (win_h * dpi / 96.0).round() as i32;
        let mut wr = RECT {
            left: 0,
            top: 0,
            right: px_w,
            bottom: px_h,
        };
        let _ =
            AdjustWindowRectExForDpi(&mut wr, style, false, WINDOW_EX_STYLE::default(), dpi_u32);
        let ww = wr.right - wr.left;
        let wh = wr.bottom - wr.top;
        let sx = (GetSystemMetricsForDpi(SM_CXSCREEN, dpi_u32) - ww) / 2;
        let sy = (GetSystemMetricsForDpi(SM_CYSCREEN, dpi_u32) - wh) / 2;
        let _ = SetWindowPos(hwnd, None, sx.max(0), sy.max(0), ww, wh, SWP_NOZORDER);

        let gfx = D2dGfx::new(hwnd, px_w, px_h, dpi, cli.language);
        let initial_dir = cli.dir.unwrap_or_else(|| {
            if cli.mode == Mode::Uninstall {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                    .unwrap_or_else(default_install_dir)
            } else {
                default_install_dir()
            }
        });

        let path_text = initial_dir.display().to_string();
        let app = App {
            hwnd,
            dpi,
            px_w,
            px_h,
            gfx,
            mode: cli.mode,
            language: cli.language,
            lang_open: false,
            dark,
            elevated: is_elevated(),
            install_dir: initial_dir,
            path_text,
            editing_path: false,
            create_start_menu: cli.start_menu,
            create_desktop: cli.desktop,
            launch_after: cli.launch,
            status: Status::Ready,
            error: String::new(),
            uac_refused: false,
            installed_exe: None,
            hovered: None,
            tracking: false,
        };
        APP.with(|a| *a.borrow_mut() = Some(app));

        let _ = ShowWindow(hwnd, SW_SHOW);
        if cli.auto_run {
            let _ = PostMessageW(Some(hwnd), WM_AUTO_RUN, WPARAM(0), LPARAM(0));
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevate_args_strip_trailing_backslash_and_quotes() {
        let opts = InstallOptions {
            install_dir: PathBuf::from(r"C:\Program Files\Puw Player\"),
            create_start_menu: true,
            create_desktop: false,
            language: Language::Vietnamese,
            launch_after: true,
        };
        let args = build_elevate_args(Mode::Install, Language::Vietnamese, &opts);
        assert_eq!(
            args,
            r#"--auto-install --lang vi --dir "C:\Program Files\Puw Player" --startmenu=1 --desktop=0 --launch=1"#
        );
    }

    #[test]
    fn cli_args_parse_auto_install_flags() {
        let raw: Vec<String> = [
            "--auto-install",
            "--lang",
            "en",
            "--dir",
            r"C:\Program Files\Puw Player",
            "--startmenu=1",
            "--desktop=0",
            "--launch=1",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let parsed = CliArgs::parse_from(false, &raw);
        assert!(parsed.mode == Mode::Install);
        assert!(parsed.auto_run);
        assert!(parsed.language == Language::English);
        assert_eq!(
            parsed.dir,
            Some(PathBuf::from(r"C:\Program Files\Puw Player"))
        );
        assert!(parsed.start_menu);
        assert!(!parsed.desktop);
        assert!(parsed.launch);
    }

    #[test]
    fn the_elevated_copy_keeps_the_language() {
        let opts = InstallOptions {
            install_dir: PathBuf::from(r"C:\PuwPlayer"),
            create_start_menu: true,
            create_desktop: true,
            language: Language::Vietnamese,
            launch_after: true,
        };
        for language in Language::ALL {
            for mode in [Mode::Install, Mode::Uninstall] {
                let args = build_elevate_args(mode, language, &opts);
                let args: Vec<String> = args.split(' ').map(String::from).collect();
                assert!(CliArgs::parse_from(false, &args).language == language);
            }
        }
    }
}
