// 太歌桌面宠物 Tauri 版（v2.0.0）
// 从 Electron v1.4.0 重写，功能与设置格式完全兼容：
// 设置文件仍是 %APPDATA%\太歌桌面宠物\settings.json（字段不变，含 updateFeedUrl 镜像源）。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder,
};

// ---------- 设置（与 Electron 版字段一一对应） ----------
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Settings {
    size: String,
    always_on_top: bool,
    follow_typing: bool,
    self_active: bool,
    sedentary_reminder: bool,
    x: Option<i32>,
    y: Option<i32>,
    update_feed_url: String,
    new_year_skin: String, // auto / on / off
    skin: String,          // default / sheep / florist（旧设置无此字段时默认 default）
    game_best_coffee: u32, // 游戏区最高分（持久化到 settings.json）
    game_best_fence: u32,
    game_best_typing: u32,
    game_sound: bool, // 游戏音效开关
    game_garden: String, // 种菜小花园存档（前端序列化的 JSON 字符串，旧设置无此字段时默认空）
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            size: "medium".into(),
            always_on_top: true,
            follow_typing: true,
            self_active: true,
            sedentary_reminder: true,
            x: None,
            y: None,
            update_feed_url: String::new(),
            new_year_skin: "auto".into(),
            skin: "default".into(),
            game_best_coffee: 0,
            game_best_fence: 0,
            game_best_typing: 0,
            game_sound: true,
            game_garden: String::new(),
        }
    }
}
fn size_px(key: &str) -> f64 {
    match key {
        "small" => 160.0,
        "large" => 300.0,
        _ => 220.0,
    }
}
fn settings_path() -> PathBuf {
    // Windows: %APPDATA%\太歌桌面宠物\settings.json —— 与 Electron userData 完全一致
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("太歌桌面宠物").join("settings.json")
}
fn load_settings() -> Settings {
    let mut s: Settings = std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default();
    if !matches!(s.size.as_str(), "small" | "medium" | "large") {
        s.size = "medium".into();
    }
    s
}
fn save_settings(s: &Settings) {
    let p = settings_path();
    if let Some(dir) = p.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(raw) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(p, raw);
    }
}

// ---------- 时间工具（避免引入 chrono） ----------
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
/// 本地日期 (月 1-12, 日)。用系统本地时区偏移：Windows 上通过 TZ 环境不可靠，
/// 这里用 UTC+偏移近似不可取；改为读取本地时间 via libc-free 方法：
/// 直接使用 SystemTime 转 UTC 日期，再按中国时区 +8 修正跨年判断的边界风险可接受？
/// 为准确，Windows 下调用 GetLocalTime。
#[cfg(windows)]
fn local_month_day() -> (u32, u32) {
    #[repr(C)]
    struct SystemTimeWin {
        year: u16,
        month: u16,
        dow: u16,
        day: u16,
        hour: u16,
        min: u16,
        sec: u16,
        ms: u16,
    }
    extern "system" {
        fn GetLocalTime(t: *mut SystemTimeWin);
    }
    let mut t = SystemTimeWin {
        year: 0,
        month: 1,
        dow: 0,
        day: 1,
        hour: 0,
        min: 0,
        sec: 0,
        ms: 0,
    };
    unsafe { GetLocalTime(&mut t) };
    (t.month as u32, t.day as u32)
}
#[cfg(not(windows))]
fn local_month_day() -> (u32, u32) {
    // 非 Windows 仅用于本地 cargo check，UTC 近似
    let days = (now_ms() / 86_400_000) as i64;
    let (mut y, mut rem) = (1970i64, days);
    loop {
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        let dy = if leap { 366 } else { 365 };
        if rem < dy {
            break;
        }
        rem -= dy;
        y += 1;
    }
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let mdays = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut m = 0usize;
    while rem >= mdays[m] as i64 {
        rem -= mdays[m] as i64;
        m += 1;
    }
    (m as u32 + 1, rem as u32 + 1)
}
fn is_new_year_season() -> bool {
    let (m, d) = local_month_day();
    (m == 12 && d == 31) || (m == 1 && d <= 3)
}

// ---------- 全局状态 ----------
struct Inner {
    settings: Settings,
    typing: bool,
    resting: bool,
    manual_rest: bool,
    new_year_on: bool,
    new_year_greeted: bool,
    last_activity_ms: i64,
    typing_burst_start: Option<i64>,
    typing_accum_ms: i64,
    last_typing_tick: Option<i64>,
    next_play_ms: i64,
    wandering: bool,
}
struct AppState {
    inner: Mutex<Inner>,
}
static HOOK_ENABLED: AtomicBool = AtomicBool::new(false);
static LAST_KEY_MS: AtomicI64 = AtomicI64::new(0);
static KEY_COUNT_WINDOW: Mutex<Vec<i64>> = Mutex::new(Vec::new());

const TYPING_WINDOW_MS: i64 = 2500;
const TYPING_MIN_KEYS: usize = 3;
const COFFEE_AFTER_TYPING_MS: i64 = 3 * 60 * 1000;
const REST_AFTER_MS: i64 = 10 * 60 * 1000;
const SEDENTARY_MS: i64 = 50 * 60 * 1000;

fn emit(app: &AppHandle, event: &str, payload: impl Serialize + Clone) {
    let _ = app.emit(event, payload);
}
fn bubble(app: &AppHandle, text: &str) {
    emit(app, "pet:bubble", text.to_string());
}

fn effective_new_year(s: &Settings) -> bool {
    match s.new_year_skin.as_str() {
        "on" => true,
        "off" => false,
        _ => is_new_year_season(),
    }
}
fn apply_new_year(app: &AppHandle, greet: bool) {
    let state = app.state::<AppState>();
    let (on, do_greet) = {
        let mut g = state.inner.lock().unwrap();
        g.new_year_on = effective_new_year(&g.settings);
        let do_greet = g.new_year_on && greet && !g.new_year_greeted;
        if do_greet {
            g.new_year_greeted = true;
        }
        (g.new_year_on, do_greet)
    };
    emit(app, "pet:newyear", on);
    if do_greet {
        let app2 = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(800));
            bubble(&app2, "新年快乐！🎆");
        });
    }
}
fn set_resting(app: &AppHandle, next: bool, manual: bool) {
    let state = app.state::<AppState>();
    let changed = {
        let mut g = state.inner.lock().unwrap();
        g.manual_rest = manual && next;
        if g.resting == next {
            false
        } else {
            g.resting = next;
            true
        }
    };
    if changed {
        emit(app, "pet:rest", next);
    }
}
fn note_activity(app: &AppHandle) {
    let state = app.state::<AppState>();
    let wake = {
        let mut g = state.inner.lock().unwrap();
        g.last_activity_ms = now_ms();
        g.resting && !g.manual_rest
    };
    if wake {
        set_resting(app, false, false);
    }
}
fn random_play(app: &AppHandle) {
    let actions = ["waking", "making", "celebrate", "coffee"];
    let idx = (now_ms().unsigned_abs() as usize) % actions.len();
    emit(app, "pet:action", actions[idx].to_string());
}

fn clamp_pos(app: &AppHandle, x: i32, y: i32, size_logical: f64) -> (i32, i32) {
    if let Some(win) = app.get_webview_window("main") {
        let scale = win.scale_factor().unwrap_or(1.0);
        let size = (size_logical * scale) as i32;
        if let Ok(Some(m)) = win.current_monitor() {
            let wa = m.work_area();
            let (wx, wy) = (wa.position.x, wa.position.y);
            let (ww, wh) = (wa.size.width as i32, wa.size.height as i32);
            return (
                x.clamp(wx - size + 60, wx + ww - 60),
                y.clamp(wy - size + 60, wy + wh - 60),
            );
        }
    }
    (x, y)
}
fn set_size(app: &AppHandle, key: &str) {
    let state = app.state::<AppState>();
    if let Some(win) = app.get_webview_window("main") {
        let size = size_px(key);
        if let (Ok(pos), Ok(old)) = (win.outer_position(), win.outer_size()) {
            let scale = win.scale_factor().unwrap_or(1.0);
            let new_phys = (size * scale) as i32;
            // 右下角锚点，与 Electron 版一致
            let nx = pos.x + old.width as i32 - new_phys;
            let ny = pos.y + old.height as i32 - new_phys;
            let (cx, cy) = clamp_pos(app, nx, ny, size);
            let _ = win.set_size(LogicalSize::new(size, size));
            let _ = win.set_position(PhysicalPosition::new(cx, cy));
            let mut g = state.inner.lock().unwrap();
            g.settings.size = key.to_string();
            g.settings.x = Some(cx);
            g.settings.y = Some(cy);
            save_settings(&g.settings);
        }
    }
}

// ---------- 跟随打字（Windows 全局钩子） ----------
// 隐私：钩子回调只看消息类型是否为按键按下，完全不读取 lParam 里的键值，
// 不存储、不上传任何按键内容；内存里只有最近 2.5 秒的时间戳。
#[cfg(windows)]
mod hook {
    use super::*;
    use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW, TranslateMessage,
        UnhookWindowsHookEx, MSG, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
    };
    unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 && (wparam.0 as u32 == WM_KEYDOWN || wparam.0 as u32 == WM_SYSKEYDOWN) {
            // 注意：不解引用 lparam，不读取键值，只记时间戳
            if HOOK_ENABLED.load(Ordering::Relaxed) {
                let now = now_ms();
                LAST_KEY_MS.store(now, Ordering::Relaxed);
                if let Ok(mut v) = KEY_COUNT_WINDOW.lock() {
                    v.push(now);
                    v.retain(|t| now - t <= TYPING_WINDOW_MS);
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }
    pub fn start() {
        std::thread::spawn(|| unsafe {
            let hmod = GetModuleHandleW(None).unwrap_or_default();
            let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), HINSTANCE(hmod.0), 0);
            if let Ok(h) = hook {
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                let _ = UnhookWindowsHookEx(h);
            }
        });
    }
}
#[cfg(not(windows))]
mod hook {
    pub fn start() {}
}

// ---------- 打字状态判定 / 活动状态机 ----------
fn set_typing(app: &AppHandle, next: bool) {
    let state = app.state::<AppState>();
    let (changed, coffee) = {
        let mut g = state.inner.lock().unwrap();
        if g.typing == next {
            return;
        }
        g.typing = next;
        let mut coffee = false;
        if next {
            g.typing_burst_start = Some(now_ms());
        } else {
            if let Some(start) = g.typing_burst_start.take() {
                coffee = now_ms() - start >= COFFEE_AFTER_TYPING_MS && !g.resting;
            }
        }
        (true, coffee)
    };
    if changed {
        if next {
            note_activity(app);
        }
        emit(app, "pet:typing", next);
        if coffee {
            let app2 = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(600));
                let st = app2.state::<AppState>();
                let idle = {
                    let g = st.inner.lock().unwrap();
                    !g.typing && !g.resting
                };
                if idle {
                    emit(&app2, "pet:action", "coffee".to_string());
                    bubble(&app2, "陪你喝一口 ☕");
                }
            });
        }
    }
}

fn wander(app: &AppHandle) {
    let state = app.state::<AppState>();
    {
        let mut g = state.inner.lock().unwrap();
        if g.wandering {
            return;
        }
        g.wandering = true;
    }
    let app2 = app.clone();
    std::thread::spawn(move || {
        let finish = |app: &AppHandle| {
            let st = app.state::<AppState>();
            st.inner.lock().unwrap().wandering = false;
        };
        let Some(win) = app2.get_webview_window("main") else {
            finish(&app2);
            return;
        };
        let Ok(start) = win.outer_position() else {
            finish(&app2);
            return;
        };
        let Ok(size) = win.outer_size() else {
            finish(&app2);
            return;
        };
        let Ok(Some(m)) = win.current_monitor() else {
            finish(&app2);
            return;
        };
        let wa = m.work_area();
        let room_left = start.x - wa.position.x;
        let room_right = wa.position.x + wa.size.width as i32 - size.width as i32 - start.x;
        let dir = if room_right >= room_left { 1 } else { -1 };
        let dist = (80.0 + (now_ms() % 40) as f64).min(room_left.max(room_right) as f64);
        if dist < 30.0 {
            finish(&app2);
            return;
        }
        let target_x = start.x + (dir as f64 * dist) as i32;
        let t0 = now_ms();
        let duration = 5200i64; // 往返
        loop {
            let t = (now_ms() - t0) as f64 / duration as f64;
            if t >= 1.0 {
                break;
            }
            let phase = if t < 0.5 { t * 2.0 } else { (1.0 - t) * 2.0 };
            let eased = phase * phase * (3.0 - 2.0 * phase);
            let x = start.x + ((target_x - start.x) as f64 * eased) as i32;
            let _ = win.set_position(PhysicalPosition::new(x, start.y));
            std::thread::sleep(Duration::from_millis(16));
        }
        let _ = win.set_position(PhysicalPosition::new(start.x, start.y));
        finish(&app2);
    });
}

// ---------- 鼠标互动：轮询全局光标位置，只发归一化坐标给前端做反应 ----------
// 隐私：只读光标相对宠物窗口的位置，不记录轨迹、不上传；事件仅在位置/状态变化时发。
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct CursorPayload {
    x: f64,      // 相对窗口宽（0~1 在窗内，可为负/大于 1）
    y: f64,      // 相对窗口高
    inside: bool, // 光标在窗口内
    near: bool,   // 光标在窗口周边 60% 边距内
}

#[cfg(windows)]
fn cursor_pos() -> Option<(i32, i32)> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p).ok()? };
    Some((p.x, p.y))
}
#[cfg(not(windows))]
fn cursor_pos() -> Option<(i32, i32)> {
    None
}

fn cursor_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last: Option<(f64, f64, bool, bool)> = None;
        loop {
            std::thread::sleep(Duration::from_millis(120));
            let win = match app.get_webview_window("main") {
                Some(w) => w,
                None => continue,
            };
            let (pos, size) = match (win.outer_position(), win.outer_size()) {
                (Ok(p), Ok(s)) => (p, s),
                _ => continue,
            };
            let (cx, cy) = match cursor_pos() {
                Some(v) => v,
                None => continue,
            };
            if size.width == 0 || size.height == 0 {
                continue;
            }
            let x = (cx - pos.x) as f64 / size.width as f64;
            let y = (cy - pos.y) as f64 / size.height as f64;
            let inside = (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
            let near = (-0.6..=1.6).contains(&x) && (-0.6..=1.6).contains(&y);
            let changed = match last {
                None => near || inside,
                Some((lx, ly, li, ln)) => {
                    li != inside || ln != near || (x - lx).abs() > 0.03 || (y - ly).abs() > 0.03
                }
            };
            if changed {
                last = Some((x, y, inside, near));
                emit(&app, "pet:cursor", CursorPayload { x, y, inside, near });
            }
        }
    });
}

fn background_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_tick_20s = now_ms();
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let now = now_ms();
            // 打字判定
            let typing_now = {
                let mut v = KEY_COUNT_WINDOW.lock().unwrap();
                v.retain(|t| now - t <= TYPING_WINDOW_MS);
                HOOK_ENABLED.load(Ordering::Relaxed) && v.len() >= TYPING_MIN_KEYS
            };
            let state = app.state::<AppState>();
            let cur_typing = state.inner.lock().unwrap().typing;
            if typing_now && !cur_typing {
                set_typing(&app, true);
            } else if cur_typing {
                let empty = KEY_COUNT_WINDOW.lock().unwrap().is_empty();
                if empty {
                    set_typing(&app, false);
                }
            }
            // 自主活动（2~5 分钟）
            let do_play = {
                let mut g = state.inner.lock().unwrap();
                if now >= g.next_play_ms {
                    g.next_play_ms = now + (2 * 60 + (now % 180)) * 1000;
                    g.settings.self_active && !g.typing && !g.resting
                } else {
                    false
                }
            };
            if do_play {
                if now % 4 == 0 {
                    wander(&app);
                } else {
                    random_play(&app);
                }
            }
            // 20 秒活动检查：跨年换装 / 久坐 / 自动休息
            if now - last_tick_20s >= 20_000 {
                last_tick_20s = now;
                let (ny_changed, sedentary, auto_rest) = {
                    let mut g = state.inner.lock().unwrap();
                    let ny_changed = effective_new_year(&g.settings) != g.new_year_on;
                    let mut sedentary = false;
                    if g.typing {
                        if let Some(last) = g.last_typing_tick {
                            g.typing_accum_ms += now - last;
                        }
                        g.last_typing_tick = Some(now);
                        if g.settings.sedentary_reminder && g.typing_accum_ms >= SEDENTARY_MS {
                            g.typing_accum_ms = 0;
                            sedentary = true;
                        }
                    } else {
                        g.last_typing_tick = None;
                        if now - g.last_activity_ms > REST_AFTER_MS {
                            g.typing_accum_ms = 0;
                        }
                    }
                    let auto_rest =
                        !g.resting && !g.typing && now - g.last_activity_ms > REST_AFTER_MS;
                    (ny_changed, sedentary, auto_rest)
                };
                if ny_changed {
                    apply_new_year(&app, true);
                }
                if sedentary {
                    emit(&app, "pet:action", "waking".to_string());
                    bubble(&app, "起来活动一下吧 🐾");
                }
                if auto_rest {
                    set_resting(&app, true, false);
                }
            }
        }
    });
}

// ---------- 自动更新 ----------
const GITEE_UPDATE_ENDPOINT: &str =
    "https://gitee.com/Zevin0319/taige-pet/raw/main/latest.json";
const DEFAULT_UPDATE_ENDPOINT: &str =
    "https://github.com/Zevin0319/taige-pet/releases/latest/download/latest.json";
static UPDATE_RUNNING: AtomicBool = AtomicBool::new(false);

fn updater_endpoint(feed: &str) -> String {
    // settings.updateFeedUrl 两种填法都认：
    // 1) 完整文件地址（已以 .json 结尾，如 Gitee raw 的 .../latest.json）——原样使用，不再拼；
    // 2) 目录地址（Electron 版语义，指向含更新文件的目录）——在其下找 latest.json。
    let f = feed.trim();
    if f.ends_with(".json") {
        return f.to_string();
    }
    let base = f.trim_end_matches('/');
    format!("{base}/latest.json")
}

#[derive(Clone, Serialize)]
struct UpdateProgress {
    state: String,       // downloading / downloaded / installing / failed / hide
    percent: Option<u8>, // None 表示总大小未知（不确定进度，前端走条纹动画）
    version: String,
    message: String,
}
fn upd_progress(app: &AppHandle, state: &str, percent: Option<u8>, version: &str, message: &str) {
    emit(
        app,
        "pet:update",
        UpdateProgress {
            state: state.to_string(),
            percent,
            version: version.to_string(),
            message: message.to_string(),
        },
    );
}

// 把 updater 错误归类成用户能看懂的原因（旧版只报一句"检查更新失败"，无从排查）
fn update_err_reason(e: &tauri_plugin_updater::Error) -> &'static str {
    use tauri_plugin_updater::Error as UE;
    match e {
        UE::Minisign(_) | UE::SignatureUtf8(_) | UE::Base64(_) => "签名校验失败",
        UE::Reqwest(_) | UE::Network(_) | UE::Io(_) => "网络连接失败",
        UE::Serialization(_) => "更新数据格式错误",
        UE::ReleaseNotFound | UE::TargetNotFound(_) | UE::TargetsNotFound(_) => "更新源数据不完整",
        _ => "未知错误",
    }
}

fn check_update(app: AppHandle, manual: bool) {
    // 自动检查与手动检查不要并发，避免重复下载
    if UPDATE_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        struct ResetGuard;
        impl Drop for ResetGuard {
            fn drop(&mut self) {
                UPDATE_RUNNING.store(false, Ordering::SeqCst);
            }
        }
        let _reset = ResetGuard;
        use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
        use tauri_plugin_updater::UpdaterExt;
        let feed = {
            let st = app.state::<AppState>();
            let x = st.inner.lock().unwrap().settings.update_feed_url.clone();
            x
        };
        let mut builder = app.updater_builder();
        if !feed.trim().is_empty() {
            // 自定义源最前，其后 Gitee 镜像、GitHub 官方兜底：updater.check 会按顺序逐个试端点，
            // 前一个拉不到/数据坏了会自动落到下一个源，不再像旧版那样单源失败即报错。
            let mut urls = Vec::new();
            if let Ok(u) = updater_endpoint(&feed).parse() {
                urls.push(u);
            }
            if let Ok(u) = GITEE_UPDATE_ENDPOINT.parse() {
                urls.push(u);
            }
            if let Ok(u) = DEFAULT_UPDATE_ENDPOINT.parse() {
                urls.push(u);
            }
            if !urls.is_empty() {
                builder = match builder.endpoints(urls) {
                    Ok(b) => b,
                    Err(_) => app.updater_builder(),
                };
            }
        }
        let updater = match builder.build() {
            Ok(u) => u,
            Err(e) => {
                if manual {
                    bubble(&app, &format!("检查更新失败：{}", update_err_reason(&e)));
                }
                return;
            }
        };
        match updater.check().await {
            Ok(Some(update)) => {
                let version = update.version.clone();
                bubble(&app, &format!("发现新版 v{version}，正在下载…"));
                upd_progress(&app, "downloading", Some(0), &version, "");
                let app_dl = app.clone();
                let version_dl = version.clone();
                let mut downloaded_bytes: usize = 0;
                let mut last_percent: i32 = -1;
                let mut last_emit: Option<std::time::Instant> = None;
                let dl_result = update
                    .download(
                        move |chunk_len, content_len| {
                            downloaded_bytes += chunk_len;
                            match content_len {
                                Some(total) if total > 0 => {
                                    let pct =
                                        ((downloaded_bytes as u64 * 100) / total).min(100) as u8;
                                    if pct as i32 != last_percent {
                                        last_percent = pct as i32;
                                        upd_progress(
                                            &app_dl,
                                            "downloading",
                                            Some(pct),
                                            &version_dl,
                                            "",
                                        );
                                    }
                                }
                                _ => {
                                    // 总大小未知：节流发不确定进度，前端走滑动条纹。
                                    // 不做"无进度超时"判定，慢网络不会被误报失败。
                                    let due = last_emit
                                        .map(|t| t.elapsed() >= Duration::from_millis(500))
                                        .unwrap_or(true);
                                    if due {
                                        last_emit = Some(std::time::Instant::now());
                                        upd_progress(
                                            &app_dl,
                                            "downloading",
                                            None,
                                            &version_dl,
                                            "",
                                        );
                                    }
                                }
                            }
                        },
                        || {},
                    )
                    .await;
                match dl_result {
                    Ok(bytes) => {
                        upd_progress(&app, "downloaded", Some(100), &version, "");
                        let yes = app
                            .dialog()
                            .message(format!(
                                "新版 v{} 已下载好，现在重启太歌完成更新吗？",
                                version
                            ))
                            .title("太歌桌面宠物")
                            .kind(MessageDialogKind::Info)
                            .buttons(MessageDialogButtons::OkCancelCustom(
                                "立即重启更新".into(),
                                "稍后".into(),
                            ))
                            .blocking_show();
                        if yes {
                            upd_progress(
                                &app,
                                "installing",
                                Some(100),
                                &version,
                                "更新完成，重启生效",
                            );
                            if update.install(bytes).is_ok() {
                                app.restart();
                            } else {
                                upd_progress(&app, "failed", None, &version, "安装失败");
                                bubble(&app, "更新安装失败，稍后再试");
                            }
                        } else {
                            upd_progress(&app, "hide", None, &version, "");
                            bubble(&app, "好，下次检查更新时再装 🐾");
                        }
                    }
                    Err(e) => {
                        let reason = update_err_reason(&e);
                        upd_progress(&app, "failed", None, &version, reason);
                        if manual {
                            bubble(&app, &format!("更新下载失败：{reason}"));
                        }
                    }
                }
            }
            Ok(None) => {
                if manual {
                    bubble(&app, "已经是最新版啦 🐾");
                }
            }
            Err(e) => {
                if manual {
                    let reason = update_err_reason(&e);
                    upd_progress(&app, "failed", None, "", reason);
                    bubble(&app, &format!("检查更新失败：{reason}"));
                }
            }
        }
    });
}
fn schedule_updates(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(10));
        loop {
            check_update(app.clone(), false);
            std::thread::sleep(Duration::from_secs(6 * 60 * 60));
        }
    });
}

// ---------- 右键菜单 ----------
fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    use tauri_plugin_autostart::ManagerExt;
    let state = app.state::<AppState>();
    let (s, resting) = {
        let g = state.inner.lock().unwrap();
        (g.settings.clone(), g.resting)
    };
    let autostart_on = app.autolaunch().is_enabled().unwrap_or(false);
    let size_menu = Submenu::with_items(
        app,
        "大小",
        true,
        &[
            &CheckMenuItem::with_id(
                app,
                "size:small",
                "小",
                true,
                s.size == "small",
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "size:medium",
                "中",
                true,
                s.size == "medium",
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "size:large",
                "大",
                true,
                s.size == "large",
                None::<&str>,
            )?,
        ],
    )?;
    let ny_menu = Submenu::with_items(
        app,
        "限定新年",
        true,
        &[
            &CheckMenuItem::with_id(
                app,
                "ny:auto",
                "自动（12月31日~1月3日）",
                true,
                s.new_year_skin == "auto",
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "ny:on",
                "开",
                true,
                s.new_year_skin == "on",
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "ny:off",
                "关",
                true,
                s.new_year_skin == "off",
                None::<&str>,
            )?,
        ],
    )?;
    let skin_menu = Submenu::with_items(
        app,
        "皮肤",
        true,
        &[
            &CheckMenuItem::with_id(app, "skin:default", "牛马上班", true, s.skin == "default" && s.new_year_skin != "on", None::<&str>)?,
            &CheckMenuItem::with_id(app, "skin:sheep", "春节羊 🐑", true, s.skin == "sheep" && s.new_year_skin != "on", None::<&str>)?,
            &CheckMenuItem::with_id(app, "skin:florist", "采花匠 🌸", true, s.skin == "florist" && s.new_year_skin != "on", None::<&str>)?,
            &CheckMenuItem::with_id(app, "skin:newyear", "限定新年 🎆", true, s.new_year_skin == "on", None::<&str>)?,
        ],
    )?;
    let feed_menu = Submenu::with_items(
        app,
        "更新源",
        true,
        &[
            &CheckMenuItem::with_id(
                app,
                "feed:github",
                "GitHub（默认）",
                true,
                s.update_feed_url.is_empty(),
                None::<&str>,
            )?,
            &MenuItem::with_id(app, "feed:custom", "自定义镜像地址…", true, None::<&str>)?,
        ],
    )?;
    let game_menu = Submenu::with_items(
        app,
        "游戏区 🎮",
        true,
        &[
            &MenuItem::with_id(app, "game:coffee", "☕ 接咖啡", true, None::<&str>)?,
            &MenuItem::with_id(app, "game:fence", "🐑 跳栅栏", true, None::<&str>)?,
            &MenuItem::with_id(app, "game:typing", "⌨️ 打字大作战", true, None::<&str>)?,
            &MenuItem::with_id(app, "game:garden", "🌱 种菜小花园", true, None::<&str>)?,
        ],
    )?;
    Menu::with_items(
        app,
        &[
            &size_menu,
            &game_menu,
            &MenuItem::with_id(app, "play", "陪它玩", true, None::<&str>)?,
            &MenuItem::with_id(app, "coffee", "喝咖啡", true, None::<&str>)?,
            &CheckMenuItem::with_id(app, "rest", "休息一会儿", true, resting, None::<&str>)?,
            &CheckMenuItem::with_id(
                app,
                "self_active",
                "自己活动",
                true,
                s.self_active,
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "sedentary",
                "久坐提醒",
                true,
                s.sedentary_reminder,
                None::<&str>,
            )?,
            &PredefinedMenuItem::separator(app)?,
            &CheckMenuItem::with_id(
                app,
                "always_on_top",
                "始终置顶",
                true,
                s.always_on_top,
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "follow_typing",
                "跟随打字（只检测节奏，不记录内容）",
                true,
                s.follow_typing,
                None::<&str>,
            )?,
            &CheckMenuItem::with_id(
                app,
                "autostart",
                "开机自启",
                true,
                autostart_on,
                None::<&str>,
            )?,
            &skin_menu,
            &ny_menu,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "check_update", "检查更新", true, None::<&str>)?,
            &feed_menu,
            &MenuItem::with_id(app, "quit", "退出太歌", true, None::<&str>)?,
        ],
    )
}
// 游戏区：独立窗口打开 games.html，宠物本体不动，关窗即回宠物
fn open_game(app: &AppHandle, game: &str) {
    if let Some(win) = app.get_webview_window("game") {
        let _ = win.eval(format!("window.__openGame && window.__openGame('{game}')"));
        let _ = win.show();
        let _ = win.set_focus();
        return;
    }
    let url = WebviewUrl::App(format!("games.html?game={game}").into());
    let _ = WebviewWindowBuilder::new(app, "game", url)
        .title("太歌游戏区")
        .inner_size(520.0, 640.0)
        .resizable(false)
        .maximizable(false)
        .center()
        .build();
}
fn on_menu(app: &AppHandle, id: &str) {
    use tauri_plugin_autostart::ManagerExt;
    use tauri_plugin_opener::OpenerExt;
    let state = app.state::<AppState>();
    let save = |app: &AppHandle| {
        let st = app.state::<AppState>();
        let s = st.inner.lock().unwrap().settings.clone();
        save_settings(&s);
    };
    match id {
        "size:small" => set_size(app, "small"),
        "size:medium" => set_size(app, "medium"),
        "size:large" => set_size(app, "large"),
        "play" => {
            note_activity(app);
            set_resting(app, false, false);
            random_play(app);
        }
        "coffee" => {
            note_activity(app);
            set_resting(app, false, false);
            emit(app, "pet:action", "coffee".to_string());
        }
        "rest" => {
            let cur = state.inner.lock().unwrap().resting;
            set_resting(app, !cur, true);
        }
        "self_active" => {
            let mut g = state.inner.lock().unwrap();
            g.settings.self_active = !g.settings.self_active;
            drop(g);
            save(app);
        }
        "sedentary" => {
            let mut g = state.inner.lock().unwrap();
            g.settings.sedentary_reminder = !g.settings.sedentary_reminder;
            drop(g);
            save(app);
        }
        "always_on_top" => {
            let on = {
                let mut g = state.inner.lock().unwrap();
                g.settings.always_on_top = !g.settings.always_on_top;
                g.settings.always_on_top
            };
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.set_always_on_top(on);
            }
            save(app);
        }
        "follow_typing" => {
            let on = {
                let mut g = state.inner.lock().unwrap();
                g.settings.follow_typing = !g.settings.follow_typing;
                g.settings.follow_typing
            };
            HOOK_ENABLED.store(on, Ordering::Relaxed);
            if !on {
                KEY_COUNT_WINDOW.lock().unwrap().clear();
                set_typing(app, false);
            }
            save(app);
        }
        "autostart" => {
            let mgr = app.autolaunch();
            if mgr.is_enabled().unwrap_or(false) {
                let _ = mgr.disable();
            } else {
                let _ = mgr.enable();
            }
        }
        "ny:auto" | "ny:on" | "ny:off" => {
            let v = id.trim_start_matches("ny:");
            state.inner.lock().unwrap().settings.new_year_skin = v.to_string();
            save(app);
            apply_new_year(app, v != "off");
        }
        "skin:default" | "skin:sheep" | "skin:florist" => {
            // 牛马上班 / 春节羊 / 采花匠：独立皮肤，关掉限定新年叠加
            let v = id.trim_start_matches("skin:");
            {
                let mut g = state.inner.lock().unwrap();
                g.settings.skin = v.to_string();
                g.settings.new_year_skin = "off".to_string();
            }
            save(app);
            emit(app, "pet:skin", v.to_string());
            apply_new_year(app, false);
            bubble(app, match v {
                "sheep" => "咩~ 春节羊上线 🐑",
                "florist" => "采花匠上线，今天的花开了吗 🌸",
                _ => "牛马上班，继续敲键盘 🐾",
            });
        }
        "skin:newyear" => {
            // 限定新年：原版红围巾小红帽福袋（无羊元素）
            state.inner.lock().unwrap().settings.new_year_skin = "on".to_string();
            save(app);
            apply_new_year(app, true);
        }
        "game:coffee" | "game:fence" | "game:typing" | "game:garden" => {
            note_activity(app);
            open_game(app, id.trim_start_matches("game:"));
        }
        "check_update" => {
            bubble(app, "正在检查更新…");
            check_update(app.clone(), true);
        }
        "feed:github" => {
            state.inner.lock().unwrap().settings.update_feed_url = String::new();
            save(app);
            bubble(app, "更新源已切回 GitHub，重启后生效");
        }
        "feed:custom" => {
            let p = settings_path();
            if !p.exists() {
                save(app);
            }
            let _ = app
                .opener()
                .open_path(p.to_string_lossy().to_string(), None::<&str>);
            bubble(app, "在打开的文件里填 updateFeedUrl，保存后重启太歌");
        }
        "quit" => app.exit(0),
        _ => {}
    }
}

// ---------- 前端命令（替代 Electron IPC） ----------
#[tauri::command]
fn pet_drag(app: AppHandle, dx: i32, dy: i32) {
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(pos) = win.outer_position() {
            let _ = win.set_position(PhysicalPosition::new(pos.x + dx, pos.y + dy));
        }
    }
}
#[tauri::command]
fn pet_drag_end(app: AppHandle) {
    let state = app.state::<AppState>();
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(pos) = win.outer_position() {
            let size = size_px(&state.inner.lock().unwrap().settings.size.clone());
            let (cx, cy) = clamp_pos(&app, pos.x, pos.y, size);
            let _ = win.set_position(PhysicalPosition::new(cx, cy));
            let mut g = state.inner.lock().unwrap();
            g.settings.x = Some(cx);
            g.settings.y = Some(cy);
            save_settings(&g.settings);
        }
    }
}
#[tauri::command]
fn pet_context_menu(app: AppHandle) {
    if let (Some(win), Ok(menu)) = (app.get_webview_window("main"), build_menu(&app)) {
        let _ = win.popup_menu(&menu);
    }
}
#[tauri::command]
fn pet_activity(app: AppHandle) {
    note_activity(&app);
}
#[tauri::command]
fn pet_ready(app: AppHandle) {
    let skin = {
        let st = app.state::<AppState>();
        let x = st.inner.lock().unwrap().settings.skin.clone();
        x
    };
    emit(&app, "pet:skin", skin);
    apply_new_year(&app, true);
}

// 游戏区：最高分/音效持久化到 settings.json
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GameScores { coffee: u32, fence: u32, typing: u32, sound: bool }
#[tauri::command]
fn game_get_scores(app: AppHandle) -> GameScores {
    let st = app.state::<AppState>();
    let s = &st.inner.lock().unwrap().settings;
    GameScores { coffee: s.game_best_coffee, fence: s.game_best_fence, typing: s.game_best_typing, sound: s.game_sound }
}
#[tauri::command]
fn game_save_score(app: AppHandle, game: String, score: u32) -> u32 {
    let st = app.state::<AppState>();
    let mut g = st.inner.lock().unwrap();
    let slot = match game.as_str() {
        "fence" => &mut g.settings.game_best_fence,
        "typing" => &mut g.settings.game_best_typing,
        _ => &mut g.settings.game_best_coffee,
    };
    if score > *slot { *slot = score; }
    let best = *slot;
    save_settings(&g.settings);
    best
}
#[tauri::command]
fn game_set_sound(app: AppHandle, on: bool) {
    let st = app.state::<AppState>();
    let mut g = st.inner.lock().unwrap();
    g.settings.game_sound = on;
    save_settings(&g.settings);
}
// 种菜小花园：存档是前端序列化的 JSON 字符串，整存整取（菜地/金币/地块都按真实时间戳，离线继续生长）
#[tauri::command]
fn game_get_garden(app: AppHandle) -> String {
    let st = app.state::<AppState>();
    let v = st.inner.lock().unwrap().settings.game_garden.clone();
    v
}
#[tauri::command]
fn game_save_garden(app: AppHandle, state: String) {
    let st = app.state::<AppState>();
    let mut g = st.inner.lock().unwrap();
    g.settings.game_garden = state;
    save_settings(&g.settings);
}

fn main() {
    let settings = load_settings();
    HOOK_ENABLED.store(settings.follow_typing, Ordering::Relaxed);
    let initial = Inner {
        new_year_on: effective_new_year(&settings),
        settings,
        typing: false,
        resting: false,
        manual_rest: false,
        new_year_greeted: false,
        last_activity_ms: now_ms(),
        typing_burst_start: None,
        typing_accum_ms: 0,
        last_typing_tick: None,
        next_play_ms: now_ms() + (2 * 60 + (now_ms() % 180)) * 1000,
        wandering: false,
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            inner: Mutex::new(initial),
        })
        .invoke_handler(tauri::generate_handler![
            pet_drag,
            pet_drag_end,
            pet_context_menu,
            pet_activity,
            pet_ready,
            game_get_scores,
            game_save_score,
            game_set_sound,
            game_get_garden,
            game_save_garden
        ])
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .setup(|app| {
            let handle = app.handle().clone();
            let (size, always_on_top, sx, sy) = {
                let st = handle.state::<AppState>();
                let g = st.inner.lock().unwrap();
                (
                    size_px(&g.settings.size),
                    g.settings.always_on_top,
                    g.settings.x,
                    g.settings.y,
                )
            };
            let mut builder =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .title("太歌桌面宠物")
                    .inner_size(size, size)
                    .decorations(false)
                    .transparent(true)
                    .always_on_top(always_on_top)
                    .skip_taskbar(true)
                    .resizable(false)
                    .maximizable(false)
                    .minimizable(false)
                    .shadow(false);
            if let (Some(x), Some(y)) = (sx, sy) {
                builder = builder.position(x as f64, y as f64);
            }
            let win = builder.build()?;
            if sx.is_none() || sy.is_none() {
                // 默认右下角（工作区内留 24px）
                if let Ok(Some(m)) = win.primary_monitor() {
                    let wa = m.work_area();
                    let scale = win.scale_factor().unwrap_or(1.0);
                    let phys = (size * scale) as i32;
                    let x = wa.position.x + wa.size.width as i32 - phys - 24;
                    let y = wa.position.y + wa.size.height as i32 - phys - 24;
                    let _ = win.set_position(PhysicalPosition::new(x, y));
                }
            } else {
                let (cx, cy) = clamp_pos(&handle, sx.unwrap(), sy.unwrap(), size);
                let _ = win.set_position(PhysicalPosition::new(cx, cy));
            }
            hook::start();
            background_loop(handle.clone());
            cursor_loop(handle.clone());
            schedule_updates(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("太歌桌面宠物启动失败");
}
