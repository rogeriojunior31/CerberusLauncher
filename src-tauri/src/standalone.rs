//! Standalone emulators, beside RetroArch: DuckStation, PCSX2, RPCS3, PPSSPP,
//! Dolphin and Cemu. Each is installed from its own project's official
//! release (never from anywhere else, and never with BIOS or firmware), or
//! found where the player already has it. The folders each emulator already
//! lists games from are read (only read) so those games join the classics.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cerberus_shared::{StandaloneView, tr};
use serde_json::Value;

/// Where an emulator's Windows build comes from.
pub enum Source {
    /// A GitHub release: the newest stable one, or a fixed tag (a rolling build).
    GitHub { repo: &'static str, tag: Option<&'static str>, asset: fn(&str) -> bool },
    /// Dolphin publishes its builds on its own site, named after its tags.
    Dolphin,
}

pub struct Emulator {
    pub id: &'static str,
    pub name: &'static str,
    /// The consoles it plays, as the ROM scan names them.
    pub consoles: &'static [&'static str],
    /// The program, by any of these file names.
    pub exe: &'static [&'static str],
    pub source: Source,
    /// The arguments that open a game straight away, in full screen.
    pub args: fn(&Path) -> Vec<String>,
    /// Where Windows installers usually put it, under Program Files or the user's programs.
    pub installed_in: &'static [&'static str],
}

fn path(rom: &Path) -> String {
    rom.to_string_lossy().into_owned()
}

pub const ALL: &[Emulator] = &[
    Emulator {
        id: "duckstation",
        name: "DuckStation",
        consoles: &["ps1"],
        exe: &["duckstation-qt-x64-ReleaseLTCG.exe", "duckstation-qt.exe"],
        source: Source::GitHub { repo: "stenzek/duckstation", tag: Some("latest"), asset: |n| n.eq_ignore_ascii_case("duckstation-windows-x64-release.zip") },
        args: |rom| vec!["-batch".into(), "-fullscreen".into(), "--".into(), path(rom)],
        installed_in: &["DuckStation"],
    },
    Emulator {
        id: "pcsx2",
        name: "PCSX2",
        consoles: &["ps2"],
        exe: &["pcsx2-qt.exe", "pcsx2-qtx64-avx2.exe", "pcsx2-qtx64.exe"],
        source: Source::GitHub { repo: "PCSX2/pcsx2", tag: None, asset: |n| n.starts_with("pcsx2-v") && n.ends_with("-windows-x64-Qt.7z") },
        args: |rom| vec!["-batch".into(), "-fullscreen".into(), "--".into(), path(rom)],
        installed_in: &["PCSX2"],
    },
    Emulator {
        id: "rpcs3",
        name: "RPCS3",
        consoles: &["ps3"],
        exe: &["rpcs3.exe"],
        source: Source::GitHub { repo: "RPCS3/rpcs3-binaries-win", tag: None, asset: |n| n.starts_with("rpcs3-") && (n.ends_with("_win64.7z") || n.ends_with("_win64_msvc.7z")) },
        args: |rom| vec!["--no-gui".into(), path(rom)],
        installed_in: &["RPCS3"],
    },
    Emulator {
        id: "ppsspp",
        name: "PPSSPP",
        consoles: &["psp"],
        exe: &["PPSSPPWindows64.exe", "PPSSPPWindows.exe"],
        source: Source::GitHub { repo: "hrydgard/PPSSPP", tag: None, asset: |n| n.starts_with("PPSSPP-v") && n.ends_with("-Windows-x64.zip") },
        args: |rom| vec!["--fullscreen".into(), path(rom)],
        installed_in: &["PPSSPP"],
    },
    Emulator {
        id: "dolphin",
        name: "Dolphin",
        consoles: &["gc", "wii"],
        exe: &["Dolphin.exe"],
        source: Source::Dolphin,
        args: |rom| vec!["-b".into(), "-e".into(), path(rom)],
        installed_in: &["Dolphin", "Dolphin-x64", "Dolphin Emulator"],
    },
    Emulator {
        id: "cemu",
        name: "Cemu",
        consoles: &["wiiu"],
        exe: &["Cemu.exe"],
        source: Source::GitHub { repo: "cemu-project/Cemu", tag: None, asset: |n| n.starts_with("cemu-") && n.ends_with("-windows-x64.zip") },
        args: |rom| vec!["-f".into(), "-g".into(), path(rom)],
        installed_in: &["Cemu"],
    },
    // Xbox 360: the community's current builds of Xenia. No BIOS needed.
    Emulator {
        id: "xenia",
        name: "Xenia Canary",
        consoles: &["x360"],
        exe: &["xenia_canary.exe", "xenia.exe"],
        source: Source::GitHub { repo: "xenia-canary/xenia-canary-releases", tag: None, asset: |n| n.starts_with("xenia_canary_windows") && n.ends_with(".zip") },
        args: |rom| vec!["--fullscreen=true".into(), path(rom)],
        installed_in: &["Xenia", "Xenia Canary"],
    },
    // The original Xbox. It asks for the player's own console files (BIOS, MCPX
    // and hard disk image) on first start; Cerberus never downloads them.
    Emulator {
        id: "xemu",
        name: "xemu",
        consoles: &["xbox"],
        exe: &["xemu.exe"],
        source: Source::GitHub { repo: "xemu-project/xemu", tag: None, asset: |n| n.starts_with("xemu-") && n.ends_with("-windows-x86_64.zip") && !n.contains("-dbg-") },
        args: |rom| vec!["-full-screen".into(), "-dvd_path".into(), path(rom)],
        installed_in: &["xemu"],
    },
    // Game Boy, Color and Advance: an alternative to RetroArch's cores. Saves
    // stay beside each ROM, as mGBA keeps them.
    Emulator {
        id: "mgba",
        name: "mGBA",
        consoles: &["gb", "gbc", "gba"],
        exe: &["mGBA.exe"],
        source: Source::GitHub { repo: "mgba-emu/mgba", tag: None, asset: |n| n.starts_with("mGBA-") && n.ends_with("-win64.7z") },
        args: |rom| vec!["-f".into(), path(rom)],
        installed_in: &["mGBA"],
    },
    // Nintendo DS. Its own free BIOS plays most games; the player's console files are optional.
    Emulator {
        id: "melonds",
        name: "melonDS",
        consoles: &["ds"],
        exe: &["melonDS.exe"],
        source: Source::GitHub { repo: "melonDS-emu/melonDS", tag: None, asset: |n| n.starts_with("melonDS-") && n.ends_with("-windows-x86_64.zip") },
        args: |rom| vec!["-f".into(), path(rom)],
        installed_in: &["melonDS"],
    },
    // Nintendo 3DS: Citra's continuation. Plays decrypted games; no BIOS.
    Emulator {
        id: "azahar",
        name: "Azahar",
        consoles: &["3ds"],
        exe: &["azahar.exe"],
        source: Source::GitHub { repo: "azahar-emu/azahar", tag: None, asset: |n| n.starts_with("azahar-windows-msvc-") && n.ends_with(".zip") },
        args: |rom| vec!["-f".into(), path(rom)],
        installed_in: &["Azahar"],
    },
    // Dreamcast. Its own BIOS replacement plays most games.
    Emulator {
        id: "flycast",
        name: "Flycast",
        consoles: &["dc"],
        exe: &["flycast.exe"],
        source: Source::GitHub { repo: "flyinghead/flycast", tag: None, asset: |n| n.starts_with("flycast-win64-") && n.ends_with(".zip") },
        args: |rom| vec!["-config".into(), "window:fullscreen=yes".into(), path(rom)],
        installed_in: &["Flycast"],
    },
    // Nintendo 64: mupen64plus with its own window, the portable build (its
    // settings and saves beside it).
    Emulator {
        id: "rmg",
        name: "RMG",
        consoles: &["n64"],
        exe: &["RMG.exe"],
        source: Source::GitHub { repo: "Rosalie241/RMG", tag: None, asset: |n| n.starts_with("RMG-Portable-Windows64-") && n.ends_with(".zip") },
        args: |rom| vec!["-f".into(), "-q".into(), path(rom)],
        installed_in: &["RMG", "Rosalie's Mupen GUI"],
    },
    Emulator {
        id: "snes9x",
        name: "Snes9x",
        consoles: &["snes"],
        exe: &["snes9x-x64.exe", "snes9x.exe"],
        source: Source::GitHub { repo: "snes9xgit/snes9x", tag: None, asset: |n| n.starts_with("snes9x-") && n.ends_with("-win32-x64.zip") },
        args: |rom| vec![path(rom)],
        installed_in: &["Snes9x"],
    },
    // Several consoles in one program, accurate: NES, SNES, the Game Boys, the
    // Sega 8-bit ones and the PC Engine. The first start asks where to keep its files.
    Emulator {
        id: "mesen",
        name: "Mesen",
        consoles: &["nes", "snes", "gb", "gbc", "gba", "sms", "gg", "pce"],
        exe: &["Mesen.exe"],
        source: Source::GitHub { repo: "SourMesen/Mesen2", tag: None, asset: |n| n.starts_with("Mesen_") && n.ends_with("_Windows.zip") },
        args: |rom| vec!["--fullscreen".into(), path(rom)],
        installed_in: &["Mesen"],
    },
    // From the NES to the N64, the Mega Drive and its add-ons; tells the console by the file.
    Emulator {
        id: "ares",
        name: "ares",
        consoles: &["nes", "snes", "n64", "gb", "gbc", "gba", "genesis", "32x", "segacd", "sms", "gg", "pce"],
        exe: &["ares.exe"],
        source: Source::GitHub { repo: "ares-emulator/ares", tag: None, asset: |n| n.eq_ignore_ascii_case("ares-windows-x64.zip") },
        args: |rom| vec!["--fullscreen".into(), path(rom)],
        installed_in: &["ares"],
    },
    // Nintendo 64, a single program. Portable: its settings and saves beside it.
    Emulator {
        id: "gopher64",
        name: "gopher64",
        consoles: &["n64"],
        exe: &["gopher64-windows-x86_64.exe", "gopher64.exe"],
        source: Source::GitHub { repo: "gopher64/gopher64", tag: None, asset: |n| n.eq_ignore_ascii_case("gopher64-windows-x86_64.exe") },
        args: |rom| vec!["--fullscreen".into(), path(rom)],
        installed_in: &["gopher64"],
    },
    // PS4: games kept as folders (eboot.bin beside sce_sys). Its settings and
    // saves go in a "user" folder beside it.
    Emulator {
        id: "shadps4",
        name: "shadPS4",
        consoles: &["ps4"],
        exe: &["shadPS4.exe"],
        source: Source::GitHub { repo: "shadps4-emu/shadPS4", tag: None, asset: |n| n.starts_with("shadps4-win64-sdl-") && n.ends_with(".zip") },
        args: |rom| vec!["-f".into(), "true".into(), "-g".into(), path(rom)],
        installed_in: &["shadPS4"],
    },
    // PS Vita: games installed in Vita3K (ux0/app/<id>), opened by their id. It
    // asks for the Vita's system software on its first start.
    Emulator {
        id: "vita3k",
        name: "Vita3K",
        consoles: &["vita"],
        exe: &["Vita3K.exe"],
        source: Source::GitHub { repo: "Vita3K/Vita3K", tag: Some("continuous"), asset: |n| n.eq_ignore_ascii_case("windows-latest.zip") },
        args: vita3k_args,
        installed_in: &["Vita3K"],
    },
    // Arcade: a ROM set's zip, opened by its name from its own folder. MAME
    // plays the sets made for its own version.
    Emulator {
        id: "mame",
        name: "MAME",
        consoles: &["arcade"],
        exe: &["mame.exe"],
        source: Source::GitHub { repo: "mamedev/mame", tag: None, asset: |n| n.starts_with("mame") && n.ends_with("b_x64.exe") },
        args: mame_args,
        installed_in: &["MAME"],
    },
];

/// A custom emulator's arguments: words split at spaces, a quoted part kept
/// whole, `{rom}` replaced by the game's path (added at the end when missing).
pub fn custom_args(template: &str, rom: &Path) -> Vec<String> {
    let rom = path(rom);
    let mut words: Vec<String> = Vec::new();
    let (mut word, mut quoted, mut started) = (String::new(), false, false);
    for c in template.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        words.push(word);
    }
    if !words.iter().any(|w| w.contains("{rom}")) {
        words.push("{rom}".to_string());
    }
    words.into_iter().map(|w| w.replace("{rom}", &rom)).collect()
}

/// Vita3K opens an installed game by its id: its folder's name (ux0/app/PCSE00000/eboot.bin).
fn vita3k_args(rom: &Path) -> Vec<String> {
    let id = rom.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    vec!["-F".into(), "-r".into(), id]
}

/// MAME opens a set by its name, looked for in its folder (and MAME's own roms
/// folder, for the BIOS sets kept there).
fn mame_args(rom: &Path) -> Vec<String> {
    let folder = rom.parent().map(path).unwrap_or_default();
    let set = rom.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    vec!["-rompath".into(), format!("{folder};roms"), "-skip_gameinfo".into(), set]
}

pub fn find(id: &str) -> Option<&'static Emulator> {
    ALL.iter().find(|e| e.id == id)
}

/// The emulators that play a console.
pub fn for_console(console: &str) -> impl Iterator<Item = &'static Emulator> + '_ {
    ALL.iter().filter(move |e| e.consoles.contains(&console))
}

/// Where Cerberus keeps the emulators it installs.
pub fn managed_dir(data: &Path, id: &str) -> PathBuf {
    data.join("emulators").join(id)
}

/// The program inside a folder, a few levels down at most (archives often wrap it in one).
fn program_in(dir: &Path, names: &[&str], depth: u32) -> Option<PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.file_name().is_some_and(|n| names.iter().any(|w| n.eq_ignore_ascii_case(w))) {
            return Some(p);
        }
        if p.is_dir() {
            subdirs.push(p);
        }
    }
    if depth == 0 {
        return None;
    }
    subdirs.into_iter().find_map(|d| program_in(&d, names, depth - 1))
}

/// The emulator's program: the one the player picked, Cerberus's own copy, or
/// one installed in the usual places. `bool`: it's Cerberus's own.
pub fn locate(data: &Path, picked: Option<&Path>, emulator: &Emulator) -> Option<(PathBuf, bool)> {
    if let Some(p) = picked.filter(|p| p.is_file()) {
        return Some((p.to_path_buf(), false));
    }
    if let Some(p) = program_in(&managed_dir(data, emulator.id), emulator.exe, 2) {
        return Some((p, true));
    }
    let roots: Vec<PathBuf> = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"]
        .iter()
        .filter_map(|v| std::env::var_os(v).map(PathBuf::from))
        .chain(std::env::var_os("LOCALAPPDATA").map(|l| PathBuf::from(l).join("Programs")))
        .collect();
    roots.iter().flat_map(|r| emulator.installed_in.iter().map(move |d| r.join(d))).find_map(|d| program_in(&d, emulator.exe, 1)).map(|p| (p, false))
}

// ---------- the folders each emulator lists games from (read only) ----------

/// Values of `key` under `[section]` in an INI file (keys may repeat).
fn ini_values(text: &str, section: &str, key: &str) -> Vec<String> {
    let mut current = String::new();
    let mut found = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name.trim().to_string();
            continue;
        }
        if !current.eq_ignore_ascii_case(section) {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let k = k.trim();
            if k.eq_ignore_ascii_case(key) || (key.ends_with('*') && k.to_ascii_lowercase().starts_with(&key[..key.len() - 1].to_ascii_lowercase())) {
                let v = v.trim().trim_matches('"').trim();
                if !v.is_empty() {
                    found.push(v.to_string());
                }
            }
        }
    }
    found
}

/// Every `<Entry>` inside Cemu's `<GamePaths>`.
fn cemu_paths(xml: &str) -> Vec<String> {
    let Some(start) = xml.find("<GamePaths>") else { return Vec::new() };
    let end = xml[start..].find("</GamePaths>").map_or(xml.len(), |e| start + e);
    let mut out = Vec::new();
    let mut rest = &xml[start..end];
    while let Some(i) = rest.find("<Entry>") {
        rest = &rest[i + 7..];
        let Some(j) = rest.find("</Entry>") else { break };
        let value = rest[..j].trim();
        if !value.is_empty() {
            out.push(value.replace("&amp;", "&"));
        }
        rest = &rest[j..];
    }
    out
}

/// The game folders listed in RPCS3's `games.yml` ("SERIAL: folder").
fn rpcs3_paths(yml: &str) -> Vec<String> {
    yml.lines()
        .filter_map(|l| l.split_once(": "))
        .map(|(_, v)| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string())
        .filter(|v| !v.is_empty())
        .collect()
}

/// The player's Documents folder where Windows really keeps it: often inside
/// OneDrive, which is where emulators look too.
pub(crate) fn documents() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::CoTaskMemFree;
        use windows::Win32::UI::Shell::{FOLDERID_Documents, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
        // SAFETY: the returned string is read once, then freed with the COM allocator that made it.
        let known = unsafe {
            SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok().map(|text| {
                let path = text.to_string().ok().map(PathBuf::from);
                CoTaskMemFree(Some(text.0 as *const _));
                path
            })
        };
        if let Some(Some(path)) = known {
            return Some(path);
        }
    }
    std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Documents"))
}

fn appdata() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(PathBuf::from)
}

/// The settings files an emulator may keep: beside the program when it's
/// portable, in the user's folders otherwise.
fn config_files(id: &str, exe: Option<&Path>) -> Vec<PathBuf> {
    let beside = exe.and_then(Path::parent).map(Path::to_path_buf);
    let mut files = Vec::new();
    let mut add = |base: Option<PathBuf>, rel: &str| {
        if let Some(b) = base {
            files.push(b.join(rel));
        }
    };
    match id {
        "duckstation" => {
            add(beside.clone(), "settings.ini");
            add(documents(), "DuckStation/settings.ini");
            add(std::env::var_os("LOCALAPPDATA").map(PathBuf::from), "DuckStation/settings.ini");
        }
        "pcsx2" => {
            add(beside.clone(), "inis/PCSX2.ini");
            add(documents(), "PCSX2/inis/PCSX2.ini");
        }
        "rpcs3" => {
            add(beside.clone(), "config/games.yml");
            add(beside.clone(), "games.yml");
        }
        "ppsspp" => {
            add(beside.clone(), "memstick/PSP/SYSTEM/ppsspp.ini");
            add(documents(), "PPSSPP/PSP/SYSTEM/ppsspp.ini");
        }
        "dolphin" => {
            add(beside.clone(), "User/Config/Dolphin.ini");
            add(appdata(), "Dolphin Emulator/Config/Dolphin.ini");
            add(documents(), "Dolphin Emulator/Config/Dolphin.ini");
        }
        "cemu" => {
            add(beside.clone(), "settings.xml");
            add(beside.clone(), "portable/settings.xml");
            add(appdata(), "Cemu/settings.xml");
        }
        "flycast" => add(beside.clone(), "emu.cfg"),
        "azahar" => {
            add(beside.clone(), "user/config/qt-config.ini");
            add(appdata(), "Azahar/config/qt-config.ini");
        }
        "rmg" => add(beside.clone(), "Config/mupen64plus.cfg"),
        "shadps4" => {
            add(beside.clone(), "user/config.json");
            add(appdata(), "shadPS4/config.json");
        }
        _ => {}
    }
    files
}

/// Azahar's game folders: `Paths\gamedirs\<n>\path` under `[UI]`, but not its
/// own storage ("INSTALLED", "SYSTEM").
fn azahar_paths(text: &str) -> Vec<String> {
    let mut current = String::new();
    let mut found = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            current = name.to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        let key = key.trim().replace('/', "\\");
        let value = value.trim().trim_matches('"');
        if current == "UI" && key.starts_with("Paths\\gamedirs\\") && key.ends_with("\\path") && !matches!(value, "INSTALLED" | "SYSTEM" | "") {
            found.push(value.to_string());
        }
    }
    found
}

/// shadPS4's game folders: `General.install_dirs` in its config.json, the ones turned on.
fn shadps4_paths(text: &str) -> Vec<String> {
    let Ok(json) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    json.pointer("/General/install_dirs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|d| d.get("enabled").and_then(Value::as_bool) != Some(false))
        .filter_map(|d| d.get("path").and_then(Value::as_str).map(str::to_string))
        .collect()
}

/// The game folders one emulator's settings list.
pub fn folders_in(id: &str, text: &str) -> Vec<String> {
    match id {
        "duckstation" | "pcsx2" => [ini_values(text, "GameList", "RecursivePaths"), ini_values(text, "GameList", "Paths")].concat(),
        "ppsspp" => ini_values(text, "General", "CurrentDirectory"),
        "dolphin" => ini_values(text, "General", "ISOPath*").into_iter().filter(|v| !v.chars().all(|c| c.is_ascii_digit())).collect(),
        "cemu" => cemu_paths(text),
        "rpcs3" => rpcs3_paths(text),
        "flycast" => ini_values(text, "config", "Dreamcast.ContentPath").iter().flat_map(|v| v.split(';')).map(str::trim).filter(|v| !v.is_empty()).map(str::to_string).collect(),
        "azahar" => azahar_paths(text),
        "rmg" => ini_values(text, "Rosalie's Mupen GUI RomBrowser", "Directory"),
        "shadps4" => shadps4_paths(text),
        _ => Vec::new(),
    }
}

/// Where Vita3K may keep the Vita's storage (ux0, vs0...): its portable
/// folder, or the user's (an older copy keeps it straight in either).
pub fn vita3k_fs(exe: &Path) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(dir) = exe.parent() {
        roots.push(dir.join("portable").join("fs"));
        roots.push(dir.to_path_buf());
    }
    if let Some(base) = appdata().map(|a| a.join("Vita3K").join("Vita3K")) {
        roots.push(base.join("fs"));
        roots.push(base);
    }
    roots
}

/// Where Vita3K keeps the games installed in it.
fn vita3k_apps(exe: &Path) -> Vec<PathBuf> {
    vita3k_fs(exe).into_iter().map(|r| r.join("ux0").join("app")).collect()
}

/// Every folder the emulators on this PC (RetroArch too) list games from, that exists.
pub fn game_folders(data: &Path, picked: &BTreeMap<String, PathBuf>, retroarch: Option<&Path>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for folder in retroarch.map(retroarch_folders).unwrap_or_default() {
        let folder = PathBuf::from(folder.replace('/', "\\"));
        if folder.is_dir() && !out.iter().any(|o| o == &folder) {
            out.push(folder);
        }
    }
    for emulator in ALL {
        let exe = locate(data, picked.get(emulator.id).map(PathBuf::as_path), emulator).map(|(p, _)| p);
        // Vita games live in Vita3K itself, not in a ROM folder.
        let installed = match (emulator.id, exe.as_deref()) {
            ("vita3k", Some(exe)) => vita3k_apps(exe),
            _ => Vec::new(),
        };
        for folder in installed {
            if folder.is_dir() && !out.iter().any(|o| o == &folder) {
                out.push(folder);
            }
        }
        for file in config_files(emulator.id, exe.as_deref()) {
            let Ok(text) = fs::read_to_string(&file) else { continue };
            for folder in folders_in(emulator.id, &text) {
                let folder = PathBuf::from(folder.replace('/', "\\"));
                if folder.is_dir() && !out.iter().any(|o| o == &folder) {
                    out.push(folder);
                }
            }
        }
    }
    out
}

// ---------- BIOS and firmware (the player's own, never downloaded) ----------

/// A PlayStation BIOS is 512 KB; a PlayStation 2 BIOS, 4 MB.
const PS1_BIOS: u64 = 512 * 1024;
const PS2_BIOS: u64 = 4 * 1024 * 1024;

/// What an emulator needs from the player's own console before games start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Needs {
    Ps1Bios,
    Ps2Bios,
    /// PS3 system software, installed by RPCS3 from the player's PS3UPDAT.PUP.
    Ps3Firmware,
    /// PS Vita system software, installed by Vita3K from the player's PSVUPDAT.PUP.
    VitaFirmware,
}

impl Needs {
    /// System software the emulator installs from a file, not BIOS files to copy.
    pub fn is_firmware(self) -> bool {
        matches!(self, Needs::Ps3Firmware | Needs::VitaFirmware)
    }
}

pub fn needs(id: &str) -> Option<Needs> {
    match id {
        "duckstation" => Some(Needs::Ps1Bios),
        "pcsx2" => Some(Needs::Ps2Bios),
        "rpcs3" => Some(Needs::Ps3Firmware),
        "vita3k" => Some(Needs::VitaFirmware),
        _ => None,
    }
}

fn portable(exe: &Path) -> bool {
    exe.parent().is_some_and(|d| d.join("portable.txt").is_file() || d.join("portable.ini").is_file())
}

/// Where the emulator looks for its BIOS (or firmware) on this PC.
pub fn bios_dir(id: &str, exe: &Path) -> Option<PathBuf> {
    let beside = exe.parent()?.to_path_buf();
    match id {
        "duckstation" if portable(exe) => Some(beside.join("bios")),
        "duckstation" => documents().map(|d| d.join("DuckStation").join("bios")),
        "pcsx2" if portable(exe) => Some(beside.join("bios")),
        "pcsx2" => documents().map(|d| d.join("PCSX2").join("bios")),
        "rpcs3" => Some(beside.join("dev_flash").join("sys").join("external")),
        // The Vita's system partition, vs0: Vita3K counts its firmware installed when it isn't empty.
        "vita3k" => vita3k_fs(exe).into_iter().map(|fs| fs.join("vs0")).find(|d| d.is_dir()).or_else(|| vita3k_fs(exe).into_iter().next().map(|fs| fs.join("vs0"))),
        _ => None,
    }
}

fn has_bin(dir: &Path, size: u64) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|e| {
            e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("bin")) && e.metadata().is_ok_and(|m| m.is_file() && m.len() == size)
        })
    })
}

/// Whether what the emulator needs is in place (None: it needs nothing).
pub fn bios_ready(id: &str, exe: &Path) -> Option<bool> {
    let dir = bios_dir(id, exe)?;
    Some(match needs(id)? {
        Needs::Ps1Bios => has_bin(&dir, PS1_BIOS),
        Needs::Ps2Bios => has_bin(&dir, PS2_BIOS),
        Needs::Ps3Firmware | Needs::VitaFirmware => fs::read_dir(&dir).is_ok_and(|mut d| d.next().is_some()),
    })
}

/// Copies the player's BIOS files from a folder into the emulator's BIOS
/// folder, telling them apart by size. Returns how many were copied.
pub fn import_bios(id: &str, exe: &Path, from: &Path) -> Result<usize, String> {
    let (kind, dir) = (needs(id), bios_dir(id, exe));
    let (Some(kind), Some(dir)) = (kind, dir) else { return Err(tr!("Esse emulador não usa BIOS.").into()) };
    let wanted = match kind {
        Needs::Ps1Bios => PS1_BIOS,
        Needs::Ps2Bios => PS2_BIOS,
        Needs::Ps3Firmware => return Err(tr!("O firmware do PS3 é instalado pelo próprio RPCS3, a partir do arquivo PS3UPDAT.PUP.").into()),
        Needs::VitaFirmware => return Err(tr!("O firmware do PS Vita é instalado pelo próprio Vita3K, a partir do arquivo PSVUPDAT.PUP.").into()),
    };
    let entries = fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))?;
    let mut copied = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        let ext = path.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        // PCSX2 also keeps the BIOS's NVRAM and MEC files beside it.
        let companion = kind == Needs::Ps2Bios && matches!(ext.as_str(), "mec" | "nvm");
        if !meta.is_file() || !((ext == "bin" && meta.len() == wanted) || companion) {
            continue;
        }
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let name = entry.file_name();
        fs::copy(&path, dir.join(&name)).map_err(|e| tr!("Não foi possível copiar {0}: {1}", name.to_string_lossy(), e))?;
        if ext == "bin" {
            copied += 1;
        }
    }
    if copied == 0 {
        return Err(match kind {
            Needs::Ps1Bios => tr!("Nenhuma BIOS de PlayStation (arquivo .bin de 512 KB) nessa pasta."),
            _ => tr!("Nenhuma BIOS de PlayStation 2 (arquivo .bin de 4 MB) nessa pasta."),
        }
        .into());
    }
    Ok(copied)
}

/// Has RPCS3 install the player's PS3 firmware file, in its own window.
pub fn install_firmware(emulator: &Emulator, exe: &Path, pup: &Path) -> Result<(), String> {
    let mut command = std::process::Command::new(exe);
    command.arg(if emulator.id == "vita3k" { "--firmware" } else { "--installfw" }).arg(pup);
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    command.spawn().map(|_| ()).map_err(|e| tr!("Não foi possível abrir o {}: {}", emulator.name, e))
}

// ---------- RetroArch's own game folders ----------

/// The folders RetroArch knows games in: its file browser's start folder and
/// the folders of the games in its playlists.
pub fn retroarch_folders(exe: &Path) -> Vec<String> {
    let Some(dir) = exe.parent() else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    if let Ok(cfg) = fs::read_to_string(dir.join("retroarch.cfg")) {
        out.extend(
            cfg.lines()
                .filter_map(|l| l.split_once('='))
                .filter(|(k, _)| k.trim() == "rgui_browser_directory")
                .map(|(_, v)| v.trim().trim_matches('"').to_string())
                .filter(|v| !v.is_empty() && v != "default"),
        );
    }
    if let Ok(lists) = fs::read_dir(dir.join("playlists")) {
        for list in lists.flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lpl"))) {
            if let Ok(text) = fs::read_to_string(list.path()) {
                for folder in playlist_folders(&text) {
                    if !out.contains(&folder) {
                        out.push(folder);
                    }
                }
            }
        }
    }
    out
}

/// A RetroArch playlist (JSON): the folders its games are in. A game inside an
/// archive ("game.zip#game.sfc") counts as the archive.
fn playlist_folders(text: &str) -> Vec<String> {
    let Ok(v) = serde_json::from_str::<Value>(text) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for item in v.get("items").and_then(Value::as_array).into_iter().flatten() {
        let Some(path) = item.get("path").and_then(Value::as_str) else { continue };
        let path = path.split('#').next().unwrap_or(path);
        if let Some(parent) = Path::new(path).parent().map(|p| p.to_string_lossy().to_string()).filter(|p| !p.is_empty())
            && !out.contains(&parent) {
                out.push(parent);
            }
    }
    out
}

// ---------- installing ----------

/// The newest build's file: its address, name, and checksum when the host publishes one.
async fn latest_asset(http: &reqwest::Client, emulator: &Emulator) -> Result<crate::recomp::Asset, String> {
    match &emulator.source {
        Source::GitHub { repo, tag, asset } => {
            let path = match tag {
                Some(t) => format!("releases/tags/{t}"),
                None => "releases/latest".to_string(),
            };
            let request = http.get(format!("https://api.github.com/repos/{repo}/{path}")).header("Accept", "application/vnd.github+json").timeout(Duration::from_secs(20));
            let reply = crate::net::send(request).await.map_err(|_| tr!("Não foi possível falar com o GitHub.").to_string())?;
            if !reply.status().is_success() {
                return Err(tr!("O GitHub não respondeu como esperado ({}). Tente de novo em alguns minutos.", reply.status().as_u16()));
            }
            let release: Value = reply.json().await.map_err(|_| tr!("O GitHub respondeu algo inesperado.").to_string())?;
            pick_asset(&release, *asset).ok_or_else(|| tr!("A versão mais nova do {} não tem o arquivo para Windows.", emulator.name))
        }
        Source::Dolphin => {
            let request = http.get("https://api.github.com/repos/dolphin-emu/dolphin/tags?per_page=30").header("Accept", "application/vnd.github+json").timeout(Duration::from_secs(20));
            let reply = crate::net::send(request).await.map_err(|_| tr!("Não foi possível falar com o GitHub.").to_string())?;
            let tags: Value = reply.json().await.map_err(|_| tr!("O GitHub respondeu algo inesperado.").to_string())?;
            let names: Vec<String> = tags.as_array().into_iter().flatten().filter_map(|t| t.get("name").and_then(Value::as_str)).map(str::to_string).collect();
            let version = newest_dolphin(&names).ok_or(tr!("Não foi possível achar a versão mais nova do Dolphin."))?;
            Ok(crate::recomp::Asset {
                name: format!("dolphin-{version}-x64.7z"),
                size: 0,
                url: format!("https://dl.dolphin-emu.org/releases/{version}/dolphin-{version}-x64.7z"),
                sha256: None,
            })
        }
    }
}

/// The release's Windows file, with GitHub's own SHA-256 when it lists one.
fn pick_asset(release: &Value, wanted: fn(&str) -> bool) -> Option<crate::recomp::Asset> {
    let assets = release.get("assets")?.as_array()?;
    let a = assets.iter().find(|a| a.get("name").and_then(Value::as_str).is_some_and(wanted))?;
    let url = a.get("browser_download_url")?.as_str()?.to_string();
    if !url.starts_with("https://github.com/") {
        return None;
    }
    let sha256 = a.get("digest").and_then(Value::as_str).and_then(|d| d.strip_prefix("sha256:")).map(str::to_string);
    Some(crate::recomp::Asset { name: a.get("name")?.as_str()?.to_string(), size: a.get("size").and_then(Value::as_u64).unwrap_or(0), url, sha256 })
}

/// Dolphin's release tags are years and months ("2609"), with a letter for a fix ("2609a").
fn newest_dolphin(tags: &[String]) -> Option<String> {
    tags.iter()
        .filter(|t| {
            let digits = t.trim_end_matches(|c: char| c.is_ascii_lowercase());
            digits.len() == 4 && digits.chars().all(|c| c.is_ascii_digit()) && t.len() <= 5
        })
        .max_by_key(|t| (t[..4].parse::<u32>().unwrap_or(0), t[4..].to_string()))
        .cloned()
}

/// What belongs to the player in each emulator's folder (next to its program):
/// saves, memory cards, save states, BIOS and firmware the player brought,
/// settings. Kept when the emulator is reinstalled or removed.
pub fn player_files(id: &str) -> &'static [&'static str] {
    match id {
        "duckstation" => &["portable.txt", "memcards", "savestates", "bios", "settings.ini", "inputprofiles", "gamesettings", "cheats", "covers", "screenshots"],
        "pcsx2" => &["portable.txt", "portable.ini", "memcards", "sstates", "bios", "inis", "gamesettings", "inputprofiles", "cheats", "patches", "covers", "snaps", "textures"],
        "dolphin" => &["portable.txt", "User"],
        "ppsspp" => &["memstick", "installed.txt"],
        "rpcs3" => &["dev_hdd0", "dev_hdd1", "dev_flash", "dev_flash2", "dev_flash3", "dev_usb000", "config", "GuiConfigs", "savestates", "patches", "captures"],
        "cemu" => &["portable", "mlc01", "settings.xml", "gameProfiles", "graphicPacks", "controllerProfiles", "keys.txt", "otp.bin", "seeprom.bin"],
        "xenia" => &["portable.txt", "content", "xenia-canary.config.toml", "xenia.config.toml"],
        "xemu" => &["xemu.toml", "*.qcow2", "*.bin"],
        "mgba" => &["portable.ini", "config.ini", "qt.ini", "nointro.dat", "saves", "states", "screenshots", "cheats", "*.bin"],
        "melonds" => &["melonDS.toml", "melonDS.ini", "portable", "saves", "states", "*.bin"],
        "azahar" => &["user"],
        "flycast" => &["emu.cfg", "data", "mappings"],
        "rmg" => &["portable.txt", "Config", "Save", "Screenshots", "Data", "Cache"],
        "snes9x" => &["snes9x.conf", "Saves", "Cheats", "Screenshots", "SPCs", "BIOS", "Movies"],
        "mesen" => &["settings.json", "Saves", "SaveStates", "Screenshots", "Firmware", "Movies", "HdPacks", "Debugger"],
        "ares" => &["settings.bml", "Saves", "Firmware"],
        "gopher64" => &["portable.txt", "portable_data"],
        "shadps4" => &["user"],
        "vita3k" => &["portable", "config.yml"],
        "mame" => &["mame.ini", "plugin.ini", "ini", "cfg", "nvram", "sta", "memcard", "hi", "hiscore", "diff", "inp", "snap", "roms"],
        _ => &[],
    }
}

/// Where the player's files of a removed emulator wait, to come back if it's installed again.
pub fn kept_dir(data: &Path, id: &str) -> PathBuf {
    data.join("emulators").join(format!(".{id}-kept"))
}

/// The folder with the emulator's program inside a copy (or the copy itself).
fn program_dir(dir: &Path, emulator: &Emulator) -> PathBuf {
    program_in(dir, emulator.exe, 2).and_then(|p| p.parent().map(Path::to_path_buf)).unwrap_or_else(|| dir.to_path_buf())
}

/// Removes an emulator Cerberus installed, keeping the player's files aside
/// (`kept_dir`): they come back if it's installed again.
pub fn remove_keeping(data: &Path, emulator: &Emulator) -> Result<(), String> {
    let dir = managed_dir(data, emulator.id);
    if !dir.is_dir() {
        return Ok(());
    }
    let base = program_dir(&dir, emulator);
    let kept = kept_dir(data, emulator.id);
    let names = crate::emulation::kept_names(&base, player_files(emulator.id));
    fs::create_dir_all(&kept).map_err(|e| tr!("Não foi possível remover o {}: {}", emulator.name, e))?;
    for name in &names {
        let to = kept.join(name);
        if to.is_dir() {
            let _ = fs::remove_dir_all(&to);
        } else if to.exists() {
            let _ = fs::remove_file(&to);
        }
        fs::rename(base.join(name), &to).map_err(|_| tr!("Feche o {} antes de remover: ele está aberto ou com arquivos em uso.", emulator.name))?;
    }
    fs::remove_dir_all(&dir).map_err(|e| tr!("Não foi possível remover o {}: {}", emulator.name, e))
}

/// Brings back the files a removed emulator left aside, into a fresh copy.
fn restore_kept(data: &Path, emulator: &Emulator, base: &Path) {
    let kept = kept_dir(data, emulator.id);
    if !kept.is_dir() {
        return;
    }
    for name in crate::emulation::kept_names(&kept, player_files(emulator.id)) {
        let to = base.join(&name);
        if to.is_dir() {
            let _ = fs::remove_dir_all(&to);
        } else if to.exists() {
            let _ = fs::remove_file(&to);
        }
        let _ = fs::rename(kept.join(&name), &to);
    }
    let _ = fs::remove_dir(&kept);
}

/// Where a self-extracting 7-Zip program keeps its archive: the signature
/// whose start header checks out (the unpacker before it names the signature too).
fn seven_zip_inside(bytes: &[u8]) -> Option<usize> {
    const SIGNATURE: &[u8] = b"7z\xBC\xAF\x27\x1C";
    let mut from = 0;
    while let Some(found) = bytes.get(from..)?.windows(SIGNATURE.len()).position(|w| w == SIGNATURE) {
        let at = from + found;
        // 6 bytes of signature, 2 of version, the start header's CRC, and the 20 bytes it covers.
        if let (Some(crc), Some(header)) = (bytes.get(at + 8..at + 12), bytes.get(at + 12..at + 32))
            && u32::from_le_bytes(crc.try_into().ok()?) == crc32fast::hash(header) {
                return Some(at);
            }
        from = at + 1;
    }
    None
}

/// A release that is a program: a self-extracting 7-Zip (MAME's) is unpacked,
/// any other is the emulator itself, kept under its usual name.
fn unpack_program(file: &Path, to: &Path, name: &str) -> Result<(), String> {
    let bytes = fs::read(file).map_err(|e| e.to_string())?;
    if let Some(at) = seven_zip_inside(&bytes) {
        let inner = file.with_extension("7z");
        fs::write(&inner, &bytes[at..]).map_err(|e| e.to_string())?;
        drop(bytes);
        let done = crate::recomp::extract_7z(&inner, to);
        let _ = fs::remove_file(&inner);
        return done;
    }
    fs::create_dir_all(to).map_err(|e| e.to_string())?;
    fs::copy(file, to.join(name)).map(|_| ()).map_err(|e| e.to_string())
}

/// Downloads and unpacks an emulator into Cerberus's folder; returns its program.
pub async fn install(http: &reqwest::Client, data: &Path, emulator: &Emulator, report: impl Fn(u64, u64) + Send) -> Result<PathBuf, String> {
    let asset = latest_asset(http, emulator).await?;
    let downloads = data.join("downloads");
    let archive = crate::recomp::download_file(http, &asset, &downloads, &crate::recomp::Halt::default(), report).await?;
    let staging = data.join("emulators").join(format!(".{}-new", emulator.id));
    let _ = fs::remove_dir_all(&staging);
    let kind = asset.name.to_ascii_lowercase();
    let unpacked = tokio::task::spawn_blocking({
        let (archive, staging, name) = (archive.clone(), staging.clone(), emulator.exe[0]);
        move || {
            if kind.ends_with(".exe") {
                unpack_program(&archive, &staging, name)
            } else if kind.ends_with(".7z") {
                crate::recomp::extract_7z(&archive, &staging)
            } else {
                crate::recomp::extract_zip(&archive, &staging)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&archive);
    unpacked?;
    if program_in(&staging, emulator.exe, 2).is_none() {
        let _ = fs::remove_dir_all(&staging);
        return Err(tr!("O pacote do {} veio diferente do esperado.", emulator.name));
    }
    let target = managed_dir(data, emulator.id);
    // A copy already there keeps the player's files (saves, BIOS, settings);
    // one removed before gets back what it left aside.
    let base = |dir: &Path| program_dir(dir, emulator);
    if let Err(e) = crate::emulation::swap_keeping(&target, &staging, player_files(emulator.id), &base, emulator.name) {
        let _ = fs::remove_dir_all(&staging);
        return Err(e);
    }
    restore_kept(data, emulator, &program_dir(&target, emulator));
    // Portable mode keeps the emulator's settings and saves in its own folder.
    if let Some(dir) = program_in(&target, emulator.exe, 2).and_then(|p| p.parent().map(Path::to_path_buf)) {
        match emulator.id {
            "gopher64" => {
                let _ = fs::write(dir.join("portable.txt"), "");
            }
            "shadps4" => {
                let _ = fs::create_dir_all(dir.join("user"));
            }
            "vita3k" => {
                let _ = fs::create_dir_all(dir.join("portable"));
            }
            "duckstation" | "pcsx2" | "dolphin" => {
                let _ = fs::write(dir.join("portable.txt"), "");
            }
            // mGBA: a portable.ini beside it, and its saves in folders of its own
            // (not beside each game), so they can be backed up.
            "mgba" => {
                if !dir.join("portable.ini").exists() {
                    let _ = fs::write(dir.join("portable.ini"), "");
                }
                if !dir.join("config.ini").exists() {
                    let (saves, states) = (dir.join("saves"), dir.join("states"));
                    let _ = fs::create_dir_all(&saves);
                    let _ = fs::create_dir_all(&states);
                    let _ = fs::write(dir.join("config.ini"), format!("[ports.qt]\nsavegamePath={}\nsavestatePath={}\n", saves.display(), states.display()));
                }
            }
            "azahar" => {
                let _ = fs::create_dir_all(dir.join("user"));
            }
            // melonDS and ares keep saves beside each game: folders of their own instead, to back up.
            "melonds" => crate::emulator_saves::set_up_melonds(&dir),
            "ares" => crate::emulator_saves::set_up_ares(&dir),
            _ => {}
        }
    }
    program_in(&target, emulator.exe, 2).ok_or_else(|| tr!("O pacote do {} veio diferente do esperado.", emulator.name))
}

/// What Configurações shows for each emulator.
pub fn status(data: &Path, picked: &BTreeMap<String, PathBuf>) -> Vec<StandaloneView> {
    ALL.iter()
        .map(|e| {
            let found = locate(data, picked.get(e.id).map(PathBuf::as_path), e);
            StandaloneView {
                id: e.id.to_string(),
                name: e.name.to_string(),
                consoles: e.consoles.iter().map(|c| c.to_string()).collect(),
                exe: found.as_ref().map(|(p, _)| p.display().to_string()),
                managed: found.as_ref().is_some_and(|(_, m)| *m),
                bios: found.as_ref().and_then(|(p, _)| bios_ready(e.id, p)),
                firmware: needs(e.id).is_some_and(Needs::is_firmware),
            }
        })
        .collect()
}

/// Opens a game in a standalone emulator.
pub fn launch(exe: &Path, emulator: &Emulator, rom: &Path, extra: &[String]) -> Result<std::process::Child, String> {
    let mut command = std::process::Command::new(exe);
    // The session's own settings first, then what opens the game.
    command.args(extra).args((emulator.args)(rom));
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    command.spawn().map_err(|e| tr!("Não foi possível abrir o {}: {}", emulator.name, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removing_and_reinstalling_keeps_the_players_files() {
        let data = tempfile::tempdir().unwrap();
        let duck = find("duckstation").unwrap();
        // An installed copy, its program one folder down, with a memory card and a BIOS.
        let inner = managed_dir(data.path(), "duckstation").join("duckstation");
        fs::create_dir_all(inner.join("memcards")).unwrap();
        fs::create_dir_all(inner.join("bios")).unwrap();
        fs::write(inner.join(duck.exe[0]), b"old").unwrap();
        fs::write(inner.join("memcards/shared_card_1.mcd"), b"mine").unwrap();
        fs::write(inner.join("bios/scph5501.bin"), b"bios").unwrap();

        remove_keeping(data.path(), duck).unwrap();
        assert!(!managed_dir(data.path(), "duckstation").exists());
        assert_eq!(fs::read(kept_dir(data.path(), "duckstation").join("memcards/shared_card_1.mcd")).unwrap(), b"mine");

        // A fresh copy (as `install` unpacks it) gets them back.
        let fresh = data.path().join("emulators").join(".duckstation-new").join("duckstation");
        fs::create_dir_all(&fresh).unwrap();
        fs::write(fresh.join(duck.exe[0]), b"new").unwrap();
        let staging = data.path().join("emulators").join(".duckstation-new");
        let target = managed_dir(data.path(), "duckstation");
        crate::emulation::swap_keeping(&target, &staging, player_files("duckstation"), &|d: &Path| program_dir(d, duck), duck.name).unwrap();
        restore_kept(data.path(), duck, &program_dir(&target, duck));
        let now = target.join("duckstation");
        assert_eq!(fs::read(now.join(duck.exe[0])).unwrap(), b"new");
        assert_eq!(fs::read(now.join("memcards/shared_card_1.mcd")).unwrap(), b"mine");
        assert_eq!(fs::read(now.join("bios/scph5501.bin")).unwrap(), b"bios");
        assert!(!kept_dir(data.path(), "duckstation").exists());
    }

    #[test]
    fn a_reinstall_over_a_copy_keeps_each_emulators_saves() {
        for (id, item) in [("pcsx2", "memcards"), ("dolphin", "User"), ("ppsspp", "memstick"), ("rpcs3", "dev_hdd0"), ("xenia", "content")] {
            let data = tempfile::tempdir().unwrap();
            let emu = find(id).unwrap();
            let target = managed_dir(data.path(), id);
            fs::create_dir_all(target.join(item)).unwrap();
            fs::write(target.join(emu.exe[0]), b"old").unwrap();
            fs::write(target.join(item).join("save.bin"), b"mine").unwrap();
            let staging = data.path().join("new");
            fs::create_dir_all(&staging).unwrap();
            fs::write(staging.join(emu.exe[0]), b"new").unwrap();
            crate::emulation::swap_keeping(&target, &staging, player_files(id), &|d: &Path| program_dir(d, emu), emu.name).unwrap();
            assert_eq!(fs::read(target.join(item).join("save.bin")).unwrap(), b"mine", "{id}");
            assert_eq!(fs::read(target.join(emu.exe[0])).unwrap(), b"new", "{id}");
        }
    }

    #[test]
    fn each_console_has_its_emulator_and_names_are_unique() {
        for console in ["ps1", "ps2", "ps3", "psp", "gc", "wii", "wiiu"] {
            assert!(for_console(console).next().is_some(), "{console}");
        }
        let mut ids: Vec<&str> = ALL.iter().map(|e| e.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), ALL.len());
    }

    #[test]
    fn the_right_windows_file_is_picked_from_each_release() {
        let pick = |id: &str, name: &str| match &find(id).unwrap().source {
            Source::GitHub { asset, .. } => asset(name),
            Source::Dolphin => false,
        };
        assert!(pick("duckstation", "duckstation-windows-x64-release.zip"));
        assert!(!pick("duckstation", "duckstation-windows-x64-release-symbols.7z") && !pick("duckstation", "duckstation-windows-arm64-release.zip"));
        assert!(pick("pcsx2", "pcsx2-v2.8.2-windows-x64-Qt.7z") && !pick("pcsx2", "pcsx2-v2.8.2-windows-x64-Qt-symbols.7z"));
        assert!(pick("rpcs3", "rpcs3-v0.0.43-20654-8bb970d0_win64_msvc.7z") && !pick("rpcs3", "rpcs3-v0.0.43-20654-8bb970d0_win64_msvc.7z.sha256"));
        assert!(pick("ppsspp", "PPSSPP-v1.20.4-Windows-x64.zip") && !pick("ppsspp", "PPSSPP-v1.20.4-Windows-ARM64.zip"));
        assert!(pick("cemu", "cemu-2.6-windows-x64.zip") && !pick("cemu", "cemu-2.6-ubuntu-22.04-x64.zip"));
        assert!(pick("mgba", "mGBA-0.10.5-win64.7z") && !pick("mgba", "mGBA-0.10.5-win64-installer.exe") && !pick("mgba", "mGBA-0.10.5-win32.7z"));
        assert!(pick("melonds", "melonDS-1.1-windows-x86_64.zip") && !pick("melonds", "melonDS-1.1-windows-aarch64.zip"));
        assert!(pick("azahar", "azahar-windows-msvc-2127.1.zip") && !pick("azahar", "azahar-libretro-windows-x86_64-2127.1.zip") && !pick("azahar", "azahar-windows-msvc-2127.1-installer.exe"));
        assert!(pick("flycast", "flycast-win64-2.7.zip") && !pick("flycast", "flycast-x86_64-2.7.AppImage"));
        assert!(pick("rmg", "RMG-Portable-Windows64-v0.9.1.zip") && !pick("rmg", "RMG-Setup-Windows64-v0.9.1.exe"));
        assert!(pick("snes9x", "snes9x-1.63-win32-x64.zip") && !pick("snes9x", "snes9x-1.63-libretro-x64.zip") && !pick("snes9x", "snes9x-1.63-win32.zip"));
        assert!(pick("mesen", "Mesen_2.1.1_Windows.zip") && !pick("mesen", "Mesen_2.1.1_Linux_x64.zip"));
        assert!(pick("gopher64", "gopher64-windows-x86_64.exe") && !pick("gopher64", "gopher64-windows-aarch64.exe"));
        assert!(pick("shadps4", "shadps4-win64-sdl-0.21.0.zip") && !pick("shadps4", "shadps4-linux-sdl-0.21.0.zip"));
        assert!(pick("vita3k", "windows-latest.zip") && !pick("vita3k", "windows-arm64-latest.zip"));
        assert!(pick("mame", "mame0289b_x64.exe") && !pick("mame", "mame0289b_arm64.exe") && !pick("mame", "mame0289s.exe"));
        assert!(pick("ares", "ares-windows-x64.zip") && !pick("ares", "ares-windows-x64-PDBs.zip") && !pick("ares", "ares-windows-clang-cl-arm64.zip"));
        let release = serde_json::json!({ "assets": [
            { "name": "cemu-2.6-ubuntu-22.04-x64.zip", "browser_download_url": "https://github.com/x/ubuntu.zip", "size": 1 },
            { "name": "cemu-2.6-windows-x64.zip", "browser_download_url": "https://github.com/cemu-project/Cemu/releases/download/v2.6/cemu-2.6-windows-x64.zip", "size": 9, "digest": "sha256:abc" }
        ] });
        let a = pick_asset(&release, |n| n.starts_with("cemu-") && n.ends_with("-windows-x64.zip")).unwrap();
        assert_eq!((a.size, a.sha256.as_deref()), (9, Some("abc")));
        let elsewhere = serde_json::json!({ "assets": [{ "name": "cemu-2.6-windows-x64.zip", "browser_download_url": "https://evil.example/c.zip" }] });
        assert!(pick_asset(&elsewhere, |_| true).is_none(), "only GitHub's own download links");
    }

    #[test]
    fn dolphins_newest_release_tag_wins() {
        let tags: Vec<String> = ["nJoy", "2606a", "2609", "2609b", "2603", "5.0", "2609a"].iter().map(|s| s.to_string()).collect();
        assert_eq!(newest_dolphin(&tags).as_deref(), Some("2609b"));
    }

    #[test]
    fn game_folders_are_read_from_each_emulators_settings() {
        let ini = "[Main]\nRecursivePaths = C:\\No\n[GameList]\nRecursivePaths = D:\\PS1\nRecursivePaths = E:\\More\nPaths = F:\\Flat\n[Other]\nPaths = G:\\No\n";
        assert_eq!(folders_in("duckstation", ini), ["D:\\PS1", "E:\\More", "F:\\Flat"]);
        let dolphin = "[General]\nISOPaths = 2\nISOPath0 = D:/GC\nISOPath1 = D:/Wii\n";
        assert_eq!(folders_in("dolphin", dolphin), ["D:/GC", "D:/Wii"]);
        assert_eq!(folders_in("ppsspp", "[General]\nCurrentDirectory = \"D:/PSP/\"\n"), ["D:/PSP/"]);
        let cemu = "<content><GamePaths><Entry>D:\\WiiU</Entry><Entry>E:\\A &amp; B</Entry></GamePaths><Entry>X</Entry></content>";
        assert_eq!(folders_in("cemu", cemu), ["D:\\WiiU", "E:\\A & B"]);
        assert_eq!(folders_in("rpcs3", "BLUS30443: D:/PS3/Demon/\nNPUB31154: \"D:/PS3/Other/\"\n"), ["D:/PS3/Demon/", "D:/PS3/Other/"]);
    }

    /// Against the real sites (reads only, downloads nothing): each emulator's newest Windows file is found.
    /// `cargo test -p cerberus-launcher real_emulator_sources -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_emulator_sources() {
        let http = reqwest::Client::builder().user_agent("CerberusLauncher").build().unwrap();
        for e in ALL {
            let asset = tauri::async_runtime::block_on(latest_asset(&http, e)).unwrap_or_else(|err| panic!("{}: {err}", e.id));
            let head = tauri::async_runtime::block_on(http.head(&asset.url).send()).unwrap();
            assert!(head.status().is_success() || head.status().is_redirection(), "{}: {} answered {}", e.id, asset.url, head.status());
            println!("{:<12} {} ({} MB, sha256: {})", e.id, asset.name, asset.size / 1_000_000, asset.sha256.is_some());
        }
    }

    /// Downloads and unpacks the emulators named in CERBERUS_INSTALL (ids, by
    /// commas) into a temporary folder, as Install does:
    /// `CERBERUS_INSTALL=mgba,flycast cargo test -p cerberus-launcher real_emulator_install -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_emulator_install() {
        let http = reqwest::Client::builder().user_agent("CerberusLauncher").build().unwrap();
        let temp = tempfile::tempdir().unwrap();
        // CERBERUS_INSTALL_DIR keeps the installs, to open them afterwards.
        let kept = std::env::var_os("CERBERUS_INSTALL_DIR").map(std::path::PathBuf::from);
        let data = kept.as_deref().unwrap_or(temp.path());
        for id in std::env::var("CERBERUS_INSTALL").unwrap_or_default().split(',').filter(|s| !s.is_empty()) {
            let e = find(id).unwrap_or_else(|| panic!("{id}: no such emulator"));
            let exe = tauri::async_runtime::block_on(install(&http, data, e, |_, _| {})).unwrap_or_else(|err| panic!("{id}: {err}"));
            println!("{id:<12} {}", exe.display());
            assert!(exe.is_file());
        }
    }

    #[test]
    fn a_self_extracting_7zip_is_found_past_its_unpacker() {
        // The unpacker names the signature too; only the archive's header checks out.
        let header = [0u8; 20];
        let mut archive = b"7z\xBC\xAF\x27\x1C\x00\x04".to_vec();
        archive.extend_from_slice(&crc32fast::hash(&header).to_le_bytes());
        archive.extend_from_slice(&header);
        let program = [b"MZ stub ".as_slice(), b"7z\xBC\xAF\x27\x1C", b" more code ", &archive].concat();
        assert_eq!(seven_zip_inside(&program), Some(program.len() - archive.len()));
        assert_eq!(seven_zip_inside(b"MZ plain program, 7z\xBC\xAF\x27\x1C no archive"), None);
    }

    #[test]
    fn game_folders_of_the_newer_emulators() {
        assert_eq!(folders_in("flycast", "[config]\nDreamcast.ContentPath = D:/DC;E:/More DC\n"), ["D:/DC", "E:/More DC"]);
        let qt = "[UI]\nPaths\\gamedirs\\size=3\nPaths\\gamedirs\\1\\path=INSTALLED\nPaths\\gamedirs\\2\\path=SYSTEM\nPaths\\gamedirs\\3\\path=D:/3DS\nPaths\\gamedirs\\3\\deep_scan=false\n";
        assert_eq!(folders_in("azahar", qt), ["D:/3DS"]);
        assert_eq!(folders_in("rmg", "[Rosalie's Mupen GUI RomBrowser]\nDirectory = \"D:/N64\"\n"), ["D:/N64"]);
        let json = r#"{"General": {"install_dirs": [{"path": "D:/PS4", "enabled": true}, {"path": "E:/Old", "enabled": false}]}}"#;
        assert_eq!(folders_in("shadps4", json), ["D:/PS4"]);
    }

    #[test]
    fn custom_arguments_put_the_game_where_asked() {
        let rom = Path::new(r"D:\My Games\Sonic.md");
        assert_eq!(custom_args(r#""{rom}""#, rom), vec![r"D:\My Games\Sonic.md"]);
        assert_eq!(custom_args(r#"-f --load "{rom}" -x"#, rom), vec!["-f", "--load", r"D:\My Games\Sonic.md", "-x"]);
        assert_eq!(custom_args("--rom={rom}", rom), vec![r"--rom=D:\My Games\Sonic.md"]);
        assert_eq!(custom_args("  -fullscreen  ", rom), vec!["-fullscreen", r"D:\My Games\Sonic.md"]);
        assert_eq!(custom_args("", rom), vec![r"D:\My Games\Sonic.md"]);
        assert_eq!(custom_args(r#"-title "" {rom}"#, rom), vec!["-title", "", r"D:\My Games\Sonic.md"]);
    }

    #[test]
    fn vita_and_arcade_games_open_by_their_id_and_set() {
        let vita = Path::new("C:/Vita3K/portable/fs/ux0/app/PCSE00000/eboot.bin");
        assert_eq!(vita3k_args(vita), vec!["-F", "-r", "PCSE00000"]);
        let set = Path::new("D:/Arcade/sf2.zip");
        let args = mame_args(set);
        assert_eq!(args[0], "-rompath");
        assert!(args[1].starts_with("D:") && args[1].ends_with(";roms"));
        assert_eq!(args.last().unwrap(), "sf2");
    }

    #[test]
    fn bios_goes_where_each_emulator_looks_and_by_size() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("emu").join("pcsx2-qt.exe");
        fs::create_dir_all(exe.parent().unwrap()).unwrap();
        fs::write(&exe, b"MZ").unwrap();
        fs::write(exe.parent().unwrap().join("portable.txt"), b"").unwrap();
        assert_eq!(bios_dir("pcsx2", &exe).unwrap(), dir.path().join("emu").join("bios"));
        assert_eq!(bios_ready("pcsx2", &exe), Some(false));
        assert_eq!(bios_ready("ppsspp", &exe), None, "PPSSPP needs no BIOS");
        let mine = dir.path().join("mine");
        fs::create_dir_all(&mine).unwrap();
        fs::write(mine.join("scph39001.bin"), vec![0u8; PS2_BIOS as usize]).unwrap();
        fs::write(mine.join("scph39001.nvm"), b"n").unwrap();
        fs::write(mine.join("scph1001.bin"), vec![0u8; PS1_BIOS as usize]).unwrap();
        fs::write(mine.join("notes.txt"), b"x").unwrap();
        assert_eq!(import_bios("pcsx2", &exe, &mine).unwrap(), 1);
        assert_eq!(bios_ready("pcsx2", &exe), Some(true));
        let bios = dir.path().join("emu").join("bios");
        assert!(bios.join("scph39001.nvm").is_file() && !bios.join("scph1001.bin").exists() && !bios.join("notes.txt").exists());
        let empty = dir.path().join("empty");
        fs::create_dir_all(&empty).unwrap();
        assert!(import_bios("pcsx2", &exe, &empty).is_err());
    }

    #[test]
    fn retroarch_playlists_give_their_games_folders() {
        let lpl = r#"{"version":"1.5","items":[{"path":"D:\\ROMS\\SNES\\Zelda.sfc"},{"path":"D:\\ROMS\\SNES\\Mario.zip#Mario.sfc"},{"path":"E:\\GBA\\Golden Sun.gba"}]}"#;
        assert_eq!(playlist_folders(lpl), [r"D:\ROMS\SNES", r"E:\GBA"]);
        assert!(playlist_folders("not json").is_empty());
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("retroarch.exe");
        fs::write(dir.path().join("retroarch.cfg"), "video_fullscreen = \"true\"\nrgui_browser_directory = \"D:\\ROMS\"\n").unwrap();
        fs::create_dir_all(dir.path().join("playlists")).unwrap();
        fs::write(dir.path().join("playlists").join("Nintendo - SNES.lpl"), lpl).unwrap();
        assert_eq!(retroarch_folders(&exe), [r"D:\ROMS", r"D:\ROMS\SNES", r"E:\GBA"]);
    }

    #[test]
    fn games_open_straight_away_in_each_emulator() {
        let rom = Path::new(r"D:\ROMs\game.iso");
        // Vita3K and MAME open a game by its id or set's name instead (tested above).
        for e in ALL.iter().filter(|e| !matches!(e.id, "vita3k" | "mame")) {
            let args = (e.args)(rom);
            assert_eq!(args.last().map(String::as_str), Some(r"D:\ROMs\game.iso"), "{}", e.id);
        }
    }
}

#[cfg(all(test, windows))]
mod documents_tests {
    #[test]
    fn documents_is_where_windows_keeps_it() {
        let dir = super::documents().expect("Windows names a Documents folder");
        assert!(dir.is_dir(), "{}", dir.display());
    }
}

