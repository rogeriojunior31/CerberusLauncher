//! Finds games installed through Steam by reading its library files on disk.

use std::fs;
use std::path::{Path, PathBuf};

use cerberus_shared::{Game, Source};

/// Installed through Steam, but not games: Steamworks Common Redistributables,
/// the Source SDK bases mods need, SteamVR, and the Linux runtimes and Proton
/// versions (Steam on Linux, or a library shared with it).
const NOT_GAMES: &[u32] = &[
    228980, // Steamworks Common Redistributables
    215, 218, 243730, 243750, // Source SDK Base 2006, 2007, 2013 Singleplayer, 2013 Multiplayer
    250820, // SteamVR
    1070560, 1391110, 1628350, // Steam Linux Runtime, Soldier, Sniper
    930400, 961940, 1113280, 1245040, 1420170, 1580130, 1887720, 2348590, 2805730, // Proton 3.7 to 9.0
    1493710, 1161040, 1826330, // Proton Experimental, BattlEye and EasyAntiCheat runtimes
];

/// A server program a game ships apart ("ARK Dedicated Server"): run by hosts, not played.
fn is_server(name: &str) -> bool {
    name.trim_end().to_lowercase().ends_with("dedicated server")
}

/// Put before a DLC's app id in a game's `dlcs` until its name is known
/// (`main.rs` swaps it for the name, from the store, kept on disk).
pub const DLC_ID: &str = "\u{2063}steam-dlc:";

/// The installed DLCs a manifest lists (`InstalledDepots` › `dlcappid`).
pub fn dlc_ids(manifest: &str) -> Vec<u32> {
    let mut ids: Vec<u32> = pairs(manifest).filter(|(k, _)| k == "dlcappid").filter_map(|(_, v)| v.parse().ok()).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Games installed in a Steam library on a drive that isn't connected now (an
/// external drive unplugged, a network share offline), with that drive ("E:").
/// Their manifests are on that drive, so they aren't listed as installed; they
/// aren't "not installed" either. A library folder deleted from a drive that is
/// there doesn't count: its games really are gone.
pub fn on_unreachable_libraries() -> std::collections::HashMap<u32, String> {
    let Some(root) = steam_root() else { return Default::default() };
    fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf")).map(|text| unreachable_apps(&text, crate::disk::missing_root)).unwrap_or_default()
}

/// In `libraryfolders.vdf` each folder has its `path` and then, under `apps`,
/// one line per game: its id and its size.
fn unreachable_apps(vdf: &str, missing: impl Fn(&Path) -> Option<String>) -> std::collections::HashMap<u32, String> {
    let mut apps = std::collections::HashMap::new();
    let mut here_missing = None;
    for (key, value) in pairs(vdf) {
        if key == "path" {
            here_missing = missing(Path::new(&value));
        } else if let Some(drive) = &here_missing
            && let (Ok(app), true) = (key.parse::<u32>(), value.chars().all(|c| c.is_ascii_digit()))
        {
            apps.insert(app, drive.clone());
        }
    }
    apps
}

pub fn installed_games() -> Vec<Game> {
    let Some(root) = steam_root() else {
        return Vec::new();
    };
    let covers = cover_cache_dir(&root);
    let mut games: Vec<Game> = Vec::new();
    for library in library_folders(&root) {
        let Ok(entries) = fs::read_dir(library.join("steamapps")) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if !is_app_manifest(&path) {
                continue;
            }
            let Some(game) = read_manifest(&path, &library, &covers) else {
                continue;
            };
            // A game copied between libraries leaves a manifest in both; keep one.
            if games.iter().any(|known| known.id == game.id) {
                continue;
            }
            games.push(game);
        }
    }
    games.sort_by_key(|game| game.name.to_lowercase());
    games
}

fn is_app_manifest(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    name.starts_with("appmanifest_") && name.ends_with(".acf")
}

/// Where Steam keeps the library art it already downloaded for every owned game.
pub fn cover_cache_dir(root: &Path) -> PathBuf {
    root.join("appcache").join("librarycache")
}

pub fn root() -> Option<PathBuf> {
    steam_root()
}

/// Art from Steam's local cache, the first of `names` found. Older games keep it
/// as `<appid>/library_600x900.jpg`; newer ones put it in a hash-named
/// subfolder, and name the tall cover `library_capsule.jpg`.
/// The tall cover Steam keeps on disk for a game, if any.
pub fn local_cover(app_id: u32) -> Option<String> {
    let root = root()?;
    local_art(&cover_cache_dir(&root), app_id, &["library_600x900.jpg", "library_capsule.jpg"])
}

fn local_art(covers: &Path, app_id: u32, names: &[&str]) -> Option<String> {
    let dir = covers.join(app_id.to_string());
    for name in names {
        let direct = dir.join(name);
        if direct.is_file() {
            return clean_path(&direct);
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            return None;
        };
        for entry in entries.flatten() {
            let nested = entry.path().join(name);
            if nested.is_file() {
                return clean_path(&nested);
            }
        }
    }
    None
}

fn clean_path(path: &Path) -> Option<String> {
    let path = dunce::canonicalize(path).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// A game the Steam account owns but this PC hasn't installed. Its art is what
/// the Steam client already keeps here, or Steam's servers.
pub fn not_installed(app_id: u32, name: &str, covers: Option<&Path>) -> Game {
    let host = "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps";
    Game {
        id: format!("steam:{app_id}"),
        name: name.to_string(),
        source: Source::Steam { app_id },
        install_dir: String::new(),
        cover_path: covers.and_then(|c| local_art(c, app_id, &["library_600x900.jpg", "library_capsule.jpg"])),
        cover_url: Some(format!("{host}/{app_id}/library_600x900.jpg")),
        hero_path: covers.and_then(|c| local_art(c, app_id, &["library_hero.jpg"])),
        hero_url: Some(format!("{host}/{app_id}/library_hero.jpg")),
        playtime_secs: 0,
        last_played: None,
        last_session_secs: None,
        launch_args: String::new(),
        tracking_exe: None,
        game_copy: None,
        copy_verified: None,
        inputs: Default::default(),
        setup_pending: false,
        next_step: cerberus_shared::NextStep::Install,
        setting_picks: Default::default(),
        external: false,
        logo_path: None,
        look: None,
        favorite: false,
        hidden: false,
        collections: Vec::new(),
        status: None,
        rating: 0,
        dlcs: Vec::new(),
        notes: String::new(),
        updates_paused: false,
        part_of: None,
        part_ids: Vec::new(),
        parts: Default::default(),
    }
}

fn read_manifest(path: &Path, library: &Path, covers: &Path) -> Option<Game> {
    let text = fs::read_to_string(path).ok()?;
    let app_id: u32 = first_value(&text, "appid")?.parse().ok()?;
    if NOT_GAMES.contains(&app_id) {
        return None;
    }
    // Bit 4 is "fully installed": a game still downloading for the first time
    // isn't ready to play yet. An update being downloaded can clear the bit too;
    // that game already has a build (a first download has build 0) and stays.
    if let Some(flags) = first_value(&text, "stateflags").and_then(|f| f.parse::<u32>().ok()) {
        let has_build = first_value(&text, "buildid").and_then(|b| b.parse::<u64>().ok()).is_some_and(|b| b > 0);
        if flags & 4 == 0 && !has_build {
            return None;
        }
    }
    let name = first_value(&text, "name")?;
    if is_server(&name) {
        return None;
    }
    let install_dir = first_value(&text, "installdir")?;
    let install_dir = library.join("steamapps").join("common").join(install_dir);
    let cover_url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900.jpg", app_id);
    let hero_url = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_hero.jpg", app_id);
    Some(Game {
        id: format!("steam:{app_id}"),
        name,
        source: Source::Steam { app_id },
        install_dir: install_dir.to_string_lossy().into_owned(),
        cover_path: local_art(covers, app_id, &["library_600x900.jpg", "library_capsule.jpg"]),
        cover_url: Some(cover_url),
        hero_path: local_art(covers, app_id, &["library_hero.jpg"]),
        hero_url: Some(hero_url),
        playtime_secs: 0,
        last_played: None,
        last_session_secs: None,
        launch_args: String::new(),
        tracking_exe: None,
        game_copy: None,
        copy_verified: None,
        inputs: Default::default(),
        setup_pending: false,
        next_step: Default::default(),
        setting_picks: Default::default(),
        external: false,
        logo_path: None,
        look: None,
        favorite: false,
        hidden: false,
        collections: Vec::new(),
        status: None,
        rating: 0,
        dlcs: dlc_ids(&text).into_iter().map(|id| format!("{DLC_ID}{id}")).collect(),
        notes: String::new(),
        updates_paused: false,
        part_of: None,
        part_ids: Vec::new(),
        parts: Default::default(),
    })
}

/// The main Steam folder plus every extra library the user added (other drives etc).
/// The folders whose files say what Steam has installed (each library's steamapps).
pub fn install_folders() -> Vec<PathBuf> {
    steam_root().map(|root| library_folders(&root).into_iter().map(|l| l.join("steamapps")).collect()).unwrap_or_default()
}

fn library_folders(root: &Path) -> Vec<PathBuf> {
    let mut candidates = vec![root.to_path_buf()];
    let vdf = root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(text) = fs::read_to_string(vdf) {
        let listed = pairs(&text).filter(|(key, _)| key == "path");
        candidates.extend(listed.map(|(_, value)| PathBuf::from(value)));
    }
    // The registry spells the main folder "c:/program files (x86)/steam" while the
    // .vdf says "C:\Program Files (x86)\Steam"; compare the resolved paths so the
    // same folder is not scanned twice.
    let mut folders: Vec<PathBuf> = Vec::new();
    for candidate in candidates {
        let Ok(folder) = dunce::canonicalize(&candidate) else {
            continue;
        };
        if !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders
}

fn first_value(text: &str, wanted: &str) -> Option<String> {
    pairs(text).find(|(key, _)| key == wanted).map(|(_, value)| value)
}

/// Steam's .vdf/.acf files are nested `"key" "value"` lines. We only need a few
/// flat keys, so scanning lines is enough and saves a parser dependency.
fn pairs(text: &str) -> impl Iterator<Item = (String, String)> + '_ {
    text.lines().filter_map(|line| {
        let mut quoted = quoted_parts(line).into_iter();
        let key = quoted.next()?;
        let value = quoted.next()?;
        Some((key.to_lowercase(), value))
    })
}

/// The quoted strings of a line, with Steam's escapes read (a `\"` inside a name, `\` in a path).
fn quoted_parts(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current: Option<String> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (&mut current, c) {
            (None, '"') => current = Some(String::new()),
            (None, _) => {}
            (Some(text), '\\') => {
                if let Some(next) = chars.next() {
                    text.push(next);
                }
            }
            (Some(_), '"') => parts.extend(current.take()),
            (Some(text), c) => text.push(c),
        }
    }
    parts
}

#[cfg(windows)]
fn steam_root() -> Option<PathBuf> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;

    let from_registry = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam")
        .and_then(|key| key.get_value::<String, _>("SteamPath"))
        .ok()
        .map(PathBuf::from);
    let fallback = PathBuf::from(r"C:\Program Files (x86)\Steam");
    from_registry.into_iter().chain([fallback]).find(|p| p.is_dir())
}

#[cfg(not(windows))]
fn steam_root() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let candidates = [
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join("Library/Application Support/Steam"),
    ];
    candidates.into_iter().find(|p| p.is_dir())
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_manifest_lists_its_installed_dlcs() {
        let acf = r#""AppState"
{
	"appid"		"236430"
	"InstalledDepots"
	{
		"236432" { "manifest" "1" "size" "2" }
		"271942" { "manifest" "3" "size" "30" "dlcappid" "271942" }
		"271943"
		{
			"manifest"		"4"
			"dlcappid"		"271943"
		}
	}
}"#;
        assert_eq!(super::dlc_ids(acf), vec![271943], "one key and value per line, as Steam writes them");
        let one_per_line = "\"dlcappid\"\t\t\"271942\"\n\"dlcappid\"\t\t\"271943\"\n\"dlcappid\"\t\t\"271942\"";
        assert_eq!(super::dlc_ids(one_per_line), vec![271942, 271943]);
    }
    #[test]
    fn an_owned_game_not_on_this_pc_installs_through_steam() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("620_library_600x900.jpg"), b"x").unwrap();
        let g = super::not_installed(620, "Portal 2", Some(dir.path()));
        assert_eq!(g.next_step, cerberus_shared::NextStep::Install);
        assert!(g.install_dir.is_empty());
        assert!(g.cover_url.as_deref().unwrap().contains("/620/library_600x900.jpg"));
        let none = super::not_installed(4000, "Garry's Mod", None);
        assert!(none.cover_path.is_none() && none.hero_url.is_some());
    }

    use super::*;

    #[test]
    fn games_on_a_drive_that_is_gone_are_known() {
        let vdf = r#""libraryfolders"
{
	"0"
	{
		"path"		"C:\Program Files (x86)\Steam"
		"contentid"		"123"
		"apps"
		{
			"228980"		"1000"
		}
	}
	"1"
	{
		"path"		"E:\SteamLibrary"
		"totalsize"		"0"
		"apps"
		{
			"620"		"12000000"
			"1245620"		"50000000"
		}
	}
}"#;
        let gone = unreachable_apps(vdf, |p| p.starts_with("E:").then(|| "E:".to_string()));
        assert_eq!(gone, [(620, "E:".to_string()), (1245620, "E:".to_string())].into_iter().collect());
        assert!(unreachable_apps(vdf, |_| None).is_empty());
    }

    #[test]
    fn tools_and_servers_are_not_listed_as_games() {
        let dir = tempfile::tempdir().unwrap();
        let manifest = |id: u32, name: &str| {
            let path = dir.path().join(format!("appmanifest_{id}.acf"));
            fs::write(&path, format!("\"AppState\"
{{
\"appid\" \"{id}\"
\"name\" \"{name}\"
\"installdir\" \"x\"
\"StateFlags\" \"4\"
}}")).unwrap();
            read_manifest(&path, dir.path(), dir.path())
        };
        assert!(manifest(243730, "Source SDK Base 2013 Singleplayer").is_none());
        assert!(manifest(376030, "ARK Dedicated Server").is_none());
        assert!(manifest(620, "Portal 2").is_some());
    }

    #[test]
    fn reads_flat_keys_from_a_manifest() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"620\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"installdir\"\t\t\"Portal 2\"\n}";
        assert_eq!(first_value(acf, "appid").as_deref(), Some("620"));
        assert_eq!(first_value(acf, "name").as_deref(), Some("Portal 2"));
    }

    #[test]
    fn unescapes_windows_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(first_value(vdf, "path").as_deref(), Some(r"D:\SteamLibrary"));
    }

    #[test]
    fn names_with_quotes_and_games_still_downloading() {
        let line = r#"	"name"		"The \"Real\" Game""#;
        assert_eq!(first_value(line, "name").as_deref(), Some(r#"The "Real" Game"#));

        let dir = tempfile::tempdir().unwrap();
        let manifest = |flags: u32| format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"620\"\n\t\"name\"\t\t\"Portal 2\"\n\t\"StateFlags\"\t\t\"{flags}\"\n\t\"installdir\"\t\t\"Portal 2\"\n}}");
        let file = dir.path().join("appmanifest_620.acf");
        fs::write(&file, manifest(1026)).unwrap();
        assert!(read_manifest(&file, dir.path(), dir.path()).is_none(), "first download still going");
        fs::write(&file, manifest(4)).unwrap();
        assert!(read_manifest(&file, dir.path(), dir.path()).is_some());
        fs::write(&file, manifest(6)).unwrap();
        assert!(read_manifest(&file, dir.path(), dir.path()).is_some(), "installed, with an update waiting");
        fs::write(&file, manifest(1026).replace("\"installdir\"", "\"buildid\"		\"0\"
	\"installdir\"")).unwrap();
        assert!(read_manifest(&file, dir.path(), dir.path()).is_none(), "first download: no build yet");
        fs::write(&file, manifest(1026).replace("\"installdir\"", "\"buildid\"		\"8123456\"
	\"installdir\"")).unwrap();
        assert!(read_manifest(&file, dir.path(), dir.path()).is_some(), "an update downloading: still installed");
    }
}
