//! The classics' saves: each emulator keeps them in its own folders (memory
//! cards, save states), shared by all its games. Cerberus copies those folders
//! after each classic closes, with the same backups the recomps get (the ten
//! newest kept), and can put one back.

use cerberus_shared::{tr, Backup};
use std::path::{Path, PathBuf};

use crate::recomp::saves;

/// Where an emulator keeps its saves on this PC: a root, and the folders in it.
#[derive(Debug, PartialEq)]
pub struct Places {
    pub root: PathBuf,
    pub folders: Vec<String>,
}

fn portable(exe: &Path) -> bool {
    exe.parent().is_some_and(|d| d.join("portable.txt").is_file() || d.join("portable.ini").is_file())
}

/// The first of these folders that exists, else the first.
fn existing_or_first(options: Vec<PathBuf>) -> Option<PathBuf> {
    options.iter().find(|p| p.is_dir()).cloned().or_else(|| options.into_iter().next())
}

/// The emulator's user folder: beside it when portable, else where it keeps
/// its data on Windows (Documents, possibly inside OneDrive, or AppData).
fn user_dir(id: &str, exe: &Path) -> Option<PathBuf> {
    let beside = exe.parent()?.to_path_buf();
    let documents = crate::standalone::documents();
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    match id {
        "duckstation" if portable(exe) => Some(beside),
        "duckstation" => existing_or_first([documents.map(|d| d.join("DuckStation")), env("LOCALAPPDATA").map(|d| d.join("DuckStation"))].into_iter().flatten().collect()),
        "pcsx2" if portable(exe) => Some(beside),
        "pcsx2" => documents.map(|d| d.join("PCSX2")),
        "dolphin" if beside.join("portable.txt").is_file() => Some(beside.join("User")),
        "dolphin" => existing_or_first([documents.map(|d| d.join("Dolphin Emulator")), env("APPDATA").map(|d| d.join("Dolphin Emulator"))].into_iter().flatten().collect()),
        "ppsspp" if beside.join("memstick").is_dir() => Some(beside.join("memstick").join("PSP")),
        "ppsspp" => documents.map(|d| d.join("PPSSPP").join("PSP")),
        // RMG and gopher64 keep things beside them only when portable (as installed here).
        "rmg" if beside.join("portable.txt").is_file() || beside.join("Config").join("mupen64plus.cfg").is_file() => Some(beside),
        "gopher64" if beside.join("portable.txt").is_file() => Some(beside.join("portable_data").join("data")),
        // Snes9x and Flycast: always beside the program; MAME: in its folder, where it's opened.
        "snes9x" | "flycast" | "mame" => Some(beside),
        "mesen" if beside.join("settings.json").is_file() => Some(beside),
        "mesen" => documents.map(|d| d.join("Mesen2")),
        // shadPS4 runs in its own folder: a "user" folder there, else AppData.
        "shadps4" if beside.join("user").is_dir() => Some(beside.join("user")),
        "shadps4" => env("APPDATA").map(|d| d.join("shadPS4")),
        _ => None,
    }
}

/// Where this emulator's saves are. RetroArch's come from its own settings.
pub fn places(id: &str, exe: &Path) -> Option<Places> {
    if id == "retroarch" {
        let saves = crate::emulation::retroarch_dir(exe, "savefile_directory", "saves");
        let states = crate::emulation::retroarch_dir(exe, "savestate_directory", "states");
        let root = saves.parent()?.to_path_buf();
        let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
        let mut folders = vec![name(&saves)?];
        // Save states too, when they sit beside the saves (the usual setup).
        if states.parent() == Some(root.as_path()) {
            folders.extend(name(&states));
        }
        return Some(Places { root, folders });
    }
    match id {
        "rpcs3" => return rpcs3(exe),
        "cemu" => return cemu(exe),
        "xenia" => return xenia(exe),
        "azahar" => return azahar(exe),
        "vita3k" => return vita3k(exe),
        "mgba" => return mgba(exe),
        "melonds" => return melonds(exe),
        "ares" => return ares(exe),
        _ => {}
    }
    let folders: &[&str] = match id {
        "duckstation" => &["memcards", "savestates"],
        "pcsx2" => &["memcards", "sstates"],
        // The Wii's game saves (discs and channels), not its system memory.
        "dolphin" => &["GC", "StateSaves", "Wii/title/00010000", "Wii/title/00010004"],
        "ppsspp" => &["SAVEDATA", "PPSSPP_STATE"],
        "rmg" => &["Save"],
        "snes9x" => &["Saves"],
        "mesen" => &["Saves", "SaveStates"],
        "gopher64" => &["saves", "states"],
        // The first user's saves; never the system or the games.
        "shadps4" => &["home/1000/savedata"],
        // Battery memory, states, settings per game and high scores.
        "mame" => &["nvram", "sta", "cfg", "hiscore", "hi"],
        // Memory cards and states, beside the BIOS (dc_boot.bin) and the console's
        // own memory (dc_nvmem.bin), which stay out.
        "flycast" => &["data/*vmu_save*.bin", "data/*.state"],
        _ => return None,
    };
    Some(Places { root: user_dir(id, exe)?, folders: folders.iter().map(|f| f.to_string()).collect() })
}

/// The value after `key` on its line of a YAML or TOML settings file, unquoted.
fn setting(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| l.trim().strip_prefix(key)).map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string()).filter(|v| !v.is_empty())
}

/// RPCS3 keeps everything beside it. Its game saves are the first user's
/// `savedata` (never `dev_flash`, the console's firmware), and its save states;
/// `config/vfs.yml` can put `dev_hdd0` elsewhere, and then only the saves there are copied.
fn rpcs3(exe: &Path) -> Option<Places> {
    let beside = exe.parent()?.to_path_buf();
    let vfs = std::fs::read_to_string(beside.join("config").join("vfs.yml")).unwrap_or_default();
    let hdd = setting(&vfs, "/dev_hdd0/:").map(|v| v.replace("$(EmulatorDir)", &format!("{}/", beside.to_string_lossy())));
    let savedata = "home/00000001/savedata";
    match hdd.map(PathBuf::from) {
        Some(hdd) if hdd.parent().map(|p| p.components().eq(beside.components())) != Some(true) || hdd.file_name().is_none_or(|n| n != "dev_hdd0") => {
            Some(Places { root: hdd, folders: vec![savedata.into()] })
        }
        _ => Some(Places { root: beside, folders: vec![format!("dev_hdd0/{savedata}"), "savestates".into()] }),
    }
}

/// Cemu's Wii U storage (`mlc01`): beside it in a `portable` folder (or beside
/// it, older versions), else in AppData; `settings.xml` can name another. The
/// saves are its `usr/save`, never the system titles or the keys.
fn cemu(exe: &Path) -> Option<Places> {
    let beside = exe.parent()?.to_path_buf();
    let base = if beside.join("portable").is_dir() {
        beside.join("portable")
    } else if beside.join("settings.xml").is_file() || beside.join("mlc01").is_dir() {
        beside
    } else {
        std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Cemu"))?
    };
    let xml = std::fs::read_to_string(base.join("settings.xml")).unwrap_or_default();
    let named = xml.split_once("<mlc_path>").and_then(|(_, rest)| rest.split_once("</mlc_path>")).map(|(v, _)| v.trim().replace("&amp;", "&")).filter(|v| !v.is_empty());
    Some(Places { root: named.map(PathBuf::from).unwrap_or_else(|| base.join("mlc01")), folders: vec!["usr/save".into()] })
}

/// Xenia keeps a game's saves in `content/<profile>/<title>/00000001`, beside
/// it unless its settings name another `content_root`. A title's updates
/// (`000B0000`) and DLC (`00000002`) sit next to them and are left out.
fn xenia(exe: &Path) -> Option<Places> {
    let beside = exe.parent()?.to_path_buf();
    let config = ["xenia-canary.config.toml", "xenia.config.toml"].iter().find_map(|f| std::fs::read_to_string(beside.join(f)).ok()).unwrap_or_default();
    let root = setting(&config, "content_root =").map(PathBuf::from).map(|p| if p.is_relative() { beside.join(p) } else { p }).unwrap_or_else(|| beside.join("content"));
    let dirs = |dir: &Path| -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    };
    let mut folders = Vec::new();
    for profile in dirs(&root) {
        for title in dirs(&root.join(&profile)) {
            if root.join(&profile).join(&title).join("00000001").is_dir() {
                folders.push(format!("{profile}/{title}/00000001"));
            }
        }
    }
    Some(Places { root, folders })
}

/// The names of the folders in `dir`, sorted.
fn subfolders(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// Azahar's 3DS games keep their saves in the SD card, in
/// `title/<high>/<low>/data`, beside the installed games themselves
/// (`content`), which stay out; and its save states.
fn azahar(exe: &Path) -> Option<Places> {
    let beside = exe.parent()?.join("user");
    let root = if beside.is_dir() { beside } else { std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("Azahar"))? };
    let zeros = "0".repeat(32);
    let titles = format!("sdmc/Nintendo 3DS/{zeros}/{zeros}/title");
    let mut folders = Vec::new();
    for high in subfolders(&root.join(&titles)) {
        for low in subfolders(&root.join(&titles).join(&high)) {
            if root.join(&titles).join(&high).join(&low).join("data").is_dir() {
                folders.push(format!("{titles}/{high}/{low}/data"));
            }
        }
    }
    if root.join("states").is_dir() {
        folders.push("states".into());
    }
    Some(Places { root, folders })
}

/// Vita3K: the first user's saves in the Vita's ux0, never its system (vs0) or the games.
fn vita3k(exe: &Path) -> Option<Places> {
    let fs = crate::standalone::vita3k_fs(exe).into_iter().find(|f| f.join("ux0").is_dir())?;
    Some(Places { root: fs.join("ux0").join("user").join("00"), folders: vec!["savedata".into()] })
}

/// mGBA keeps saves beside each game unless its settings name folders (as the
/// copy Cerberus installs does): only then are they copied.
fn mgba(exe: &Path) -> Option<Places> {
    let text = std::fs::read_to_string(exe.parent()?.join("config.ini")).ok()?;
    let saves = PathBuf::from(setting(&text, "savegamePath=")?);
    saves_and_states(saves, setting(&text, "savestatePath=").map(PathBuf::from))
}

/// Files that are games, not saves: a folder holding them is a game folder.
const GAME_FILES: &[&str] = &[
    "nes", "fds", "sfc", "smc", "n64", "z64", "v64", "gb", "gbc", "gba", "nds", "dsi", "3ds", "cia", "md", "gen", "smd", "32x", "sms", "gg", "pce", "iso",
    "cue", "chd", "gdi", "cdi", "rvz", "wbfs", "zip", "7z",
];

/// A folder the player's settings name for saves is copied (and put back) whole:
/// never their Documents or home, nor one that also holds games (the saves
/// "beside each game", in the ROM folder itself).
fn only_saves(dir: &Path) -> bool {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    if Some(dir) == crate::standalone::documents().as_deref() || Some(dir) == home.as_deref() {
        return false;
    }
    let game = |p: &Path| p.extension().is_some_and(|x| GAME_FILES.contains(&x.to_string_lossy().to_lowercase().as_str()));
    let mut seen = 0;
    let mut stack = vec![(dir.to_path_buf(), 0)];
    while let Some((at, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&at) else { continue };
        for entry in entries.flatten() {
            seen += 1;
            if seen > 5000 {
                return false;
            }
            let path = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() && depth < 2 => stack.push((path, depth + 1)),
                Ok(t) if t.is_file() && game(&path) => return false,
                _ => {}
            }
        }
    }
    true
}

/// Saves and states in two folders side by side: both copied. Else the saves alone.
fn saves_and_states(saves: PathBuf, states: Option<PathBuf>) -> Option<Places> {
    if !only_saves(&saves) {
        return None;
    }
    let root = saves.parent()?.to_path_buf();
    let mut folders = vec![saves.file_name()?.to_string_lossy().into_owned()];
    if let Some(states) = states.filter(|s| s.parent() == Some(root.as_path()) && s != &saves && only_saves(s)) {
        folders.extend(states.file_name().map(|n| n.to_string_lossy().into_owned()));
    }
    Some(Places { root, folders })
}

/// melonDS's settings file: in its `portable` folder when there is one, else
/// beside it (its Windows build is portable).
fn melonds_config(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    let portable = dir.join("portable");
    Some(if portable.is_dir() { portable } else { dir.to_path_buf() }.join("melonDS.toml"))
}

/// A string value of melonDS's first window (`[Instance0]`), as TOML writes it.
fn melonds_value(text: &str, key: &str) -> Option<String> {
    let mut section = "";
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim();
            continue;
        }
        if section != "Instance0" {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        if k.trim() != key {
            continue;
        }
        let v = v.trim();
        let value = if let Some(literal) = v.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
            literal.to_string()
        } else {
            v.strip_prefix('"')?.strip_suffix('"')?.replace("\\\\", "\u{0}").replace("\\\"", "\"").replace('\u{0}', "\\")
        };
        return Some(value).filter(|v| !v.is_empty());
    }
    None
}

/// melonDS keeps each save beside its game unless its settings name a folder
/// (Configurações > Caminhos in it; Cerberus sets one when it installs it).
fn melonds(exe: &Path) -> Option<Places> {
    let text = std::fs::read_to_string(melonds_config(exe)?).ok()?;
    let saves = PathBuf::from(melonds_value(&text, "SaveFilePath")?);
    saves_and_states(saves, melonds_value(&text, "SavestatePath").map(PathBuf::from))
}

/// The first settings that melonDS reads, sending saves and states to folders
/// beside it. Nothing is written when it already has settings.
pub fn set_up_melonds(dir: &Path) {
    let exe = dir.join("melonDS.exe");
    let Some(config) = melonds_config(&exe) else { return };
    if config.exists() || dir.join("melonDS.ini").exists() {
        return;
    }
    let (saves, states) = (dir.join("saves"), dir.join("states"));
    let _ = std::fs::create_dir_all(&saves);
    let _ = std::fs::create_dir_all(&states);
    let quoted = |p: &Path| format!("\"{}\"", p.display().to_string().replace('\\', "\\\\").replace('"', "\\\""));
    let _ = std::fs::write(config, format!("[Instance0]\nSaveFilePath = {}\nSavestatePath = {}\n", quoted(&saves), quoted(&states)));
}

/// ares's settings: beside it first, else in the user's AppData, as it looks for them.
fn ares_settings(exe: &Path) -> Option<PathBuf> {
    let beside = exe.parent()?.join("settings.bml");
    if beside.is_file() {
        return Some(beside);
    }
    std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("ares").join("settings.bml")).filter(|p| p.is_file())
}

/// `Paths/Saves` in ares's settings (an indented tree, `Name: value`).
fn ares_saves(text: &str) -> Option<String> {
    let mut in_paths = false;
    for line in text.lines() {
        if !line.starts_with(' ') {
            in_paths = line.trim() == "Paths";
            continue;
        }
        if in_paths && let Some(v) = line.trim().strip_prefix("Saves:") {
            return Some(v.trim().to_string()).filter(|v| !v.is_empty());
        }
    }
    None
}

/// ares keeps saves beside each game unless `Paths/Saves` names a folder; then
/// saves and states go there, one folder per console.
fn ares(exe: &Path) -> Option<Places> {
    let text = std::fs::read_to_string(ares_settings(exe)?).ok()?;
    saves_and_states(PathBuf::from(ares_saves(&text)?), None)
}

/// ares's first settings: its saves and states in the `Saves` folder beside it.
/// Nothing is written when it already has settings.
pub fn set_up_ares(dir: &Path) {
    let settings = dir.join("settings.bml");
    if settings.exists() {
        return;
    }
    let saves = dir.join("Saves");
    let _ = std::fs::create_dir_all(&saves);
    // ares joins the console's name straight after it: the path ends in "/".
    let path = format!("{}/", saves.display().to_string().replace('\\', "/"));
    let _ = std::fs::write(settings, format!("Paths\n  Saves: {path}\n"));
}

fn templates(places: &Places) -> Vec<String> {
    places.folders.iter().map(|f| format!("{{install}}/{f}")).collect()
}

/// This emulator's backups, kept with Cerberus's data.
pub fn backups_dir(data: &Path, id: &str) -> PathBuf {
    data.join("backups").join(format!("emulator-{id}"))
}

/// Copies the emulator's saves now. `Ok(None)` when nothing changed since the last copy.
pub fn backup(data: &Path, id: &str, exe: &Path, reason: &str) -> Result<Option<Backup>, String> {
    let places = places(id, exe).ok_or(tr!("O Cerberus não sabe onde esse emulador guarda os saves."))?;
    // No save made yet (Xenia lists each game's save folder): nothing to copy.
    if !places.root.is_dir() || places.folders.is_empty() {
        return Ok(None);
    }
    saves::backup(&backups_dir(data, id), &templates(&places), &places.root, reason, None)
}

/// The backups of this emulator, newest first.
pub fn list(data: &Path, id: &str) -> Vec<Backup> {
    saves::list(&backups_dir(data, id))
}

/// Puts a backup back, after a copy of the saves as they are now.
pub fn restore(data: &Path, id: &str, exe: &Path, name: &str) -> Result<u32, String> {
    let places = places(id, exe).ok_or(tr!("O Cerberus não sabe onde esse emulador guarda os saves."))?;
    let dir = backups_dir(data, id);
    let selected = saves::open_backup(&dir, name)?;
    saves::backup(&dir, &templates(&places), &places.root, cerberus_shared::tk!("Antes de restaurar"), None)?;
    saves::restore_open(selected, &places.root, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Every file a backup of `id` would take, relative to its root.
    fn taken(id: &str, exe: &Path) -> Vec<String> {
        let data = tempfile::tempdir().unwrap();
        let Some(made) = backup(data.path(), id, exe, "Depois de jogar").unwrap() else { return Vec::new() };
        let file = fs::File::open(backups_dir(data.path(), id).join(&made.name)).unwrap();
        let mut names: Vec<String> = zip::ZipArchive::new(file).unwrap().file_names().filter(|n| !n.ends_with('/') && !n.ends_with(".json")).map(str::to_string).collect();
        names.sort();
        names
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }

    #[test]
    fn flycast_takes_the_memory_cards_and_states_but_not_the_bios() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("flycast.exe");
        touch(&exe);
        for f in ["data/dc_boot.bin", "data/dc_nvmem.bin", "data/vmu_save_A1.bin", "data/T1234N_vmu_save_A1.bin", "data/Sonic Adventure.state", "data/achievements/x.png"] {
            touch(&dir.path().join(f));
        }
        let names = taken("flycast", &exe);
        assert!(names.iter().any(|n| n.ends_with("vmu_save_A1.bin")) && names.iter().any(|n| n.ends_with("T1234N_vmu_save_A1.bin")) && names.iter().any(|n| n.ends_with(".state")), "{names:?}");
        assert!(!names.iter().any(|n| n.contains("dc_boot") || n.contains("dc_nvmem") || n.contains("achievements")), "{names:?}");
    }

    #[test]
    fn azahar_takes_each_games_save_but_not_the_installed_games() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("azahar.exe");
        touch(&exe);
        let zeros = "0".repeat(32);
        let title = dir.path().join(format!("user/sdmc/Nintendo 3DS/{zeros}/{zeros}/title/00040000/00055d00"));
        touch(&title.join("data/00000001/main"));
        touch(&title.join("content/00000000.app"));
        touch(&dir.path().join("user/nand/data/system.bin"));
        touch(&dir.path().join("user/states/00040000.cst"));
        let names = taken("azahar", &exe);
        assert!(names.iter().any(|n| n.ends_with("00000001/main")) && names.iter().any(|n| n.ends_with(".cst")), "{names:?}");
        assert!(!names.iter().any(|n| n.contains("content") || n.contains("nand")), "{names:?}");
    }

    #[test]
    fn vita3k_and_shadps4_take_the_users_saves_only() {
        let dir = tempfile::tempdir().unwrap();
        let vita = dir.path().join("vita3k");
        touch(&vita.join("Vita3K.exe"));
        touch(&vita.join("portable/fs/ux0/user/00/savedata/PCSE00000/sdslot.dat"));
        touch(&vita.join("portable/fs/ux0/app/PCSE00000/eboot.bin"));
        touch(&vita.join("portable/fs/vs0/sys/external/libc.suprx"));
        let names = taken("vita3k", &vita.join("Vita3K.exe"));
        assert!(names.iter().any(|n| n.ends_with("sdslot.dat")) && !names.iter().any(|n| n.contains("eboot") || n.contains("suprx")), "{names:?}");

        let ps4 = dir.path().join("shadps4");
        touch(&ps4.join("shadPS4.exe"));
        touch(&ps4.join("user/home/1000/savedata/CUSA00900/SPRJ0005/sdmemory/memory.dat"));
        touch(&ps4.join("user/sys_modules/libSceNgs2.sprx"));
        let names = taken("shadps4", &ps4.join("shadPS4.exe"));
        assert!(names.iter().any(|n| n.ends_with("memory.dat")) && !names.iter().any(|n| n.contains("sys_modules")), "{names:?}");
    }

    #[test]
    fn melonds_and_ares_saves_are_copied_once_their_folder_is_set() {
        let dir = tempfile::tempdir().unwrap();
        let melon = dir.path().join("melon dir's");
        let exe = melon.join("melonDS.exe");
        touch(&exe);
        assert!(places("melonds", &exe).is_none(), "beside each game: not copied");
        set_up_melonds(&melon);
        touch(&melon.join("saves/Pokemon Platinum.sav"));
        touch(&melon.join("states/Pokemon Platinum.ml1"));
        assert_eq!(taken("melonds", &exe).len(), 2);
        // As melonDS itself rewrites it: other tables around, the path escaped.
        let other = dir.path().join("elsewhere");
        let written = format!(
            "LastROMFolder = \"x\"\n\n[Instance0]\nEnableCheats = false\nSaveFilePath = \"{}\"\n\n[Instance0.Window0]\nSaveFilePath = \"no\"\n",
            other.join("ds saves").display().to_string().replace('\\', "\\\\")
        );
        fs::write(melon.join("melonDS.toml"), written).unwrap();
        assert_eq!(places("melonds", &exe), Some(Places { root: other, folders: vec!["ds saves".into()] }));
        // A player's own settings are never replaced.
        set_up_melonds(&melon);
        assert!(fs::read_to_string(melon.join("melonDS.toml")).unwrap().contains("LastROMFolder"));

        let ares_dir = dir.path().join("ares");
        let exe = ares_dir.join("ares.exe");
        touch(&exe);
        set_up_ares(&ares_dir);
        assert_eq!(places("ares", &exe), Some(Places { root: ares_dir.clone(), folders: vec!["Saves".into()] }));
        touch(&ares_dir.join("Saves/Nintendo 64/Super Mario 64.eeprom"));
        touch(&ares_dir.join("Saves/Nintendo 64/Super Mario 64.bs1"));
        assert_eq!(taken("ares", &exe).len(), 2);
        // ares rewrites the whole tree on exit: the value is still found among the others.
        fs::write(ares_dir.join("settings.bml"), "Video\n  Driver: Direct3D 11\nPaths\n  Home: \n  Saves: D:/ares saves/\n  Screenshots: \nInput\n  Saves: no\n").unwrap();
        assert_eq!(places("ares", &exe), Some(Places { root: PathBuf::from("D:/"), folders: vec!["ares saves".into()] }));
    }

    #[test]
    fn mgba_saves_are_copied_only_where_its_settings_put_them() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("mGBA.exe");
        touch(&exe);
        assert!(places("mgba", &exe).is_none(), "beside each game: not copied");
        let saves = dir.path().join("saves");
        let states = dir.path().join("states");
        fs::write(dir.path().join("config.ini"), format!("[ports.qt]\nsavegamePath={}\nsavestatePath={}\n", saves.display(), states.display())).unwrap();
        touch(&saves.join("Pokemon Emerald.sav"));
        touch(&states.join("Pokemon Emerald.ss1"));
        let names = taken("mgba", &exe);
        assert_eq!(names.len(), 2, "{names:?}");
        // Saves set beside the games themselves: the ROM folder is never copied.
        touch(&saves.join("Pokemon Emerald.gba"));
        assert!(places("mgba", &exe).is_none(), "a game folder isn't a saves folder");
    }

    #[test]
    fn a_portable_duckstation_keeps_its_cards_beside_it_and_they_come_back() {
        let root = tempfile::tempdir().unwrap();
        let emu = root.path().join("duckstation");
        fs::create_dir_all(emu.join("memcards")).unwrap();
        fs::write(emu.join("portable.txt"), b"").unwrap();
        let exe = emu.join("duckstation-qt-x64-ReleaseLTCG.exe");
        fs::write(&exe, b"MZ").unwrap();
        fs::write(emu.join("memcards").join("shared_card_1.mcd"), b"crash progress").unwrap();
        let data = root.path().join("data");

        assert_eq!(places("duckstation", &exe).unwrap().root, emu);
        let made = backup(&data, "duckstation", &exe, "Depois de jogar").unwrap().expect("a first copy");
        fs::write(emu.join("memcards").join("shared_card_1.mcd"), b"lost").unwrap();
        restore(&data, "duckstation", &exe, &made.name).unwrap();
        assert_eq!(fs::read(emu.join("memcards").join("shared_card_1.mcd")).unwrap(), b"crash progress");
        // The saves replaced were kept first.
        assert!(list(&data, "duckstation").len() >= 2);
    }

    #[test]
    fn dolphin_backup_skips_the_console_files_and_takes_wii_saves() {
        let root = tempfile::tempdir().unwrap();
        let emu = root.path().join("dolphin");
        let user = emu.join("User");
        fs::create_dir_all(user.join("GC").join("USA").join("Card A")).unwrap();
        fs::create_dir_all(user.join("Wii").join("title").join("00010000").join("52534245").join("data")).unwrap();
        fs::create_dir_all(user.join("Wii").join("shared2")).unwrap();
        fs::write(emu.join("portable.txt"), b"").unwrap();
        let exe = emu.join("Dolphin.exe");
        fs::write(&exe, b"MZ").unwrap();
        fs::write(user.join("GC").join("USA").join("IPL.bin"), b"bios").unwrap();
        fs::write(user.join("GC").join("dsp_rom.bin"), b"dsp").unwrap();
        fs::write(user.join("GC").join("USA").join("Card A").join("save.gci"), b"gc save").unwrap();
        fs::write(user.join("Wii").join("title").join("00010000").join("52534245").join("data").join("rsbe.dat"), b"wii save").unwrap();
        fs::write(user.join("Wii").join("shared2").join("sys.bin"), b"system").unwrap();
        let data = root.path().join("data");
        let made = backup(&data, "dolphin", &exe, "Manual").unwrap().expect("a copy");
        let zip = zip::ZipArchive::new(fs::File::open(backups_dir(&data, "dolphin").join(&made.name)).unwrap()).unwrap();
        let names: Vec<String> = zip.file_names().map(|n| n.replace('\\', "/").to_lowercase()).collect();
        assert!(names.iter().any(|n| n.ends_with("rsbe.dat")), "the Wii save: {names:?}");
        assert!(names.iter().any(|n| n.ends_with("save.gci")), "the GameCube save");
        assert!(!names.iter().any(|n| n.ends_with("ipl.bin") || n.ends_with("dsp_rom.bin")), "no BIOS: {names:?}");
        assert!(!names.iter().any(|n| n.ends_with("sys.bin")), "no system memory");
    }

    /// The names in this emulator's newest backup, lowercase with `/`.
    fn backed_up(id: &str, exe: &Path, data: &Path) -> Vec<String> {
        let made = backup(data, id, exe, "Manual").unwrap().expect("a copy");
        let zip = zip::ZipArchive::new(fs::File::open(backups_dir(data, id).join(&made.name)).unwrap()).unwrap();
        zip.file_names().map(|n| n.replace('\\', "/").to_lowercase()).collect()
    }

    fn put(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn rpcs3_backup_takes_the_game_saves_and_never_the_firmware() {
        let root = tempfile::tempdir().unwrap();
        let emu = root.path().join("rpcs3");
        let exe = emu.join("rpcs3.exe");
        put(&exe, b"MZ");
        put(&emu.join("dev_hdd0/home/00000001/savedata/BLUS30001-SAVE/SAVE.DAT"), b"ps3 save");
        put(&emu.join("savestates/BLUS30001.SAVESTAT"), b"state");
        put(&emu.join("dev_flash/sys/external/libaudio.sprx"), b"firmware");
        put(&emu.join("dev_hdd0/game/BLUS30001/USRDIR/EBOOT.BIN"), b"game");
        let names = backed_up("rpcs3", &exe, &root.path().join("data"));
        assert!(names.iter().any(|n| n.ends_with("save.dat")), "{names:?}");
        assert!(names.iter().any(|n| n.ends_with("blus30001.savestat")));
        assert!(!names.iter().any(|n| n.contains("sprx") || n.contains("eboot")), "no firmware, no game: {names:?}");
    }

    #[test]
    fn rpcs3_with_its_drive_moved_copies_the_saves_from_there() {
        let root = tempfile::tempdir().unwrap();
        let (emu, hdd) = (root.path().join("rpcs3"), root.path().join("PS3 HDD"));
        fs::create_dir_all(&emu).unwrap();
        put(&emu.join("config/vfs.yml"), format!("$(EmulatorDir): \"\"\n/dev_hdd0/: {}/\n", hdd.to_string_lossy().replace('\\', "/")).as_bytes());
        assert_eq!(places("rpcs3", &emu.join("rpcs3.exe")).unwrap().root.components().collect::<PathBuf>(), hdd);
        put(&emu.join("config/vfs.yml"), b"/dev_hdd0/: $(EmulatorDir)dev_hdd0/\n");
        assert_eq!(places("rpcs3", &emu.join("rpcs3.exe")).unwrap().root, emu, "the usual place: beside it");
    }

    #[test]
    fn cemu_backup_takes_the_wii_u_saves_from_its_storage() {
        let root = tempfile::tempdir().unwrap();
        let emu = root.path().join("cemu");
        let exe = emu.join("Cemu.exe");
        put(&exe, b"MZ");
        put(&emu.join("portable/mlc01/usr/save/00050000/101c9500/user/80000001/game.sav"), b"wii u save");
        put(&emu.join("portable/mlc01/sys/title/0005001b/10056000/content/fw.img"), b"system");
        put(&emu.join("portable/keys.txt"), b"keys");
        let names = backed_up("cemu", &exe, &root.path().join("data"));
        assert!(names.iter().any(|n| n.ends_with("game.sav")), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with("fw.img") || n.ends_with("keys.txt")), "{names:?}");
        // settings.xml naming another storage folder.
        let elsewhere = root.path().join("mlc");
        put(&emu.join("portable/settings.xml"), format!("<content><mlc_path>{}</mlc_path></content>", elsewhere.display()).as_bytes());
        assert_eq!(places("cemu", &exe).unwrap().root, elsewhere);
    }

    #[test]
    fn xenia_backup_leaves_title_updates_and_dlc_out() {
        let root = tempfile::tempdir().unwrap();
        let emu = root.path().join("xenia");
        let exe = emu.join("xenia_canary.exe");
        put(&exe, b"MZ");
        let data = root.path().join("data");
        assert_eq!(backup(&data, "xenia", &exe, "Manual").unwrap(), None, "no save yet: nothing to copy");
        put(&emu.join("content/E0000123456789AB/4D5307E6/00000001/savegame.svod"), b"x360 save");
        put(&emu.join("content/0000000000000000/4D5307E6/000B0000/tu.bin"), b"title update");
        put(&emu.join("content/0000000000000000/4D5307E6/00000002/dlc.bin"), b"dlc");
        let names = backed_up("xenia", &exe, &data);
        assert!(names.iter().any(|n| n.ends_with("savegame.svod")), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with("tu.bin") || n.ends_with("dlc.bin")), "{names:?}");
    }

    #[test]
    fn retroarch_saves_come_from_its_settings() {
        let root = tempfile::tempdir().unwrap();
        let exe = root.path().join("retroarch.exe");
        assert_eq!(places("retroarch", &exe).unwrap(), Places { root: root.path().to_path_buf(), folders: vec!["saves".into(), "states".into()] });
    }
}
