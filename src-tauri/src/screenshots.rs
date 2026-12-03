//! Pictures of a game: F12 while a game Cerberus opened is in front takes one
//! of its window (only the game's picture, never the rest of the screen), kept
//! in `screenshots/<game>/` and shown on the game's page.
//!
//! F12 is watched only while such a game runs (it still reaches the game, so
//! Steam's own F12 keeps working), and the picture is taken only when the
//! window in front belongs to that game's folder. Windows keeps F12 for
//! debuggers, so it can't be registered as a hotkey: its state is read instead.

use cerberus_shared::tr;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use cerberus_shared::{Game, Screenshot, Source};
use tauri::{AppHandle, Emitter, Manager};

pub const EVENT: &str = "screenshot-taken";

/// `screenshots` in the app's data folder.
pub fn root(data: &Path) -> PathBuf {
    data.join("screenshots")
}

/// A folder name for the game's id ("recomp:zelda64recomp" -> "recomp_zelda64recomp").
fn folder_name(id: &str) -> String {
    id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '.' { c } else { '_' }).collect::<String>().trim_matches('.').to_string()
}

pub fn dir_of(data: &Path, id: &str) -> PathBuf {
    root(data).join(folder_name(id))
}

/// The game's pictures, newest first.
pub fn list(data: &Path, id: &str) -> Vec<Screenshot> {
    let Ok(entries) = fs::read_dir(dir_of(data, id)) else { return Vec::new() };
    let mut shots: Vec<Screenshot> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .map(|p| {
            let taken = fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            Screenshot { path: p.to_string_lossy().into_owned(), taken }
        })
        .collect();
    shots.sort_by(|a, b| b.taken.cmp(&a.taken).then_with(|| b.path.cmp(&a.path)));
    shots
}

/// A picture the launcher took: inside `screenshots`, a .png.
pub fn is_ours(data: &Path, path: &Path) -> bool {
    let root = dunce::canonicalize(root(data)).unwrap_or_else(|_| root(data));
    let path = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    path.starts_with(&root) && path.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) && path.is_file()
}

/// The running game a program belongs to: the one whose folder holds it.
fn owner<'a>(games: &'a [Game], program: &Path) -> Option<&'a Game> {
    let program = program.to_string_lossy().to_lowercase().replace('/', "\\");
    games.iter().find(|g| {
        let mut dirs = vec![g.install_dir.clone()];
        if let Source::Recomp { exe, .. } | Source::Local { exe } = &g.source {
            dirs.push(Path::new(exe).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default());
        }
        dirs.iter().filter(|d| d.len() > 3).any(|d| {
            let d = d.to_lowercase().replace('/', "\\");
            let d = d.trim_end_matches('\\');
            program.starts_with(&format!("{d}\\"))
        })
    })
}

/// RGBA pixels as a PNG file.
fn save_png(file: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let out = std::io::BufWriter::new(fs::File::create(file).map_err(|e| e.to_string())?);
    let mut encoder = png::Encoder::new(out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())
}

/// The window in front and its game, when it's a game Cerberus opened.
pub fn game_in_front(app: &AppHandle) -> Option<(win::Window, Game)> {
    let (window, pid) = win::foreground()?;
    if pid == std::process::id() {
        return None;
    }
    let program = win::program_of(pid)?;
    let library = app.state::<crate::library::LocalLibrary>();
    let running: Vec<Game> = app.state::<crate::sessions::Sessions>().running().iter().filter_map(|id| library.get(id).ok().flatten()).collect();
    let game = owner(&running, &program)?.clone();
    Some((window, game))
}

/// A picture of the game's window, saved and announced.
pub fn shoot(app: &AppHandle, window: win::Window, game: &Game) -> Result<(), String> {
    // Cerberus's own achievement notice isn't part of the game's picture: left
    // out of this capture only (a stream or recording still shows it).
    let notice = app.get_webview_window(crate::unlock_toast::LABEL).and_then(|w| w.hwnd().ok()).map(|h| h.0 as isize);
    if let Some(n) = notice {
        win::leave_out_of_capture(n, true);
    }
    let grabbed = win::grab(window);
    if let Some(n) = notice {
        win::leave_out_of_capture(n, false);
    }
    let (width, height, pixels) = grabbed.ok_or(tr!("A foto não saiu: o jogo está minimizado, numa tela toda preta (carregando) ou em tela cheia exclusiva."))?;
    let data = &app.state::<crate::DataDir>().0;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or_default();
    let file = dir_of(data, &game.id).join(format!("{now}.png"));
    save_png(&file, width, height, &pixels).map_err(|e| tr!("Não foi possível salvar a foto: {}", e))?;
    let _ = app.emit(EVENT, game.id.clone());
    Ok(())
}

/// F12 pressed: the picture of the game in front, if it's one Cerberus opened.
fn take(app: &AppHandle) {
    let Some((window, game)) = game_in_front(app) else { return };
    // Off the controller's loop: a 4K picture takes a while to write, and the
    // next press (or Ctrl+F12) mustn't wait on it.
    let (app, window) = (app.clone(), window as isize);
    std::thread::spawn(move || match shoot(&app, window as win::Window, &game) {
        Ok(()) => crate::notify::tell(&app, crate::notify::Kind::Screenshot, tr!("Foto salva"), &tr!("{} › Fotos", game.name)),
        Err(e) => crate::notify::tell(&app, crate::notify::Kind::Reply, tr!("Não foi possível tirar a foto"), &e),
    });
}

/// XInput's buttons, as `wButtons` has them.
const VIEW: u16 = 0x0020;
const MENU: u16 = 0x0010;
const RB: u16 = 0x0200;
/// Holding View alone this long opens the menu.
const HOLD_MS: u64 = 1000;

/// What the controller asked for while a game runs.
#[derive(Debug, PartialEq, Eq)]
enum PadAction {
    Menu,
    Photo,
}

/// The controller shortcuts during a game, from the buttons held on every
/// poll: View+Menu or holding View alone opens the menu, View+RB takes a
/// picture. Each fires once per press; holding View while pressing anything
/// else isn't a "hold" (the game is being played).
#[derive(Default)]
struct Combos {
    last: u16,
    /// When View started being held alone, and whether that hold already fired.
    view_since: Option<u64>,
    held_fired: bool,
}

impl Combos {
    /// `hold_view`: whether holding View alone opens the menu.
    fn step(&mut self, buttons: u16, now_ms: u64, hold_view: bool) -> Option<PadAction> {
        let pressed = buttons & !self.last;
        self.last = buttons;
        let view = buttons & VIEW != 0;
        if !view {
            self.view_since = None;
            self.held_fired = false;
            return None;
        }
        if pressed & MENU != 0 {
            self.held_fired = true;
            return Some(PadAction::Menu);
        }
        if pressed & RB != 0 {
            self.held_fired = true;
            return Some(PadAction::Photo);
        }
        if buttons != VIEW {
            // Something else is held with View: playing, not a shortcut.
            self.held_fired = true;
            return None;
        }
        let since = *self.view_since.get_or_insert(now_ms);
        if hold_view && !self.held_fired && now_ms.saturating_sub(since) >= HOLD_MS {
            self.held_fired = true;
            return Some(PadAction::Menu);
        }
        None
    }
}

/// Watches F12 while a game Cerberus opened runs: one picture per press, and
/// Ctrl+F12 opens or closes the menu over the game. On a controller, View+Menu
/// or holding View opens the menu, and View+RB takes a picture.
pub fn watch(app: AppHandle) {
    std::thread::spawn(move || {
        let mut was_down = false;
        let mut pads = win::Pads::default();
        let mut combos = Combos::default();
        let mut hot_key = win::HotKey::default();
        let clock = std::time::Instant::now();
        loop {
            let playing = !app.state::<crate::sessions::Sessions>().running().is_empty();
            if !playing {
                // Ctrl+F12 is the game's (or another program's) again.
                hot_key.want(false);
                was_down = false;
                std::thread::sleep(std::time::Duration::from_millis(500));
                continue;
            }
            let choices = crate::in_game::get();
            let registered = hot_key.want(choices.menu);
            if hot_key.pressed() {
                let menu = app.clone();
                let _ = app.run_on_main_thread(move || crate::overlay::toggle(&menu));
            }
            // The controller's shortcuts can be off on their own (the keyboard's stay).
            let buttons = if choices.pad { pads.buttons() } else { 0 };
            match combos.step(buttons, clock.elapsed().as_millis() as u64, choices.hold_view) {
                Some(PadAction::Menu) if choices.menu => {
                    let menu = app.clone();
                    let _ = app.run_on_main_thread(move || crate::overlay::toggle(&menu));
                }
                Some(PadAction::Photo) if choices.screenshots => take(&app),
                _ => {}
            }
            let down = win::f12_down();
            if down && !was_down {
                if win::ctrl_down() {
                    // Registered: the hot key above handled it.
                    if !choices.menu || registered {
                        was_down = down;
                        std::thread::sleep(std::time::Duration::from_millis(40));
                        continue;
                    }
                    let app = app.clone();
                    // Windows are made on the app's own thread.
                    let handle = app.clone();
                    let _ = handle.run_on_main_thread(move || crate::overlay::toggle(&app));
                } else if choices.screenshots {
                    take(&app);
                }
            }
            was_down = down;
            std::thread::sleep(std::time::Duration::from_millis(40));
        }
    });
}

#[cfg(windows)]
pub(crate) mod win {
    use std::path::PathBuf;

    pub type Window = HWND;

    use windows_sys::Win32::Foundation::{CloseHandle, HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDC, GetDIBits, ReleaseDC, SRCCOPY, SelectObject,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_F12};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, ASFW_ANY, GetClientRect, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindow, PostMessageW, SetForegroundWindow,
        WM_CLOSE,
    };

    /// The window in front and its process.
    pub fn foreground() -> Option<(HWND, u32)> {
        // SAFETY: plain Win32 queries on a window handle Windows gave us.
        unsafe {
            let window = GetForegroundWindow();
            if window.is_null() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, &mut pid);
            (pid != 0).then_some((window, pid))
        }
    }

    /// The program file a process runs.
    pub fn program_of(pid: u32) -> Option<PathBuf> {
        // SAFETY: the handle is checked and closed; the buffer's size is passed.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return None;
            }
            let mut buffer = vec![0u16; 1024];
            let mut size = buffer.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size);
            CloseHandle(process);
            (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&buffer[..size as usize])))
        }
    }

    /// The window's inside (no title bar) as it is on screen, in RGBA.
    pub fn grab(window: HWND) -> Option<(u32, u32, Vec<u8>)> {
        // SAFETY: every GDI object made here is released before returning; the
        // pixel buffer is sized for the bitmap GetDIBits fills.
        unsafe {
            if IsIconic(window) != 0 {
                return None;
            }
            let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetClientRect(window, &mut rect) == 0 {
                return None;
            }
            let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
            if width <= 0 || height <= 0 || width > 16384 || height > 16384 {
                return None;
            }
            let mut corner = POINT { x: 0, y: 0 };
            ClientToScreen(window, &mut corner);
            let screen = GetDC(std::ptr::null_mut());
            let memory = CreateCompatibleDC(screen);
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let old = SelectObject(memory, bitmap);
            let copied = BitBlt(memory, 0, 0, width, height, screen, corner.x, corner.y, SRCCOPY | CAPTUREBLT) != 0;
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut pixels = vec![0u8; (width * height * 4) as usize];
            let lines = if copied { GetDIBits(memory, bitmap, 0, height as u32, pixels.as_mut_ptr().cast(), &mut info, DIB_RGB_COLORS) } else { 0 };
            SelectObject(memory, old);
            DeleteObject(bitmap);
            DeleteDC(memory);
            ReleaseDC(std::ptr::null_mut(), screen);
            if lines != height {
                return None;
            }
            // Windows gives blue, green, red; the PNG wants red first, and opaque.
            for px in pixels.as_chunks_mut::<4>().0 {
                px.swap(0, 2);
                px[3] = 255;
            }
            // An all-black picture is a game Windows can't see (exclusive full screen).
            if pixels.as_chunks::<4>().0.iter().all(|p| p[0] == 0 && p[1] == 0 && p[2] == 0) {
                return None;
            }
            Some((width as u32, height as u32, pixels))
        }
    }

    /// Whether F12 is held down now.
    pub fn f12_down() -> bool {
        // SAFETY: reads the key's state; no memory is passed.
        unsafe { (GetAsyncKeyState(VK_F12 as i32) as u16 & 0x8000) != 0 }
    }

    pub fn ctrl_down() -> bool {
        // SAFETY: as above.
        unsafe { (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0 }
    }

    /// Ctrl+F12 registered with Windows (RegisterHotKey) while a game runs: a
    /// hot key gives Cerberus the right to bring its menu to the front with the
    /// keyboard, which a key read in the background doesn't. Registered and
    /// read on the one thread that watches the keys.
    #[derive(Default)]
    pub struct HotKey {
        on: bool,
    }

    const HOT_KEY_ID: i32 = 0x0CB1;

    impl HotKey {
        /// Registers or lets go of Ctrl+F12; whether it's registered now (another
        /// program may hold it: then the key is read the old way).
        pub fn want(&mut self, on: bool) -> bool {
            use windows_sys::Win32::UI::Input::KeyboardAndMouse::{MOD_CONTROL, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey};
            if on && !self.on {
                // SAFETY: a thread hot key (no window); the id is ours.
                self.on = unsafe { RegisterHotKey(std::ptr::null_mut(), HOT_KEY_ID, MOD_CONTROL | MOD_NOREPEAT, u32::from(VK_F12)) } != 0;
            } else if !on && self.on {
                // SAFETY: the same id on the same thread.
                unsafe { UnregisterHotKey(std::ptr::null_mut(), HOT_KEY_ID) };
                self.on = false;
            }
            self.on
        }

        /// Whether Ctrl+F12 was pressed since the last look.
        pub fn pressed(&self) -> bool {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, PM_REMOVE, PeekMessageW, WM_HOTKEY};
            if !self.on {
                return false;
            }
            let mut seen = false;
            // SAFETY: `msg` is a plain out-parameter; only this thread's hot key messages.
            unsafe {
                let mut msg: MSG = std::mem::zeroed();
                while PeekMessageW(&mut msg, std::ptr::null_mut(), WM_HOTKEY, WM_HOTKEY, PM_REMOVE) != 0 {
                    seen |= msg.wParam == HOT_KEY_ID as usize;
                }
            }
            seen
        }
    }

    impl Drop for HotKey {
        fn drop(&mut self) {
            self.want(false);
        }
    }

    /// The Xbox-style controllers (XInput). Asking a missing one is slow, so
    /// those are asked again only every two seconds or so.
    #[derive(Default)]
    pub struct Pads {
        missing_until: [u32; 4],
        tick: u32,
    }

    impl Pads {
        /// The buttons held now, on any controller together.
        pub fn buttons(&mut self) -> u16 {
            use windows_sys::Win32::UI::Input::XboxController::{XINPUT_STATE, XInputGetState};
            self.tick = self.tick.wrapping_add(1);
            let mut held = 0u16;
            for pad in 0..4u32 {
                if self.missing_until[pad as usize] > self.tick {
                    continue;
                }
                let mut state: XINPUT_STATE = unsafe { std::mem::zeroed() };
                // SAFETY: the state is a plain struct XInput fills.
                if unsafe { XInputGetState(pad, &mut state) } != 0 {
                    self.missing_until[pad as usize] = self.tick + 50;
                    continue;
                }
                held |= state.Gamepad.wButtons;
            }
            held
        }
    }

    /// Where the window's inside is on screen: x, y, width, height in pixels.
    pub fn client_rect(window: HWND) -> Option<(i32, i32, i32, i32)> {
        // SAFETY: plain Win32 queries on a window handle Windows gave us.
        unsafe {
            if IsIconic(window) != 0 {
                return None;
            }
            let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetClientRect(window, &mut rect) == 0 {
                return None;
            }
            let mut corner = POINT { x: 0, y: 0 };
            ClientToScreen(window, &mut corner);
            let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
            (width > 0 && height > 0).then_some((corner.x, corner.y, width, height))
        }
    }

    /// Puts a window in front and gives it the keyboard, if it still exists.
    pub fn bring_to_front(window: isize) {
        let window = window as HWND;
        // SAFETY: IsWindow checks the handle before it's used.
        unsafe {
            if !window.is_null() && IsWindow(window) != 0 {
                AllowSetForegroundWindow(ASFW_ANY);
                SetForegroundWindow(window);
            }
        }
    }

    /// Leaves one of Cerberus's windows out of screen captures (WDA_EXCLUDEFROMCAPTURE), or puts it back.
    pub fn leave_out_of_capture(window: isize, out: bool) {
        use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity;
        // SAFETY: a window of this process; a stale handle only fails.
        unsafe { SetWindowDisplayAffinity(window as HWND, if out { 0x11 } else { 0 }) };
    }

    /// The window is still there.
    pub fn still_open(window: isize) -> bool {
        // SAFETY: IsWindow only checks the handle.
        unsafe { IsWindow(window as HWND) != 0 }
    }

    /// Asks a window to close, as its X button would.
    pub fn ask_to_close(window: isize) {
        let window = window as HWND;
        // SAFETY: IsWindow checks the handle; posting doesn't wait on the game.
        unsafe {
            if IsWindow(window) != 0 {
                PostMessageW(window, WM_CLOSE, 0, 0);
            }
        }
    }
}

#[cfg(not(windows))]
pub(crate) mod win {
    use std::path::PathBuf;
    pub type Window = ();
    pub fn ctrl_down() -> bool {
        false
    }

    #[derive(Default)]
    pub struct HotKey;

    impl HotKey {
        pub fn want(&mut self, _: bool) -> bool {
            false
        }

        pub fn pressed(&self) -> bool {
            false
        }
    }
    #[derive(Default)]
    pub struct Pads;
    impl Pads {
        pub fn buttons(&mut self) -> u16 {
            0
        }
    }
    pub fn client_rect(_: ()) -> Option<(i32, i32, i32, i32)> {
        None
    }
    pub fn bring_to_front(_: isize) {}
    pub fn ask_to_close(_: isize) {}

    pub fn still_open(_: isize) -> bool {
        false
    }

    pub fn leave_out_of_capture(_: isize, _: bool) {}
    pub fn foreground() -> Option<((), u32)> {
        None
    }
    pub fn program_of(_: u32) -> Option<PathBuf> {
        None
    }
    pub fn grab(_: ()) -> Option<(u32, u32, Vec<u8>)> {
        None
    }
    pub fn f12_down() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn ctrl_f12_is_taken_only_while_wanted_and_another_holder_is_noticed() {
        let mut mine = win::HotKey::default();
        assert!(mine.want(true), "registered");
        assert!(!mine.pressed(), "nothing pressed yet");
        // Another holder (here another thread) can't have it meanwhile: the key is then read the old way.
        let other = std::thread::spawn(|| win::HotKey::default().want(true)).join().unwrap();
        assert!(!other);
        assert!(!mine.want(false), "let go");
        let again = std::thread::spawn(|| {
            let mut h = win::HotKey::default();
            h.want(true)
        })
        .join()
        .unwrap();
        assert!(again, "free once let go");
    }

    #[test]
    fn controller_shortcuts_fire_once_and_not_while_playing() {
        let mut c = Combos::default();
        // View+Menu: the menu, once.
        assert_eq!(c.step(VIEW, 0, true), None);
        assert_eq!(c.step(VIEW | MENU, 40, true), Some(PadAction::Menu));
        assert_eq!(c.step(VIEW | MENU, 80, true), None);
        assert_eq!(c.step(0, 120, true), None);
        // View+RB: a picture, and holding on doesn't open the menu later.
        assert_eq!(c.step(VIEW, 200, true), None);
        assert_eq!(c.step(VIEW | RB, 240, true), Some(PadAction::Photo));
        assert_eq!(c.step(VIEW, 2000, true), None);
        assert_eq!(c.step(0, 2040, true), None);
        // Holding View alone for a second: the menu, once.
        assert_eq!(c.step(VIEW, 3000, true), None);
        assert_eq!(c.step(VIEW, 3900, true), None);
        assert_eq!(c.step(VIEW, 4000, true), Some(PadAction::Menu));
        assert_eq!(c.step(VIEW, 6000, true), None);
        assert_eq!(c.step(0, 6040, true), None);
        // View held while playing (another button too): nothing.
        assert_eq!(c.step(VIEW | 0x1000, 7000, true), None);
        assert_eq!(c.step(VIEW, 7100, true), None);
        assert_eq!(c.step(VIEW, 9000, true), None);
        assert_eq!(c.step(0, 9040, true), None);
        // RB alone is the game's.
        assert_eq!(c.step(RB, 10000, true), None);
        // "Holding View opens the menu" off (the default): a long hold does nothing,
        // View + Menu still opens it.
        let mut c = Combos::default();
        assert_eq!(c.step(VIEW, 0, false), None);
        assert_eq!(c.step(VIEW, 3000, false), None, "a long hold: nothing");
        assert_eq!(c.step(VIEW | MENU, 3040, false), Some(PadAction::Menu));
    }

    fn game(id: &str, dir: &str, exe: &str) -> Game {
        serde_json::from_value(serde_json::json!({
            "id": id, "name": id, "install_dir": dir, "cover_path": null, "cover_url": null,
            "source": {"kind": "local", "exe": exe}
        }))
        .unwrap()
    }

    #[test]
    fn only_the_running_games_own_window_is_taken() {
        let games = vec![game("local:a", r"D:\Games\Zelda", r"D:\Games\Zelda\bin\zelda.exe"), game("local:b", "", r"E:\Other\b.exe")];
        assert_eq!(owner(&games, Path::new(r"d:\games\zelda\bin\zelda.exe")).map(|g| g.id.as_str()), Some("local:a"));
        assert_eq!(owner(&games, Path::new(r"E:\Other\b.exe")).map(|g| g.id.as_str()), Some("local:b"));
        assert!(owner(&games, Path::new(r"D:\Games\Zelda2\x.exe")).is_none(), "a folder beside isn't inside");
        assert!(owner(&games, Path::new(r"C:\Windows\explorer.exe")).is_none());
    }

    #[test]
    fn pictures_are_saved_and_listed_newest_first() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path();
        assert_eq!(folder_name("recomp:zelda64recomp"), "recomp_zelda64recomp");
        let first = dir_of(data, "recomp:x").join("1.png");
        save_png(&first, 2, 1, &[255, 0, 0, 255, 0, 255, 0, 255]).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let second = dir_of(data, "recomp:x").join("2.png");
        save_png(&second, 1, 1, &[0, 0, 255, 255]).unwrap();
        let shots = list(data, "recomp:x");
        assert_eq!(shots.len(), 2);
        assert!(shots[0].path.ends_with("2.png") || shots[0].taken == shots[1].taken);
        assert!(is_ours(data, &first));
        assert!(!is_ours(data, &data.join("elsewhere.png")));
        assert_eq!(&fs::read(&first).unwrap()[1..4], b"PNG");
    }
}
