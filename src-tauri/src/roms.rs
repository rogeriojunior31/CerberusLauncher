//! The player's own games in their ROM and backup folders, and which recomps
//! they fit. Nothing is read beyond a file's first bytes, and nothing leaves the PC.
//!
//! N64 cartridges carry the game's name in their header, so those are matched
//! on it whatever the file is called; other cartridges and disc images are
//! matched on their file name.

use cerberus_shared::tr;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::recomp::CatalogEntry;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RomFile {
    pub path: PathBuf,
    /// `n64`, `snes`, `gba`... for cartridges; empty for disc images, whose
    /// console the file type doesn't say.
    pub system: String,
    /// The name in the N64 header, else the file's name.
    pub title: String,
    /// US, Europe, Japan, or empty.
    pub region: String,
    /// For N64 cartridges, the exact version the header names.
    #[serde(default)]
    pub n64: Option<N64Code>,
    /// A game on several discs: every disc, in order (`path` is the first, or
    /// the player's own .m3u list).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub discs: Vec<PathBuf>,
}

/// Which N64 game and version a cartridge is: its two-letter id (`KT` for
/// Mario Kart 64), its region letter (`E` USA, `P` Europe, `J` Japan...) and
/// its revision (0 for the first release, 1 for "Rev 1"...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct N64Code {
    pub id: String,
    pub region: char,
    pub revision: u8,
}

/// What a recomp's catalog entry says it was built against.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct N64Wanted {
    pub id: String,
    /// The region letters it takes, e.g. `"EP"`; empty for any.
    pub regions: String,
    /// The revisions it takes; empty for any.
    pub revisions: Vec<u8>,
}

/// The region letter as people say it.
fn region_name(code: char) -> &'static str {
    match code {
        'E' | 'N' => "americana (EUA)",
        'J' => "japonesa",
        'P' | 'X' | 'Y' => "europeia",
        'D' => tr!("alemã"),
        'F' => "francesa",
        'I' => "italiana",
        'S' => "espanhola",
        'U' => "australiana",
        _ => "desconhecida",
    }
}

/// Why this cartridge isn't the version the recomp needs, if it isn't.
pub fn version_problem(code: &N64Code, wanted: &N64Wanted) -> Option<String> {
    if !wanted.id.is_empty() && !code.id.eq_ignore_ascii_case(&wanted.id) {
        return Some(tr!("Essa ROM é de outro jogo (código {}, esperado {}).", code.id, wanted.id));
    }
    if !wanted.regions.is_empty() && !wanted.regions.contains(code.region) {
        let wanted_names: Vec<&str> = wanted.regions.chars().map(region_name).collect();
        return Some(tr!("Essa ROM é a versão {}; esse recomp precisa da versão {}.", region_name(code.region), wanted_names.join(tr!(" ou "))));
    }
    if !wanted.revisions.is_empty() && !wanted.revisions.contains(&code.revision) {
        let list: Vec<String> = wanted.revisions.iter().map(|r| format!("1.{r}")).collect();
        return Some(tr!("Essa ROM é a revisão 1.{}; esse recomp precisa da {}.", code.revision, list.join(tr!(" ou "))));
    }
    None
}

/// The N64 version of a file, if it's an N64 cartridge.
pub fn n64_code_of(path: &Path) -> Option<N64Code> {
    n64_header(path).map(|header| header.code)
}

struct N64Header {
    name: String,
    region: String,
    code: N64Code,
}

/// Entries looked at, at most, in one scan, so a whole drive picked by mistake
/// still finishes.
const MOST_ENTRIES: usize = 300_000;
const N64: &[&str] = &["z64", "n64", "v64"];
const DISC: &[&str] = &["iso", "chd", "cue", "gdi", "cdi", "rvz", "wbfs", "gcm", "cso", "wia", "xex", "pkg", "m3u"];

/// MAME and FBNeo sets that are a board's BIOS, not a game.
const ARCADE_BIOS: &[&str] = &["neogeo", "pgm", "naomi", "naomi2", "awbios", "hod2bios", "qsound", "decocass", "isgsm", "skns", "stvbios", "cpzn1", "cpzn2", "nss", "megatech", "megaplay", "hng64", "playch10", "atarisy1", "coh1000c", "coh1002m", "konamigx", "taitofx1", "tps", "f355bios", "crysbios", "airlbios", "naomigd", "triforce", "chihiro", "segasp", "ym2608", "bubsys", "galgbios", "sys246", "sys256", "konamigv", "macrossp"];

fn cartridge_system(ext: &str) -> Option<&'static str> {
    let system = match ext {
        "nes" | "fds" | "unf" => "nes",
        "sfc" | "smc" => "snes",
        "gb" => "gb",
        "gbc" => "gbc",
        "gba" => "gba",
        "nds" => "ds",
        "3ds" | "cci" | "cia" => "3ds",
        "md" | "gen" | "smd" => "genesis",
        "32x" => "32x",
        "gg" => "gg",
        "sms" => "sms",
        "pce" => "pce",
        "xci" | "nsp" => "switch",
        _ => return None,
    };
    Some(system)
}

/// Consoles whose games come on discs; a disc image may be any of them.
const DISC_CONSOLES: &[&str] = &[
    "ps1", "ps2", "ps3", "ps4", "psp", "gc", "wii", "wiiu", "xbox", "x360", "dc", "saturn", "segacd", "pce", "3do", "cdi",
];

/// The name, region and version in an N64 cartridge's header, in any of the
/// three byte orders dumps come in.
fn n64_header(path: &Path) -> Option<N64Header> {
    let mut file = fs::File::open(path).ok()?;
    let mut head = [0u8; 64];
    file.read_exact(&mut head).ok()?;
    match head[..4] {
        [0x80, 0x37, 0x12, 0x40] => {}
        // Byte-swapped (.v64): every pair is reversed.
        [0x37, 0x80, 0x40, 0x12] => head.chunks_mut(2).for_each(|pair| pair.swap(0, 1)),
        // Little-endian (.n64): every word of four is reversed.
        [0x40, 0x12, 0x37, 0x80] => head.chunks_mut(4).for_each(<[u8]>::reverse),
        _ => return None,
    }
    let name: String = head[0x20..0x34].iter().map(|&b| if b.is_ascii_graphic() || b == b' ' { b as char } else { ' ' }).collect();
    let region = match head[0x3E] {
        b'E' | b'N' => "US",
        b'J' => "Japan",
        b'P' | b'D' | b'F' | b'I' | b'S' | b'U' | b'X' | b'Y' => "Europe",
        b'B' => "Brazil",
        _ => "",
    };
    // 0x3B is the media letter, then the game's two-letter id, its region and revision.
    let id: String = head[0x3C..0x3E].iter().map(|&b| b as char).collect();
    let code = N64Code { id, region: head[0x3E] as char, revision: head[0x3F] };
    Some(N64Header { name: name.trim().to_string(), region: region.to_string(), code })
}

/// No-Intro's region names (and the old one-letter tags), as Cerberus keeps them.
fn region_word(word: &str) -> Option<&'static str> {
    Some(match word.trim().to_lowercase().as_str() {
        "usa" | "us" | "u" | "america" | "canada" => "US",
        "europe" | "e" | "uk" | "germany" | "france" | "spain" | "italy" | "netherlands" | "sweden" | "scandinavia" | "australia" | "a" => "Europe",
        "japan" | "j" => "Japan",
        "world" | "w" => "World",
        "brazil" | "b" => "Brazil",
        "korea" | "k" => "Korea",
        "asia" | "china" | "taiwan" | "hong kong" => "Asia",
        _ => return None,
    })
}

/// The regions in a name's tags: "(Japan, USA)" -> "US, Japan" (the US one
/// first, the version picked when there are several). Empty when none is named.
fn region_from_name(name: &str) -> String {
    let mut found: Vec<&'static str> = Vec::new();
    for group in name.split('(').skip(1).filter_map(|g| g.split_once(')').map(|(inside, _)| inside)) {
        let words: Vec<Option<&'static str>> = group.split(',').map(region_word).collect();
        // A tag of regions only ("Disc 1", "Rev 2" are not).
        if words.iter().all(Option::is_some) {
            for r in words.into_iter().flatten() {
                if !found.contains(&r) {
                    found.push(r);
                }
            }
        }
    }
    found.sort_by_key(|r| *r != "US");
    found.join(", ")
}

/// Whether a ROM's regions include the US one.
fn is_us(region: &str) -> bool {
    region.split(", ").any(|r| r == "US")
}

/// Windows' marks for a file whose contents are in the cloud, fetched when read
/// (RECALL_ON_DATA_ACCESS, RECALL_ON_OPEN, OFFLINE).
fn only_in_cloud(attributes: u32) -> bool {
    attributes & (0x0040_0000 | 0x0004_0000 | 0x0000_1000) != 0
}

#[cfg(windows)]
fn attributes(meta: &fs::Metadata) -> u32 {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes()
}

#[cfg(not(windows))]
fn attributes(_: &fs::Metadata) -> u32 {
    0
}

/// What a file is by its name and folder alone (nothing is read from it).
fn identify_by_name(path: &Path) -> Option<RomFile> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    let system = if N64.contains(&ext.as_str()) {
        "n64".to_string()
    } else if let Some(system) = cartridge_system(&ext) {
        system.to_string()
    } else if ext == "m3u" || ext == "zip" || ext == "7z" || DISC.contains(&ext.as_str()) {
        crate::disc_console::console_by_folder(path).unwrap_or_default().to_string()
    } else {
        return None;
    };
    Some(RomFile { path: path.to_path_buf(), system, region: region_from_name(&stem), title: stem, n64: None, discs: Vec::new() })
}

/// The console of a zipped ROM, by the first ROM inside (only the zip's list
/// of files is read, nothing is extracted). RetroArch opens zips as they are.
fn zipped_system(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let zip = zip::ZipArchive::new(file).ok()?;
    zip.file_names().find_map(|name| {
        let ext = Path::new(name).extension()?.to_string_lossy().to_lowercase();
        if N64.contains(&ext.as_str()) {
            Some("n64".to_string())
        } else {
            cartridge_system(&ext).map(str::to_string)
        }
    })
}

/// A game kept as a folder, found by its program: a PS4 or PS Vita game
/// (`eboot.bin` beside `sce_sys/param.sfo`) or a PS3 one (`USRDIR/EBOOT.BIN`,
/// its `PARAM.SFO` one folder up). Patches, add-ons and game data aren't games.
fn folder_game(eboot: &Path) -> Option<RomFile> {
    let dir = eboot.parent()?;
    let (system, sfo) = if let Some(sfo) = crate::param_sfo::at(dir, &["sce_sys", "param.sfo"]) {
        // The Vita's SFO names the Vita system it needs; a PS4's doesn't.
        let vita = sfo.contains_key("PSP2_SYSTEM_VER") || sfo.contains_key("PSP2_DISP_VER");
        if !sfo.get("CATEGORY").is_some_and(|c| c.eq_ignore_ascii_case("gd")) {
            return None;
        }
        (if vita { "vita" } else { "ps4" }, sfo)
    } else if dir.file_name()?.to_string_lossy().eq_ignore_ascii_case("usrdir") {
        let sfo = crate::param_sfo::at(dir.parent()?, &["PARAM.SFO"])?;
        // DG: a disc game; HG: one bought and installed. GD is an update or game data.
        if !sfo.get("CATEGORY").is_some_and(|c| c == "DG" || c == "HG") {
            return None;
        }
        ("ps3", sfo)
    } else {
        return None;
    };
    let id = sfo.get("TITLE_ID").cloned().unwrap_or_default();
    let title = sfo.get("TITLE").filter(|t| !t.is_empty()).cloned().unwrap_or_else(|| id.clone());
    // A PS3 id says its region in the third letter: BLUS, BLES, BLJM.
    let region = match (system, id.chars().nth(2)) {
        ("ps3", Some('U')) => "US",
        ("ps3", Some('E')) => "Europe",
        ("ps3", Some('J')) => "Japan",
        _ => "",
    };
    Some(RomFile { path: eboot.to_path_buf(), system: system.into(), title, region: region.into(), n64: None, discs: Vec::new() })
}

fn identify(path: &Path) -> Option<RomFile> {
    if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("eboot.bin")) {
        return folder_game(path);
    }
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    // Zipped (the usual way No-Intro sets come) or 7z (known by its folder, as nothing lists it here).
    if ext == "zip" || ext == "7z" {
        let system = if ext == "zip" { zipped_system(path) } else { None }
            .or_else(|| crate::disc_console::console_by_folder(path).map(str::to_string))?;
        // An arcade folder's BIOS sets open no game of their own.
        if system == "arcade" && ARCADE_BIOS.contains(&stem.to_ascii_lowercase().as_str()) {
            return None;
        }
        return Some(RomFile { path: path.to_path_buf(), system, region: region_from_name(&stem), title: stem, n64: None, discs: Vec::new() });
    }
    if N64.contains(&ext.as_str()) {
        let header = n64_header(path)?;
        let region = if header.region.is_empty() { region_from_name(&stem) } else { header.region };
        return Some(RomFile { path: path.to_path_buf(), system: "n64".into(), title: header.name, region, n64: Some(header.code), discs: Vec::new() });
    }
    let system = match cartridge_system(&ext) {
        // `.md` is also Markdown: a Mega Drive cartridge says SEGA at 0x100.
        Some("genesis") if (ext == "md" || ext == "gen") && !sega_header(path) => return None,
        Some(system) => system.to_string(),
        // A list of discs is its first disc's console.
        None if ext == "m3u" => listed_discs(path).first().and_then(|disc| crate::disc_console::console_of(disc)).or_else(|| crate::disc_console::console_of(path)).unwrap_or_default().to_string(),
        // A disc says which console it's from (or its folder does).
        None if DISC.contains(&ext.as_str()) => crate::disc_console::console_of(path)
            // A .gdi is a Dreamcast GD-ROM, whatever its folder is called.
            .or((ext == "gdi").then_some("dc"))
            .unwrap_or_default()
            .to_string(),
        None => return None,
    };
    Some(RomFile { path: path.to_path_buf(), system, region: region_from_name(&stem), title: stem, n64: None, discs: Vec::new() })
}

/// A Mega Drive / Genesis cartridge: "SEGA" at 0x100 (the plain, not
/// interleaved, dumps that `.md` and `.gen` are).
fn sega_header(path: &Path) -> bool {
    let mut head = [0u8; 0x110];
    fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok() && head[0x100..0x110].windows(4).any(|w| w == b"SEGA")
}

/// A disc's file name without its disc tag: "Final Fantasy VII (USA) (Disc 1)"
/// is "Final Fantasy VII (USA)", the game's name for all its discs.
pub fn without_disc_tag(stem: &str) -> String {
    disc_tag(stem).map_or_else(|| stem.to_string(), |(_, base)| base)
}

/// "(Disc 2)", "(Disk 2 of 3)", "(CD2)": the disc's number, and the name without the tag.
fn disc_tag(stem: &str) -> Option<(u32, String)> {
    // ASCII-only lowercase keeps every byte where it was, so the positions found
    // here cut `stem` at the same places ("İ" would not, and could panic).
    let lower = stem.to_ascii_lowercase();
    for word in ["(disc", "(disk", "(cd"] {
        // Every occurrence: "Game (Disc Edition) (Disc 2)" has its number in the second.
        let mut from = 0;
        while let Some(found) = lower[from..].find(word) {
            let start = from + found;
            from = start + word.len();
            let rest = &lower[start + word.len()..];
            let Some(end) = rest.find(')') else { break };
            let inside = rest[..end].trim();
            let number: String = inside.chars().take_while(char::is_ascii_digit).collect();
            let tail = inside[number.len()..].trim();
            if number.is_empty() || !(tail.is_empty() || tail.starts_with("of ")) {
                continue;
            }
            let cut = start + word.len() + end + 1;
            let base = format!("{}{}", &stem[..start], &stem[cut..]).split_whitespace().collect::<Vec<_>>().join(" ");
            return Some((number.parse().ok()?, base));
        }
    }
    None
}

fn is_list(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("m3u"))
}

/// The discs an .m3u lists, beside it or where it says; only files that exist.
fn listed_discs(list: &Path) -> Vec<PathBuf> {
    let Ok(file) = fs::File::open(list) else { return Vec::new() };
    let mut text = String::new();
    // A disc list is a few lines; a bigger file isn't one.
    if file.take(64 * 1024).read_to_string(&mut text).is_err() {
        return Vec::new();
    }
    let dir = list.parent().unwrap_or(Path::new("."));
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| dir.join(l))
        .filter(|p| p.is_file() && !is_list(p))
        .take(16)
        .collect()
}

fn same_file(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().replace('/', "\\").eq_ignore_ascii_case(&b.to_string_lossy().replace('/', "\\"))
}

/// A game on several discs shows once: the player's .m3u list when there is
/// one (its discs no longer show apart), else its "(Disc 1)" file, holding
/// the others from the same folder.
pub fn join_discs(found: Vec<RomFile>) -> Vec<RomFile> {
    let mut lists: Vec<RomFile> = Vec::new();
    let mut rest: Vec<RomFile> = Vec::new();
    for mut rom in found {
        if is_list(&rom.path) {
            rom.discs = listed_discs(&rom.path);
            if !rom.discs.is_empty() {
                lists.push(rom);
            }
        } else {
            rest.push(rom);
        }
    }
    rest.retain(|rom| !lists.iter().any(|l| l.discs.iter().any(|d| same_file(d, &rom.path))));
    // Discs of one game: same folder, same name without the tag, same file type.
    // Each disc in its own folder named like it ("FF7 (Disc 1)\FF7 (Disc 1).cue"):
    // the folder above counts as theirs.
    let key = |rom: &RomFile| {
        let stem = rom.path.file_stem()?.to_string_lossy().into_owned();
        let (number, base) = disc_tag(&stem)?;
        let ext = rom.path.extension()?.to_string_lossy().to_lowercase();
        let parent = rom.path.parent()?;
        let own_folder = parent.file_name().map(|n| n.to_string_lossy().into_owned()).and_then(|n| disc_tag(&n)).is_some_and(|(n, b)| n == number && b.eq_ignore_ascii_case(&base));
        let dir = if own_folder { parent.parent().unwrap_or(parent) } else { parent };
        Some(((dir.to_string_lossy().to_lowercase(), base.to_lowercase(), ext), number))
    };
    let mut groups: HashMap<(String, String, String), Vec<(u32, PathBuf)>> = HashMap::new();
    for rom in &rest {
        if let Some((k, number)) = key(rom) {
            groups.entry(k).or_default().push((number, rom.path.clone()));
        }
    }
    let mut out = Vec::new();
    for mut rom in rest {
        let Some((k, _)) = key(&rom) else {
            out.push(rom);
            continue;
        };
        let Some(group) = groups.get_mut(&k) else { continue };
        if group.len() < 2 {
            out.push(rom);
            continue;
        }
        group.sort();
        if !same_file(&group[0].1, &rom.path) {
            continue;
        }
        rom.discs = group.iter().map(|(_, p)| p.clone()).collect();
        out.push(rom);
    }
    out.extend(lists);
    out
}

/// Folders that never hold the player's games.
const SKIPPED_DIRS: [&str; 6] = ["windows", "node_modules", "$recycle.bin", "system volume information", "program files", "program files (x86)"];

/// A folder too wide to look through as a ROM folder when it comes from an
/// emulator's settings (the last folder browsed can be a whole drive): a drive's
/// root or the user's own folder.
pub fn too_wide(dir: &Path) -> bool {
    too_wide_under(dir, std::env::var_os("USERPROFILE").map(PathBuf::from).as_deref())
}

/// A drive's root, the user's folder, or one of Windows' everyday folders
/// (Downloads, Documents, Desktop, OneDrive's root and its own copies of them):
/// an emulator's "last folder browsed" there isn't a ROM folder.
fn too_wide_under(dir: &Path, home: Option<&Path>) -> bool {
    let parts = dir.components().filter(|c| matches!(c, std::path::Component::Normal(_))).count();
    if parts == 0 {
        return true;
    }
    let Some(home) = home else { return false };
    let plain = |p: &Path| p.to_string_lossy().to_lowercase().trim_end_matches(['\\', '/']).replace('/', "\\");
    let here = plain(&dunce::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf()));
    let home = dunce::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    let everyday = ["Downloads", "Documents", "Documentos", "Desktop", "Área de Trabalho", "Pictures", "Imagens", "Videos", "Vídeos", "Music", "Músicas"];
    let mut wide = vec![home.clone()];
    for base in [home.clone(), home.join("OneDrive")] {
        if base != home {
            wide.push(base.clone());
        }
        wide.extend(everyday.iter().map(|d| base.join(d)));
    }
    wide.iter().any(|w| plain(w) == here)
}

/// What the last scan found in each file, with the size and date it had: a
/// file that hasn't changed isn't opened again (a disc's console is read from
/// inside it, which for a few thousand discs takes a while).
pub type ScanCache = HashMap<PathBuf, Seen>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    size: u64,
    modified: u64,
    found: Option<RomFile>,
}

fn stamp(meta: &fs::Metadata) -> (u64, u64) {
    let modified = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
    (meta.len(), modified)
}

pub fn load_cache(file: &Path) -> ScanCache {
    fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Vec<(PathBuf, Seen)>>(&t).ok()).map(|v| v.into_iter().collect()).unwrap_or_default()
}

pub fn save_cache(file: &Path, cache: &ScanCache) {
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let list: Vec<(&PathBuf, &Seen)> = cache.iter().collect();
    if let Ok(json) = serde_json::to_string(&list) {
        let _ = crate::state_file::write_bytes(file, json.as_bytes());
    }
}

/// Every game file under `dirs`, folders included (with no cache: the tests).
#[cfg(test)]
pub fn scan(dirs: &[PathBuf]) -> Vec<RomFile> {
    scan_cached(dirs, &mut ScanCache::new())
}

/// The same, reusing what `cache` knows of files that haven't changed; the
/// cache is left holding only the files seen this time.
pub fn scan_cached(dirs: &[PathBuf], cache: &mut ScanCache) -> Vec<RomFile> {
    let (found, stopped) = scan_limited(dirs, cache, MOST_ENTRIES);
    STOPPED_EARLY.store(stopped, std::sync::atomic::Ordering::SeqCst);
    found
}

/// Whether the last scan stopped at its limit (a whole drive picked), so the
/// screen can say so instead of "checked".
static STOPPED_EARLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn last_scan_stopped_early() -> bool {
    STOPPED_EARLY.load(std::sync::atomic::Ordering::SeqCst)
}

/// The scan, and whether it stopped at `most` entries.
fn scan_limited(dirs: &[PathBuf], cache: &mut ScanCache, most: usize) -> (Vec<RomFile>, bool) {
    let mut stopped = false;
    let before = std::mem::take(cache);
    let mut found = Vec::new();
    let mut seen_dirs = HashSet::new();
    let mut looked = 0usize;
    let mut pending: Vec<PathBuf> = dirs.iter().rev().cloned().collect();
    while let Some(dir) = pending.pop() {
        // A link back up the tree would otherwise be walked forever.
        if !seen_dirs.insert(dunce::canonicalize(&dir).unwrap_or_else(|_| dir.clone())) {
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            looked += 1;
            if looked > most {
                // Stop looking, but what was found still gets its discs put together.
                stopped = true;
                pending.clear();
                break;
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if entry.file_type().is_ok_and(|t| t.is_dir()) {
                if !name.starts_with('.') && !SKIPPED_DIRS.contains(&name.as_str()) {
                    pending.push(path);
                }
                continue;
            }
            // A file kept only in the cloud (OneDrive "online only") is known by its
            // name and folder: opening it would make the sync app download it.
            let meta = entry.metadata().ok();
            let cloud_only = meta.as_ref().is_some_and(|m| only_in_cloud(attributes(m)));
            let (size, modified) = meta.as_ref().map(stamp).unwrap_or_default();
            let rom = match before.get(&path) {
                Some(seen) if seen.size == size && seen.modified == modified && !cloud_only => seen.found.clone(),
                _ if cloud_only => identify_by_name(&path),
                _ => identify(&path),
            };
            if !cloud_only {
                cache.insert(path.clone(), Seen { size, modified, found: rom.clone() });
            }
            if let Some(rom) = rom {
                found.push(rom);
            }
        }
    }
    (join_discs(found), stopped)
}

/// The words of a name that say which game it is: lower case, without
/// apostrophes, bracketed tags ("(USA)", "[!]") or filler words.
/// "Legend of Zelda, The - Majora's Mask (USA)" gives legend, zelda, majoras, mask.
pub fn words(name: &str) -> Vec<String> {
    let lower = name.to_lowercase().replace(['\'', '’'], "");
    let mut outside = String::new();
    let mut depth = 0i32;
    for c in lower.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => outside.push(c),
            _ => {}
        }
    }
    const FILLER: &[&str] = &["the", "of", "a", "and", "usa", "us", "europe", "rev", "v1"];
    outside
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty() && !FILLER.contains(w))
        .map(str::to_string)
        .collect()
}

/// Every word of the game's name is in the file's, and most of the file's words
/// are the game's: "Tony Hawk's Pro Skater 3" isn't "Skate 3" though it has both words.
fn same_game(game: &str, rom: &RomFile) -> bool {
    let wanted = words(game);
    if wanted.is_empty() {
        return false;
    }
    // A plural or a small suffix still counts: "kart" in "karts".
    let hit = |w: &String, h: &String| h == w || (w.len() > 4 && h.starts_with(w.as_str()) && h.len() - w.len() <= 2);
    let covers = |pool: &[String]| {
        let has_all = !pool.is_empty() && wanted.iter().all(|w| pool.iter().any(|h| hit(w, h)));
        let mostly_game = pool.iter().filter(|h| wanted.iter().any(|w| hit(w, h))).count() * 2 >= pool.len();
        // A number the game's name doesn't have is another game of the series:
        // "God of War II" isn't "God of War", "Crackdown 2" isn't "Crackdown".
        let another_number = pool.iter().any(|h| is_number_word(h) && !wanted.contains(h));
        has_all && mostly_game && !another_number
    };
    let from_file = rom.path.file_stem().map(|s| words(&s.to_string_lossy())).unwrap_or_default();
    covers(&words(&rom.title)) || covers(&from_file) || header_fits(game, rom)
}

/// "2", "64", "ii", "2nd": a word that numbers a game in its series.
fn is_number_word(word: &str) -> bool {
    const ROMAN: [&str; 11] = ["ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x", "xi", "xii"];
    let digits = word.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    let suffix = &word[digits.len()..];
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()) && matches!(suffix, "" | "st" | "nd" | "rd" | "th"))
        || ROMAN.contains(&word)
}

/// N64 headers squeeze names into 20 letters, often without spaces
/// ("MARIOKART64"), so those are also compared with the spaces taken out. Long
/// enough to be a name, not a word that's in many games.
fn header_fits(game: &str, rom: &RomFile) -> bool {
    if rom.system != "n64" {
        return false;
    }
    let squash = |s: &str| words(s).concat();
    let header = squash(&rom.title);
    header.len() >= 8 && squash(game).contains(&header)
}

/// Could this file be a game of the console `origin`?
fn fits(rom: &RomFile, origin: &str) -> bool {
    if rom.system.is_empty() {
        return origin.is_empty() || origin == "other" || origin == "arcade" || DISC_CONSOLES.contains(&origin);
    }
    console_fits(&rom.system, origin)
}

/// A cartridge of `system` can be a game of `origin`.
pub fn console_fits(system: &str, origin: &str) -> bool {
    if origin.is_empty() || origin == "other" || origin == "arcade" {
        return true;
    }
    let game_boy = matches!((system, origin), ("gb", "gbc") | ("gbc", "gb"));
    let switch = system == "switch" && origin == "switch2";
    let sega_32x = system == "32x" && origin == "s32x";
    system == origin || game_boy || switch || sega_32x
}

/// The console a cartridge file is for, by its extension; `None` for disc
/// images and unknown files, which could be many consoles.
pub fn cartridge_of(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_string_lossy().to_lowercase();
    if N64.contains(&ext.as_str()) {
        return Some("n64");
    }
    cartridge_system(&ext)
}

/// A console's name as players say it.
pub fn console_name(system: &str) -> &str {
    match system {
        "nes" => "NES",
        "snes" => "Super Nintendo",
        "n64" => "Nintendo 64",
        "gb" => "Game Boy",
        "gbc" => "Game Boy Color",
        "gba" => "Game Boy Advance",
        "ds" => "Nintendo DS",
        "3ds" => "Nintendo 3DS",
        "genesis" => "Mega Drive",
        "switch" => "Nintendo Switch",
        other => other,
    }
}

/// For each recomp, the player's copy of its game, if they have one. A US copy
/// first, as most recomps are built against it.
pub fn match_catalog(entries: &[CatalogEntry], roms: &[RomFile]) -> HashMap<String, String> {
    let mut owned = HashMap::new();
    for entry in entries {
        if entry.game.is_empty() {
            continue;
        }
        let wanted = entry.n64.as_ref();
        // A cartridge whose header names another game isn't this one, whatever its file is called.
        let same_id = |rom: &&RomFile| match (wanted, &rom.n64) {
            (Some(w), Some(code)) if !w.id.is_empty() => code.id.eq_ignore_ascii_case(&w.id),
            _ => true,
        };
        let right_version = |rom: &RomFile| match (wanted, &rom.n64) {
            (Some(w), Some(code)) => version_problem(code, w).is_none(),
            _ => false,
        };
        let candidates = roms.iter().filter(|rom| fits(rom, &entry.origin) && same_game(&entry.game, rom)).filter(same_id);
        // The exact version the recomp was built against first, then a US copy.
        let best = candidates.max_by_key(|rom| (right_version(rom), is_us(&rom.region)));
        if let Some(rom) = best {
            owned.insert(entry.id.clone(), rom.path.to_string_lossy().into_owned());
        }
    }
    owned
}

/// Classics that moved (a ROM folder moved to another drive, a drive with a
/// new letter): gone from one path and found at another with the same file
/// name and console, when exactly one matches. Old path, new path.
pub fn moved(before: &[RomFile], now: &[RomFile]) -> Vec<(PathBuf, PathBuf)> {
    let gone: Vec<&RomFile> = before.iter().filter(|b| !now.iter().any(|n| n.path == b.path)).collect();
    let new: Vec<&RomFile> = now.iter().filter(|n| !before.iter().any(|b| b.path == n.path)).collect();
    gone.iter()
        .filter_map(|old| {
            let same = |r: &&&RomFile| r.path.file_name() == old.path.file_name() && r.system == old.system;
            let mut matches = new.iter().filter(same);
            let one = matches.next()?;
            // Two candidates: not sure which it is, so nothing moves.
            matches.next().is_none().then(|| (old.path.clone(), one.path.clone()))
        })
        .collect()
}

/// The classics found last time in folders that can't be read now (an external
/// drive unplugged, a network share away): kept, so opening Cerberus without
/// the drive doesn't wipe them; they come back up to date once it's there.
pub fn keep_unreachable(found: Vec<RomFile>, before: &[RomFile], dirs: &[PathBuf]) -> Vec<RomFile> {
    let away: Vec<&PathBuf> = dirs.iter().filter(|d| fs::read_dir(d).is_err()).collect();
    if away.is_empty() {
        return found;
    }
    let mut all = found;
    for rom in before {
        if away.iter().any(|d| rom.path.starts_with(d)) && !all.iter().any(|r| r.path == rom.path) {
            all.push(rom.clone());
        }
    }
    all
}

/// The last scan, kept on disk so the matches show at start without walking the folders again.
pub fn load_index(file: &Path) -> Vec<RomFile> {
    let text = fs::read_to_string(file).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_index(file: &Path, roms: &[RomFile]) {
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string(roms) {
        let _ = crate::state_file::write_bytes(file, json.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_that_hits_its_limit_says_so() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..20 {
            fs::write(dir.path().join(format!("game{i} (USA).sfc")), b"rom").unwrap();
        }
        let (found, stopped) = scan_limited(&[dir.path().to_path_buf()], &mut ScanCache::new(), 10);
        assert!(stopped && found.len() <= 10);
        assert!(!scan_limited(&[dir.path().to_path_buf()], &mut ScanCache::new(), 100).1);
    }

    #[test]
    fn regions_are_read_from_the_no_intro_tags() {
        for (name, region) in [
            ("Super Mario World (USA)", "US"),
            ("Chrono Trigger (Japan, USA)", "US, Japan"),
            ("Tetris (World)", "World"),
            ("Mônica no Castelo do Dragão (Brazil)", "Brazil"),
            ("Pokemon Gold (Korea)", "Korea"),
            ("Sonic (Europe) (Rev 1)", "Europe"),
            ("Final Fantasy VII (Disc 1)", ""),
            ("Zelda (U) [!]", "US"),
            ("Doom (Germany)", "Europe"),
        ] {
            assert_eq!(region_from_name(name), region, "{name}");
        }
        assert!(is_us("US, Japan") && !is_us("Europe"));
    }

    #[test]
    fn a_rom_folder_moved_to_another_drive_is_followed() {
        let rom = |p: &str, system: &str| RomFile { path: PathBuf::from(p), system: system.into(), title: "x".into(), region: String::new(), n64: None, discs: Vec::new() };
        let before = vec![rom(r"D:\ROMS\Crash (USA).cue", "ps1"), rom(r"D:\ROMS\Twice.sfc", "snes")];
        let now = vec![rom(r"E:\ROMS\Crash (USA).cue", "ps1"), rom(r"E:\A\Twice.sfc", "snes"), rom(r"E:\B\Twice.sfc", "snes")];
        // Crash followed; "Twice" has two candidates, so it stays put.
        assert_eq!(moved(&before, &now), vec![(PathBuf::from(r"D:\ROMS\Crash (USA).cue"), PathBuf::from(r"E:\ROMS\Crash (USA).cue"))]);
    }

    #[test]
    fn a_markdown_file_is_not_a_mega_drive_game() {
        let dir = tempfile::tempdir().unwrap();
        let readme = dir.path().join("README.md");
        fs::write(&readme, "# My ROMs\n\nNotes about the collection, long enough to pass 0x110 bytes. ".repeat(8)).unwrap();
        assert!(identify(&readme).is_none());
        let mut cart = vec![0u8; 0x200];
        cart[0x100..0x110].copy_from_slice(b"SEGA MEGA DRIVE ");
        let sonic = dir.path().join("Sonic (USA).md");
        fs::write(&sonic, &cart).unwrap();
        assert_eq!(identify(&sonic).unwrap().system, "genesis");
    }

    #[test]
    fn a_drive_that_is_away_keeps_its_classics() {
        let dir = tempfile::tempdir().unwrap();
        let here = dir.path().join("here");
        fs::create_dir_all(&here).unwrap();
        let away = dir.path().join("unplugged");
        let rom = |p: &Path| RomFile { path: p.to_path_buf(), system: "snes".into(), title: "x".into(), region: String::new(), n64: None, discs: Vec::new() };
        let before = vec![rom(&away.join("a.sfc")), rom(&away.join("b.sfc")), rom(&here.join("gone.sfc"))];
        let found = vec![rom(&here.join("new.sfc"))];
        let kept = keep_unreachable(found, &before, &[here.clone(), away.clone()]);
        // The two on the drive that's away stay; the one deleted from a folder that answers goes.
        assert_eq!(kept.len(), 3);
        assert!(kept.iter().any(|r| r.path == away.join("a.sfc")) && !kept.iter().any(|r| r.path == here.join("gone.sfc")));
    }

    #[test]
    fn a_second_scan_reuses_what_it_knew_of_unchanged_files() {
        let dir = tempfile::tempdir().unwrap();
        let ps2 = dir.path().join("PS2");
        fs::create_dir_all(&ps2).unwrap();
        fs::write(ps2.join("Game (USA).iso"), b"not really a disc").unwrap();
        let mut cache = ScanCache::new();
        let first = scan_cached(&[dir.path().to_path_buf()], &mut cache);
        assert_eq!(first.len(), 1);
        // What the cache says wins for an unchanged file: it isn't read again.
        let key = ps2.join("Game (USA).iso");
        cache.get_mut(&key).unwrap().found.as_mut().unwrap().title = "from the cache".into();
        let again = scan_cached(&[dir.path().to_path_buf()], &mut cache);
        assert_eq!(again[0].title, "from the cache");
        // A changed file is read again.
        fs::write(&key, b"a different size now").unwrap();
        let changed = scan_cached(&[dir.path().to_path_buf()], &mut cache);
        assert_eq!(changed[0].title, "Game (USA)");
        // A file gone leaves the cache.
        fs::remove_file(&key).unwrap();
        scan_cached(&[dir.path().to_path_buf()], &mut cache);
        assert!(cache.is_empty());
    }

    #[test]
    fn everyday_windows_folders_are_too_wide_for_a_last_browsed_folder() {
        let home = tempfile::tempdir().unwrap();
        for d in ["Downloads", "OneDrive/Documentos", "Games/ROMs"] {
            fs::create_dir_all(home.path().join(d)).unwrap();
        }
        assert!(too_wide_under(&home.path().join("Downloads"), Some(home.path())));
        assert!(too_wide_under(&home.path().join("OneDrive").join("Documentos"), Some(home.path())));
        assert!(too_wide_under(home.path(), Some(home.path())));
        assert!(!too_wide_under(&home.path().join("Games").join("ROMs"), Some(home.path())));
        assert!(too_wide_under(Path::new(r"C:\"), None));
    }

    #[test]
    fn a_zipped_rom_is_known_by_the_rom_inside() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let zipped = dir.path().join("Mario (USA).zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&zipped).unwrap());
        zip.start_file("Mario (USA).sfc", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"rom").unwrap();
        zip.finish().unwrap();
        let rom = identify(&zipped).unwrap();
        assert_eq!((rom.system.as_str(), rom.title.as_str(), rom.region.as_str()), ("snes", "Mario (USA)", "US"));
        // A zip with no ROM inside, in a folder that says nothing: not a classic.
        let other = dir.path().join("photos.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&other).unwrap());
        zip.start_file("a.jpg", zip::write::SimpleFileOptions::default()).unwrap();
        zip.finish().unwrap();
        assert!(identify(&other).is_none());
    }

    #[test]
    fn a_file_only_in_the_cloud_is_known_by_name_without_being_opened() {
        assert!(only_in_cloud(0x0040_0000 | 0x20), "OneDrive online-only");
        assert!(only_in_cloud(0x1000), "offline");
        assert!(!only_in_cloud(0x20), "a plain file");
        let dir = tempfile::tempdir().unwrap();
        let ps2 = dir.path().join("PS2");
        fs::create_dir_all(&ps2).unwrap();
        // Not even there to open: known by name and folder all the same.
        let rom = identify_by_name(&ps2.join("Shadow of the Colossus (USA).iso")).unwrap();
        assert_eq!((rom.system.as_str(), rom.title.as_str()), ("ps2", "Shadow of the Colossus (USA)"));
        assert_eq!(identify_by_name(&dir.path().join("Mario Kart 64 (USA).z64")).unwrap().system, "n64");
        assert!(identify_by_name(&dir.path().join("readme.txt")).is_none());
    }

    #[test]
    fn a_sequel_is_not_the_first_game() {
        let disc = |name: &str| RomFile { path: PathBuf::from(format!(r"D:\ps2\{name}.iso")), system: "ps2".into(), title: name.into(), region: "US".into(), n64: None, discs: Vec::new() };
        assert!(same_game("God of War", &disc("God of War (USA)")));
        assert!(!same_game("God of War", &disc("God of War II (USA)")));
        assert!(!same_game("Crackdown", &disc("Crackdown 2 (USA)")));
        assert!(!same_game("Zone of the Enders", &disc("Zone of the Enders - The 2nd Runner (USA)")));
        assert!(same_game("Mario Kart 64", &disc("Mario Kart 64 (USA)")));
        assert!(same_game("Final Fantasy VII", &disc("Final Fantasy VII (USA) (Disc 1)")));
    }

    #[test]
    fn reads_the_disc_tag() {
        assert_eq!(disc_tag("Final Fantasy VII (USA) (Disc 2)"), Some((2, "Final Fantasy VII (USA)".into())));
        assert_eq!(disc_tag("Metal Gear Solid (Europe) (Disk 1 of 2) (En)"), Some((1, "Metal Gear Solid (Europe) (En)".into())));
        assert_eq!(disc_tag("Game (CD3)"), Some((3, "Game".into())));
        assert_eq!(disc_tag("Discworld (USA)"), None);
        assert_eq!(disc_tag("Game (Disc Edition)"), None);
        assert_eq!(disc_tag("Game (Disc Edition) (Disc 2)"), Some((2, "Game (Disc Edition)".into())), "the tag after a look-alike");
        assert_eq!(disc_tag("Game (Disc"), None);
        assert_eq!(disc_tag("İstanbul (Disc 2)"), Some((2, "İstanbul".into())), "letters that change size in lowercase");
    }

    #[test]
    fn a_game_on_several_discs_shows_once() {
        let dir = tempfile::tempdir().unwrap();
        let ff = dir.path().join("ps1");
        let mgs = dir.path().join("mgs");
        fs::create_dir_all(&ff).unwrap();
        fs::create_dir_all(&mgs).unwrap();
        for name in ["Final Fantasy VII (USA) (Disc 2).chd", "Final Fantasy VII (USA) (Disc 1).chd", "Final Fantasy VII (USA) (Disc 3).chd", "Crash (USA).chd", "Lone (USA) (Disc 1).chd"] {
            fs::write(ff.join(name), b"disc").unwrap();
        }
        for name in ["MGS (Disc 1).cue", "MGS (Disc 2).cue"] {
            fs::write(mgs.join(name), b"disc").unwrap();
        }
        // The player's own list wins over the names.
        fs::write(mgs.join("MGS.m3u"), "# discs\nMGS (Disc 1).cue\r\nMGS (Disc 2).cue\nmissing.cue\n").unwrap();
        let mut found = scan(&[dir.path().to_path_buf()]);
        found.sort_by(|a, b| a.path.cmp(&b.path));
        let names: Vec<String> = found.iter().map(|r| r.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names, ["MGS.m3u", "Crash (USA).chd", "Final Fantasy VII (USA) (Disc 1).chd", "Lone (USA) (Disc 1).chd"]);
        let ff7 = &found[2];
        assert_eq!(ff7.discs.iter().map(|d| d.file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>(),
            ["Final Fantasy VII (USA) (Disc 1).chd", "Final Fantasy VII (USA) (Disc 2).chd", "Final Fantasy VII (USA) (Disc 3).chd"]);
        assert_eq!(found[0].discs.len(), 2);
        assert!(found[1].discs.is_empty() && found[3].discs.is_empty());
    }

    #[test]
    fn discs_each_in_a_folder_named_like_it_join() {
        let dir = tempfile::tempdir().unwrap();
        for n in [1, 2] {
            let folder = dir.path().join(format!("FF7 (Disc {n})"));
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join(format!("FF7 (Disc {n}).chd")), b"disc").unwrap();
        }
        // Another game's disc in a folder of its own stays apart.
        let other = dir.path().join("Other (Disc 1)");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("Other (Disc 1).chd"), b"disc").unwrap();
        let mut found = scan(&[dir.path().to_path_buf()]);
        found.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].discs.len(), 2);
        assert!(found[1].discs.is_empty());
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cerberus-roms-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A 64-byte N64 header in big-endian order, with this name and region.
    fn n64_rom(name: &str, region: u8) -> Vec<u8> {
        let mut head = vec![0u8; 64];
        head[..4].copy_from_slice(&[0x80, 0x37, 0x12, 0x40]);
        head[0x20..0x20 + name.len()].copy_from_slice(name.as_bytes());
        head[0x3E] = region;
        head
    }

    fn rom(path: &str, system: &str, title: &str) -> RomFile {
        RomFile { path: PathBuf::from(path), system: system.into(), title: title.into(), region: String::new(), n64: None, discs: Vec::new() }
    }

    fn code(id: &str, region: char, revision: u8) -> N64Code {
        N64Code { id: id.into(), region, revision }
    }

    #[test]
    fn reads_the_version_from_the_header() {
        let dir = temp("code");
        let mut head = n64_rom("MARIOKART64", b'E');
        head[0x3B..0x40].copy_from_slice(b"NKTE\x01");
        fs::write(dir.join("mk.z64"), head).unwrap();
        assert_eq!(n64_code_of(&dir.join("mk.z64")), Some(code("KT", 'E', 1)));
    }

    #[test]
    fn says_what_is_wrong_with_a_version() {
        let wanted = N64Wanted { id: "KT".into(), regions: "E".into(), revisions: vec![] };
        assert!(version_problem(&code("KT", 'E', 0), &wanted).is_none());
        let europe = version_problem(&code("KT", 'P', 0), &wanted).unwrap();
        assert!(europe.contains("europeia") && europe.contains("americana"));
        assert!(version_problem(&code("ZS", 'E', 0), &wanted).unwrap().contains("outro jogo"));
        let rev = N64Wanted { id: String::new(), regions: String::new(), revisions: vec![1] };
        assert!(version_problem(&code("SF", 'E', 0), &rev).unwrap().contains("1.1"));
    }

    #[test]
    fn prefers_the_version_the_recomp_needs() {
        let mut us = rom(r"C:\roms\Mario Kart 64 (USA).z64", "n64", "MARIOKART64");
        us.n64 = Some(code("KT", 'E', 0));
        let mut eu = rom(r"C:\roms\Mario Kart 64 (Europe).z64", "n64", "MARIOKART64");
        eu.n64 = Some(code("KT", 'P', 0));
        let mut needs_eu = entry("mk-pal", "Mario Kart 64", "n64");
        needs_eu.n64 = Some(N64Wanted { id: "KT".into(), regions: "P".into(), revisions: vec![] });
        let owned = match_catalog(&[needs_eu], &[us, eu]);
        assert!(owned["mk-pal"].contains("Europe"));
    }

    #[test]
    fn a_header_for_another_game_is_not_a_match() {
        let mut odd = rom(r"C:\roms\Mario Kart 64.z64", "n64", "MARIOKART64");
        odd.n64 = Some(code("ZS", 'E', 0));
        let mut mk = entry("mk", "Mario Kart 64", "n64");
        mk.n64 = Some(N64Wanted { id: "KT".into(), ..N64Wanted::default() });
        assert!(match_catalog(&[mk], &[odd]).is_empty());
    }

    fn entry(id: &str, game: &str, origin: &str) -> CatalogEntry {
        CatalogEntry { id: id.into(), game: game.into(), origin: origin.into(), ..CatalogEntry::default() }
    }

    #[test]
    fn reads_an_n64_header_in_every_byte_order() {
        let dir = temp("n64");
        let big = n64_rom("ZELDA MAJORA'S MASK", b'E');
        let swapped: Vec<u8> = big.chunks(2).flat_map(|p| [p[1], p[0]]).collect();
        let little: Vec<u8> = big.chunks(4).flat_map(|w| [w[3], w[2], w[1], w[0]]).collect();
        for (name, bytes) in [("a.z64", big), ("b.v64", swapped), ("c.n64", little)] {
            fs::write(dir.join(name), bytes).unwrap();
            let found = identify(&dir.join(name)).unwrap();
            assert_eq!(found.title, "ZELDA MAJORA'S MASK", "{name}");
            assert_eq!(found.region, "US", "{name}");
        }
    }

    #[test]
    fn finds_games_in_subfolders_and_skips_other_files() {
        let dir = temp("scan");
        fs::create_dir_all(dir.join("N64/USA")).unwrap();
        fs::write(dir.join("N64/USA/mm.z64"), n64_rom("ZELDA MAJORA'S MASK", b'E')).unwrap();
        fs::write(dir.join("Sonic Unleashed (USA).iso"), b"disc").unwrap();
        fs::write(dir.join("notes.txt"), b"text").unwrap();
        let found = scan(&[dir]);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn matches_by_the_n64_header_whatever_the_file_is_called() {
        let roms = vec![rom(r"C:\roms\mk.z64", "n64", "MARIOKART64")];
        let entries = vec![entry("mk64", "Mario Kart 64", "n64")];
        assert_eq!(match_catalog(&entries, &roms).len(), 1);
        let roms = vec![rom(r"C:\roms\mm.z64", "n64", "ZELDA MAJORA'S MASK")];
        let entries = vec![entry("mm", "The Legend of Zelda: Majora's Mask", "n64")];
        assert_eq!(match_catalog(&entries, &roms).len(), 1);
    }

    #[test]
    fn a_short_header_is_not_enough() {
        let roms = vec![rom(r"C:\roms\x.z64", "n64", "MARIO")];
        let entries = vec![entry("mk64", "Mario Kart 64", "n64")];
        assert!(match_catalog(&entries, &roms).is_empty());
    }

    #[test]
    fn matches_a_no_intro_style_name() {
        let roms = vec![rom(r"C:\roms\Legend of Zelda, The - Majora's Mask (USA).z64", "n64", "ZELDA MAJORA'S MASK")];
        let entries = vec![entry("zelda64recomp", "The Legend of Zelda: Majora's Mask", "n64")];
        assert_eq!(match_catalog(&entries, &roms)["zelda64recomp"], r"C:\roms\Legend of Zelda, The - Majora's Mask (USA).z64");
    }

    #[test]
    fn does_not_match_a_different_game_with_the_same_words() {
        let roms = vec![rom(r"C:\roms\Tony Hawk's Pro Skater 3.iso", "", "Tony Hawk's Pro Skater 3")];
        let entries = vec![entry("skate3", "Skate 3", "x360")];
        assert!(match_catalog(&entries, &roms).is_empty());
    }

    #[test]
    fn does_not_match_across_consoles() {
        let roms = vec![rom(r"C:\roms\Mario Kart 64.z64", "n64", "MARIO KART 64")];
        let entries = vec![entry("mkds", "Mario Kart 64", "ds")];
        assert!(match_catalog(&entries, &roms).is_empty());
    }

    #[test]
    fn prefers_the_us_copy() {
        let mut eu = rom(r"C:\roms\Banjo-Kazooie (Europe).z64", "n64", "Banjo-Kazooie");
        eu.region = "Europe".into();
        let mut us = rom(r"C:\roms\Banjo-Kazooie (USA).z64", "n64", "Banjo-Kazooie");
        us.region = "US".into();
        let entries = vec![entry("banjo", "Banjo-Kazooie", "n64")];
        let owned = match_catalog(&entries, &[eu, us]);
        assert!(owned["banjo"].contains("(USA)"));
    }

    #[test]
    fn a_disc_image_can_be_any_disc_console() {
        let roms = vec![rom(r"D:\iso\Sonic Unleashed (USA).iso", "", "Sonic Unleashed (USA)")];
        let entries = vec![entry("unleashed", "Sonic Unleashed", "x360"), entry("cart", "Sonic Unleashed", "gba")];
        let owned = match_catalog(&entries, &roms);
        assert!(owned.contains_key("unleashed"));
        assert!(!owned.contains_key("cart"));
    }

    #[test]
    fn games_kept_as_folders_are_found_by_their_program() {
        let dir = tempfile::tempdir().unwrap();
        let put = |rel: &str, bytes: &[u8]| {
            let p = dir.path().join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, bytes).unwrap();
        };
        let sfo = crate::param_sfo::build;
        // PS3, as a folder copied from the disc.
        put("PS3/Demons Souls/PS3_GAME/PARAM.SFO", &sfo(&[("CATEGORY", "DG"), ("TITLE", "Demon's Souls"), ("TITLE_ID", "BLUS30443")]));
        put("PS3/Demons Souls/PS3_GAME/USRDIR/EBOOT.BIN", b"SCE");
        // Its update, installed in RPCS3: not a game of its own.
        put("dev_hdd0/game/BLUS30443/PARAM.SFO", &sfo(&[("CATEGORY", "GD"), ("TITLE", "Demon's Souls"), ("TITLE_ID", "BLUS30443")]));
        put("dev_hdd0/game/BLUS30443/USRDIR/EBOOT.BIN", b"SCE");
        // PS4 and Vita: eboot.bin beside sce_sys.
        put("PS4/CUSA00900/sce_sys/param.sfo", &sfo(&[("CATEGORY", "gd"), ("TITLE", "Bloodborne"), ("TITLE_ID", "CUSA00900")]));
        put("PS4/CUSA00900/eboot.bin", b"ELF");
        put("PS4/CUSA00900-patch/sce_sys/param.sfo", &sfo(&[("CATEGORY", "gp"), ("TITLE", "Bloodborne"), ("TITLE_ID", "CUSA00900")]));
        put("PS4/CUSA00900-patch/eboot.bin", b"ELF");
        put("ux0/app/PCSE00000/sce_sys/param.sfo", &sfo(&[("CATEGORY", "gd"), ("PSP2_SYSTEM_VER", "0"), ("TITLE", "Persona 4 Golden"), ("TITLE_ID", "PCSE00000")]));
        put("ux0/app/PCSE00000/eboot.bin", b"SCE");

        let mut found: Vec<(String, String, String)> = scan(&[dir.path().to_path_buf()]).into_iter().map(|r| (r.system, r.title, r.region)).collect();
        found.sort();
        assert_eq!(found, vec![
            ("ps3".into(), "Demon's Souls".into(), "US".into()),
            ("ps4".into(), "Bloodborne".into(), String::new()),
            ("vita".into(), "Persona 4 Golden".into(), String::new()),
        ]);
    }

    #[test]
    fn arcade_sets_are_known_by_their_folder_without_the_bios() {
        let dir = tempfile::tempdir().unwrap();
        let mame = dir.path().join("MAME");
        fs::create_dir_all(&mame).unwrap();
        for set in ["sf2.zip", "neogeo.zip"] {
            let mut zip = zip::ZipWriter::new(fs::File::create(mame.join(set)).unwrap());
            zip.start_file("sf2_30a.bin", zip::write::SimpleFileOptions::default()).unwrap();
            zip.finish().unwrap();
        }
        let found: Vec<(String, String)> = scan(&[dir.path().to_path_buf()]).into_iter().map(|r| (r.system, r.title)).collect();
        assert_eq!(found, vec![("arcade".to_string(), "sf2".to_string())]);
    }

    #[test]
    fn a_gdi_is_a_dreamcast_game_in_any_folder() {
        let dir = tempfile::tempdir().unwrap();
        let gdi = dir.path().join("Shenmue (USA).gdi");
        fs::write(&gdi, "3\n1 0 4 2352 track01.bin 0\n").unwrap();
        assert_eq!(identify(&gdi).unwrap().system, "dc");
    }
}
