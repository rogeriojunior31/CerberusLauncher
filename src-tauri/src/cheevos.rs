//! RetroAchievements in the emulators, shown only by Cerberus.
//!
//! Before a classic opens through Cerberus, the emulator gets the player's
//! RetroAchievements account (the connect token Cerberus already keeps, never
//! the password) and, for this session only, its own achievement pop-ups and
//! sounds are turned off and its log is written to a file. Cerberus reads that
//! log as the game runs and shows its own notice. When the game closes, every
//! setting changed for the session goes back to what the player had (and if
//! Cerberus closed first, it's put back the next time it opens).
//!
//! The setting names come from each emulator's own source: RetroArch's
//! `cheevos_visibility_*`, DuckStation's `[Cheevos]` and PCSX2's `[Achievements]`.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How an emulator writes an unlock in its log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    /// rcheevos in RetroArch: `Awarding achievement 1234: Title`.
    RetroArch,
    /// `Achievement 1234 (Title) for game 99 unlocked`.
    DuckStation,
    /// `Achievements: Achievement Title (1234) for game 99 unlocked`.
    Pcsx2,
    /// `Achievement unlocked: 'Title' (1234)`.
    Ppsspp,
    /// `RA: Achievement Title (1234) for game Name unlocked`.
    Flycast,
}

/// An achievement unlocked, by its RetroAchievements id and title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlock {
    pub id: u64,
    pub title: String,
    /// The game's RetroAchievements id, when the log says it.
    pub game: Option<u64>,
}

/// The number after " for game " in DuckStation's and PCSX2's lines.
fn game_after(text: &str) -> Option<u64> {
    let rest = &text[text.find(" for game ")? + " for game ".len()..];
    rest.split_whitespace().next()?.parse().ok()
}

/// RetroAchievements "awards" its own warnings (101000001 "Warning: Unsupported
/// Core", and the ones after it): they aren't the game's achievements.
fn real(id: u64, title: &str) -> bool {
    id < 101_000_000 && !title.trim_start().starts_with("Warning:") && !title.trim().is_empty()
}

/// An unlock from one line of an emulator's log.
pub fn parse(format: Format, line: &str) -> Option<Unlock> {
    let unlock = match format {
        Format::RetroArch => {
            let at = line.find("chievement ")?;
            let before = line[..at].to_lowercase();
            if !(before.ends_with("awarding a") || before.ends_with("awarded a")) || before.contains("error") {
                return None;
            }
            let (id, text) = line[at + "chievement ".len()..].split_once(':')?;
            let text = text.trim();
            // "Title (description)": the title alone.
            let title = match text.rfind(" (") {
                Some(i) if text.ends_with(')') => &text[..i],
                _ => text,
            };
            Unlock { id: id.trim().parse().ok()?, title: title.to_string(), game: None }
        }
        Format::DuckStation => {
            let rest = &line[line.find("Achievement ")? + "Achievement ".len()..];
            let end = rest.find(" for game ")?;
            if !rest[end..].contains(" unlocked") {
                return None;
            }
            let (id, title) = rest[..end].split_once(" (")?;
            Unlock { id: id.trim().parse().ok()?, title: title.strip_suffix(')')?.to_string(), game: game_after(&rest[end..]) }
        }
        Format::Pcsx2 => {
            let rest = &line[line.find("Achievements: Achievement ")? + "Achievements: Achievement ".len()..];
            let end = rest.find(" for game ")?;
            if !rest[end..].contains(" unlocked") {
                return None;
            }
            let (title, id) = rest[..end].rsplit_once(" (")?;
            Unlock { id: id.strip_suffix(')')?.trim().parse().ok()?, title: title.to_string(), game: game_after(&rest[end..]) }
        }
        Format::Ppsspp => {
            let rest = &line[line.find("Achievement unlocked: '")? + "Achievement unlocked: '".len()..];
            let (title, id) = rest.rsplit_once("' (")?;
            Unlock { id: id.split(')').next()?.trim().parse().ok()?, title: title.to_string(), game: None }
        }
        Format::Flycast => {
            let rest = &line[line.find("RA: Achievement ")? + "RA: Achievement ".len()..];
            let (head, _) = rest.rsplit_once(") for game ")?;
            let (title, id) = head.rsplit_once(" (")?;
            Unlock { id: id.trim().parse().ok()?, title: title.to_string(), game: None }
        }
    };
    real(unlock.id, &unlock.title).then_some(unlock)
}

// ---------- editing settings files, line by line ----------

/// One setting changed for a session: the line the player had (none: there
/// wasn't one) and the one Cerberus wrote, to undo it afterwards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Edit {
    pub file: PathBuf,
    /// The `[Section]` of an INI file; none for RetroArch's flat `retroarch.cfg`.
    pub section: Option<String>,
    pub key: String,
    pub original: Option<String>,
    pub ours: String,
}

fn key_of(line: &str) -> Option<&str> {
    let (k, _) = line.split_once('=')?;
    Some(k.trim())
}

fn line_for(section: Option<&str>, key: &str, value: &str) -> String {
    match section {
        None => format!("{key} = \"{value}\""),
        Some(_) => format!("{key} = {value}"),
    }
}

/// The range of lines that belong to `[section]` (after its header), or the whole file.
fn section_range(lines: &[String], section: Option<&str>) -> Option<(usize, usize)> {
    let Some(name) = section else { return Some((0, lines.len())) };
    let start = lines.iter().position(|l| l.trim().strip_prefix('[').and_then(|r| r.strip_suffix(']')).is_some_and(|n| n.trim().eq_ignore_ascii_case(name)))? + 1;
    let end = lines[start..].iter().position(|l| l.trim().starts_with('[')).map_or(lines.len(), |i| start + i);
    Some((start, end))
}

/// Sets one value; returns the new text and the line that was there before.
pub fn set_value(text: &str, section: Option<&str>, key: &str, value: &str) -> (String, Option<String>) {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let new_line = line_for(section, key, value);
    let original = match section_range(&lines, section) {
        Some((start, end)) => match (start..end).find(|&i| key_of(&lines[i]).is_some_and(|k| k.eq_ignore_ascii_case(key))) {
            Some(i) => Some(std::mem::replace(&mut lines[i], new_line)),
            None => {
                // After the section's last setting, so blank lines stay between sections.
                let at = (start..end).rev().find(|&i| !lines[i].trim().is_empty()).map_or(start, |i| i + 1);
                lines.insert(at, new_line);
                None
            }
        },
        None => {
            if lines.last().is_some_and(|l| !l.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(format!("[{}]", section.unwrap_or_default()));
            lines.push(new_line);
            None
        }
    };
    (lines.join("\n") + "\n", original)
}

/// Undoes one edit, unless the player changed that setting in the meantime.
fn undo(text: &str, edit: &Edit) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let Some((start, end)) = section_range(&lines, edit.section.as_deref()) else { return text.to_string() };
    let Some(i) = (start..end).find(|&i| key_of(&lines[i]).is_some_and(|k| k.eq_ignore_ascii_case(&edit.key))) else { return text.to_string() };
    if lines[i].trim() != edit.ours.trim() {
        return text.to_string();
    }
    match &edit.original {
        Some(line) => lines[i] = line.clone(),
        None => {
            lines.remove(i);
        }
    }
    lines.join("\n") + "\n"
}

/// An emulator's settings file as text: empty when it doesn't exist yet, and
/// `None` when it exists but can't be read (in use, not UTF-8): then nothing is
/// written, so the player's settings are never replaced by ours alone.
fn settings_text(file: &Path) -> Option<String> {
    match fs::read_to_string(file) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(String::new()),
        Err(_) => None,
    }
}

/// Replaces a settings file in one step (a temporary file, then a rename).
fn write_settings(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut name = file.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".cerberus-tmp");
    let temp = file.with_file_name(name);
    fs::write(&temp, text)?;
    fs::rename(&temp, file).inspect_err(|_| {
        let _ = fs::remove_file(&temp);
    })
}

/// Writes values into a settings file; returns the edits that undo them.
fn apply(file: &Path, section: Option<&str>, values: &[(&str, &str)]) -> Vec<Edit> {
    let Some(mut text) = settings_text(file) else { return Vec::new() };
    let mut edits = Vec::new();
    for (key, value) in values {
        let (next, original) = set_value(&text, section, key, value);
        text = next;
        let ours = line_for(section, key, value);
        if original.as_deref().map(str::trim) != Some(ours.as_str()) {
            edits.push(Edit { file: file.to_path_buf(), section: section.map(str::to_string), key: key.to_string(), original, ours });
        }
    }
    if !edits.is_empty() && write_settings(file, &text).is_err() {
        // Nothing changed on disk: nothing to undo later.
        return Vec::new();
    }
    edits
}

/// Values written for good (the account), not undone after the session.
fn keep(file: &Path, section: Option<&str>, values: &[(&str, &str)]) {
    let Some(mut text) = settings_text(file) else { return };
    let before = text.clone();
    for (key, value) in values {
        text = set_value(&text, section, key, value).0;
    }
    if text != before {
        let _ = write_settings(file, &text);
    }
}

fn ini_value(text: &str, section: &str, key: &str) -> Option<String> {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let (start, end) = section_range(&lines, Some(section))?;
    lines[start..end].iter().find(|l| key_of(l).is_some_and(|k| k.eq_ignore_ascii_case(key))).and_then(|l| l.split_once('=')).map(|(_, v)| v.trim().to_string())
}

// ---------- a session ----------

/// The account to sign the emulator in with.
pub struct Account<'a> {
    pub user: &'a str,
    pub token: &'a str,
}

/// What a session changed and where its log is.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Session {
    pub edits: Vec<Edit>,
    pub log: Option<PathBuf>,
    /// Where the log ended when the game opened: only what comes after is new.
    pub from: u64,
    pub format: Option<Format>,
    /// Arguments for this session only (Dolphin's `--config`, PPSSPP's log).
    #[serde(default)]
    pub args: Vec<String>,
}

fn pending_file(data: &Path) -> PathBuf {
    data.join("emulators").join("session-settings.json")
}

/// What a session changed and has yet to put back, with the emulator that has
/// the changes loaded: while it still runs, putting them back is left for
/// later (on exit it would write its own copy over the restored file).
#[derive(Debug, Default, Serialize, Deserialize)]
struct Pending {
    edits: Vec<Edit>,
    #[serde(default)]
    pid: Option<u32>,
    #[serde(default)]
    exe: Option<PathBuf>,
}

fn read_pending(data: &Path) -> Option<Pending> {
    let text = fs::read_to_string(pending_file(data)).ok()?;
    // Written before the emulator was noted: only the changes.
    serde_json::from_str::<Pending>(&text).ok().or_else(|| serde_json::from_str::<Vec<Edit>>(&text).ok().map(|edits| Pending { edits, ..Default::default() }))
}

fn write_pending(data: &Path, pending: &Pending) {
    let file = pending_file(data);
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = crate::state_file::write_bytes(&file, serde_json::to_string(pending).unwrap_or_default().as_bytes());
}

/// The emulator a session opened: noted with its changes.
pub fn started(data: &Path, pid: u32) {
    if let Some(mut pending) = read_pending(data) {
        pending.pid = Some(pid);
        write_pending(data, &pending);
    }
}

/// Whether process `pid` is still running and is `exe` (a number reused by
/// another program doesn't count).
#[cfg(windows)]
fn still_running(pid: u32, exe: &Path) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, STILL_ACTIVE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    // SAFETY: the handle is checked and closed; the buffer outlives the call.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return false;
        }
        let mut code = 0u32;
        let alive = GetExitCodeProcess(handle, &mut code) != 0 && code == STILL_ACTIVE as u32;
        let mut buffer = [0u16; 1024];
        let mut len = buffer.len() as u32;
        let named = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut len) != 0;
        CloseHandle(handle);
        let same = named && Path::new(&String::from_utf16_lossy(&buffer[..len as usize])).file_name().map(|n| n.to_ascii_lowercase()) == exe.file_name().map(|n| n.to_ascii_lowercase());
        alive && same
    }
}

#[cfg(not(windows))]
fn still_running(_: u32, _: &Path) -> bool {
    false
}

fn documents() -> Option<PathBuf> {
    crate::standalone::documents()
}

fn portable(exe: &Path) -> bool {
    exe.parent().is_some_and(|d| d.join("portable.txt").is_file() || d.join("portable.ini").is_file())
}

/// Takes the account Cerberus wrote into a standalone emulator back out, when
/// the token there is still that one (a token the player set there themselves
/// stays). Returns whether anything was taken out.
pub fn forget(emulator: &str, exe: &Path, token: &str) -> bool {
    let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let places: Vec<(PathBuf, &str, &[&str])> = match emulator {
        "pcsx2" => {
            let Some(root) = (if portable(exe) { Some(dir) } else { documents().map(|d| d.join("PCSX2")) }) else { return false };
            vec![(root.join("inis").join("secrets.ini"), "Achievements", &["Token"])]
        }
        "dolphin" => {
            let user = if portable(exe) {
                Some(dir.join("User"))
            } else {
                let roaming = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Dolphin Emulator"));
                roaming.filter(|r| r.is_dir()).or_else(|| documents().map(|d| d.join("Dolphin Emulator")))
            };
            let Some(user) = user else { return false };
            vec![(user.join("Config").join("RetroAchievements.ini"), "Achievements", &["ApiToken"])]
        }
        "duckstation" => {
            let Some(root) = (if portable(exe) { Some(dir) } else { documents().map(|d| d.join("DuckStation")) }) else { return false };
            vec![(root.join("settings.ini"), "Cheevos", &["Token"])]
        }
        _ => return false,
    };
    let mut forgot = false;
    for (file, section, keys) in places {
        let Some(text) = settings_text(&file) else { continue };
        for key in keys {
            if ini_value(&text, section, key).as_deref() == Some(token) {
                keep(&file, Some(section), &[(key, "")]);
                forgot = true;
            }
        }
    }
    forgot
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

/// Whether the emulator may be signed in with this account: nobody signed in
/// yet, or the same player (another account the player chose stays).
fn may_sign_in(signed_in: Option<String>, user: &str) -> bool {
    signed_in.filter(|u| !u.is_empty()).is_none_or(|u| u.eq_ignore_ascii_case(user))
}

/// An emulator Cerberus installed (portable) opens straight into the game, not
/// into its first-run wizard: the BIOS folder is already beside it. A player's
/// own install, and a wizard already done or chosen, are left alone.
pub fn skip_first_run_wizard(emulator: &str, exe: &Path) {
    if !portable(exe) {
        return;
    }
    let dir = exe.parent().unwrap_or(Path::new("."));
    let (ini, section) = match emulator {
        "duckstation" => (dir.join("settings.ini"), "Main"),
        "pcsx2" => (dir.join("inis").join("PCSX2.ini"), "UI"),
        _ => return,
    };
    let text = fs::read_to_string(&ini).unwrap_or_default();
    if ini_value(&text, section, "SetupWizardIncomplete").is_none() {
        keep(&ini, Some(section), &[("SetupWizardIncomplete", "false")]);
    }
}

/// Gets an emulator ready: signed in, its own pop-ups off for now, its log on.
/// `emulator`: "retroarch" or a standalone id.
pub fn prepare(data: &Path, emulator: &str, exe: &Path, account: Option<Account>, retroarch_log: Option<&Path>) -> Session {
    // Anything a session that never finished left behind goes back first.
    restore_pending(data);
    let dir = exe.parent().unwrap_or(Path::new(".")).to_path_buf();
    let mut session = Session::default();
    match emulator {
        "retroarch" => {
            let cfg = dir.join("retroarch.cfg");
            // The account is written by `emulation::write_token` (it keeps a backup).
            session.edits = apply(
                &cfg,
                None,
                &[
                    ("cheevos_visibility_unlock", "false"),
                    ("cheevos_visibility_mastery", "false"),
                    ("cheevos_visibility_account", "false"),
                    ("cheevos_visibility_summary", "0"),
                    ("cheevos_visibility_progress_tracker", "false"),
                    ("cheevos_visibility_lboard_start", "false"),
                    ("cheevos_visibility_lboard_submit", "false"),
                    ("cheevos_visibility_lboard_cancel", "false"),
                    ("cheevos_visibility_lboard_trackers", "false"),
                    ("cheevos_unlock_sound_enable", "false"),
                    // "Close Content" quits RetroArch instead of going back to its
                    // menu, so the session (and its play time) ends with the game.
                    ("quit_on_close_content", "1"),
                ],
            );
            session.log = retroarch_log.map(Path::to_path_buf);
            session.format = Some(Format::RetroArch);
        }
        "duckstation" => {
            let root = if portable(exe) { Some(dir.clone()) } else { documents().map(|d| d.join("DuckStation")) };
            let Some(root) = root else { return session };
            let ini = root.join("settings.ini");
            // DuckStation keeps its token encrypted for this PC and throws a plain
            // one away, so the player signs in once in DuckStation itself. A plain
            // token older Cerberus versions wrote there is taken out.
            if let Some(a) = account {
                let text = fs::read_to_string(&ini).unwrap_or_default();
                if ini_value(&text, "Cheevos", "Token").as_deref() == Some(a.token) {
                    keep(&ini, Some("Cheevos"), &[("Token", ""), ("LoginTimestamp", "")]);
                }
            }
            session.edits = apply(&ini, Some("Cheevos"), &[("Notifications", "false"), ("LeaderboardNotifications", "false"), ("SoundEffects", "false")]);
            session.edits.extend(apply(&ini, Some("Logging"), &[("LogToFile", "true")]));
            session.log = Some(root.join("duckstation.log"));
            session.format = Some(Format::DuckStation);
        }
        "pcsx2" => {
            let root = if portable(exe) { Some(dir.clone()) } else { documents().map(|d| d.join("PCSX2")) };
            let Some(root) = root else { return session };
            let ini = root.join("inis").join("PCSX2.ini");
            if let Some(a) = account {
                let text = fs::read_to_string(&ini).unwrap_or_default();
                if may_sign_in(ini_value(&text, "Achievements", "Username"), a.user) {
                    keep(&ini, Some("Achievements"), &[("Enabled", "true"), ("Username", a.user), ("LoginTimestamp", &now().to_string())]);
                    // PCSX2 keeps the token apart, in secrets.ini.
                    keep(&root.join("inis").join("secrets.ini"), Some("Achievements"), &[("Token", a.token)]);
                }
            }
            session.edits = apply(&ini, Some("Achievements"), &[("Notifications", "false"), ("LeaderboardNotifications", "false"), ("SoundEffects", "false"), ("UnlockSound", "false")]);
            session.log = Some(root.join("logs").join("emulog.txt"));
            session.format = Some(Format::Pcsx2);
        }
        "dolphin" => {
            // Dolphin takes settings for one run on its command line: nothing in
            // the player's files changes. Its unlock pop-up is an on-screen message.
            let user = if portable(exe) {
                Some(dir.join("User"))
            } else {
                let roaming = std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join("Dolphin Emulator"));
                roaming.filter(|r| r.is_dir()).or_else(|| documents().map(|d| d.join("Dolphin Emulator")))
            };
            let Some(user) = user else { return session };
            if let Some(a) = account {
                let ini = user.join("Config").join("RetroAchievements.ini");
                let text = fs::read_to_string(&ini).unwrap_or_default();
                if may_sign_in(ini_value(&text, "Achievements", "Username"), a.user) {
                    keep(&ini, Some("Achievements"), &[("Enabled", "True"), ("Username", a.user), ("ApiToken", a.token)]);
                }
            }
            session.args = vec![
                "--config=Dolphin.Interface.OnScreenDisplayMessages=False".into(),
                "--config=Achievements.Achievements.SoundFeedback=False".into(),
                "--config=Logger.Options.WriteToFile=True".into(),
                "--config=Logger.Options.Verbosity=4".into(),
                "--config=Logger.Logs.RetroAchievements=True".into(),
            ];
            session.log = Some(user.join("Logs").join("dolphin.log"));
            session.format = Some(Format::RetroArch);
        }
        "ppsspp" => {
            // PPSSPP has no setting to hide its unlock pop-up (only where it
            // shows): its sound goes off, and its log comes to Cerberus.
            let beside = dir.join("memstick").join("PSP").join("SYSTEM").join("ppsspp.ini");
            let docs = documents().map(|d| d.join("PPSSPP").join("PSP").join("SYSTEM").join("ppsspp.ini"));
            let ini = if beside.is_file() || docs.as_ref().is_none_or(|d| !d.is_file()) { beside } else { docs.unwrap_or_default() };
            if let Some(a) = account {
                let text = fs::read_to_string(&ini).unwrap_or_default();
                if may_sign_in(ini_value(&text, "Achievements", "AchievementsUserName"), a.user) {
                    keep(&ini, Some("Achievements"), &[("AchievementsEnable", "True"), ("AchievementsUserName", a.user)]);
                }
            }
            session.edits = apply(&ini, Some("Achievements"), &[("AchievementsSoundEffects", "False")]);
            session.edits.extend(apply(&ini, Some("Log"), &[("AchievementsEnabled", "True"), ("AchievementsLevel", "4")]));
            let log = data.join("emulators").join("ppsspp-session.log");
            let _ = fs::remove_file(&log);
            session.args = vec!["--loglevel=4".into(), format!("--log={}", log.display())];
            session.log = Some(log);
            session.format = Some(Format::Ppsspp);
        }
        "flycast" => {
            // Its settings are always beside it. Signed in with the linked account
            // (unless another one is there), and its log comes to Cerberus.
            let cfg = dir.join("emu.cfg");
            if let Some(a) = account {
                let text = fs::read_to_string(&cfg).unwrap_or_default();
                if may_sign_in(ini_value(&text, "achievements", "UserName"), a.user) {
                    keep(&cfg, Some("achievements"), &[("Enabled", "yes"), ("UserName", a.user), ("Token", a.token)]);
                }
            }
            session.edits = apply(&cfg, Some("log"), &[("LogToFile", "1")]);
            session.log = Some(dir.join("flycast.log"));
            session.format = Some(Format::Flycast);
        }
        _ => {}
    }
    session.from = session.log.as_ref().and_then(|l| fs::metadata(l).ok()).map_or(0, |m| m.len());
    if !session.edits.is_empty() {
        write_pending(data, &Pending { edits: session.edits.clone(), pid: None, exe: Some(exe.to_path_buf()) });
    }
    session
}

/// Puts back what a session changed.
/// Puts the emulator's own settings back. What couldn't be put back (the
/// emulator still open, a file in use) stays listed, and is tried again the
/// next time a classic starts.
pub fn finish(data: &Path, session: &Session) {
    keep_left(data, undo_all(&session.edits));
}

fn keep_left(data: &Path, left: Vec<Edit>) {
    if left.is_empty() {
        let _ = fs::remove_file(pending_file(data));
    } else {
        // Tried again later, with no emulator to wait for any more.
        write_pending(data, &Pending { edits: left, ..Default::default() });
    }
}

/// Undoes the edits; returns the ones that couldn't be undone.
fn undo_all(edits: &[Edit]) -> Vec<Edit> {
    let mut files: Vec<&PathBuf> = edits.iter().map(|e| &e.file).collect();
    files.sort();
    files.dedup();
    let mut left = Vec::new();
    for file in files {
        let mine: Vec<&Edit> = edits.iter().filter(|e| &e.file == file).collect();
        let done = match fs::read_to_string(file) {
            Ok(mut text) => {
                for edit in &mine {
                    text = undo(&text, edit);
                }
                write_settings(file, &text).is_ok()
            }
            // The file is gone: nothing of ours is left in it.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
            Err(_) => false,
        };
        if !done {
            left.extend(mine.into_iter().cloned());
        }
    }
    left
}

/// A session Cerberus couldn't finish (it closed, or the PC turned off): its changes go back.
pub fn restore_pending(data: &Path) {
    match read_pending(data) {
        // The emulator of that session is still open (Cerberus restarted while
        // it ran): left as it is, put back once it closes.
        Some(Pending { pid: Some(pid), exe: Some(exe), .. }) if still_running(pid, &exe) => {}
        Some(pending) => keep_left(data, undo_all(&pending.edits)),
        None => {
            let _ = fs::remove_file(pending_file(data));
        }
    }
}

/// Reads what the log gained since `from`; returns the new lines and where it ends now.
/// A log that got shorter was started over: it's read from the start.
pub fn read_new(log: &Path, from: u64) -> (Vec<String>, u64) {
    let Ok(mut file) = fs::File::open(log) else { return (Vec::new(), from) };
    let len = file.metadata().map(|m| m.len()).unwrap_or(0);
    let start = if len < from { 0 } else { from };
    if len == start || file.seek(SeekFrom::Start(start)).is_err() {
        return (Vec::new(), len);
    }
    let mut bytes = Vec::new();
    if file.take(len - start).read_to_end(&mut bytes).is_err() {
        return (Vec::new(), start);
    }
    // Only whole lines; a line still being written waits for the next read.
    let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    let text = String::from_utf8_lossy(&bytes[..whole]);
    (text.lines().map(str::to_string).collect(), start + whole as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_wait_while_the_emulator_of_their_session_still_runs() {
        let data = tempfile::tempdir().unwrap();
        let cfg = data.path().join("retroarch.cfg");
        fs::write(&cfg, "cheevos_visibility_unlock = \"true\"\n").unwrap();
        let edits = apply(&cfg, None, &[("cheevos_visibility_unlock", "false")]);
        // This test's own process stands for an emulator still open.
        let me = std::env::current_exe().unwrap();
        write_pending(data.path(), &Pending { edits: edits.clone(), pid: Some(std::process::id()), exe: Some(me) });
        restore_pending(data.path());
        assert!(fs::read_to_string(&cfg).unwrap().contains("\"false\""), "not put back under a running emulator");
        assert!(pending_file(data.path()).exists());
        // Closed (a number no process has): put back.
        write_pending(data.path(), &Pending { edits, pid: Some(u32::MAX - 1), exe: Some(PathBuf::from("retroarch.exe")) });
        restore_pending(data.path());
        assert!(fs::read_to_string(&cfg).unwrap().contains("\"true\""));
        assert!(!pending_file(data.path()).exists());
    }

    #[test]
    fn a_pending_file_from_before_still_reads() {
        let data = tempfile::tempdir().unwrap();
        fs::create_dir_all(pending_file(data.path()).parent().unwrap()).unwrap();
        fs::write(pending_file(data.path()), "[]").unwrap();
        assert!(read_pending(data.path()).is_some_and(|p| p.edits.is_empty() && p.pid.is_none()));
    }

    #[test]
    fn forgetting_the_account_takes_our_token_out_of_each_emulator_and_leaves_the_players() {
        let dir = tempfile::tempdir().unwrap();
        // A portable PCSX2 with our token, and a portable Dolphin with the player's own.
        let pcsx2 = dir.path().join("pcsx2");
        fs::create_dir_all(pcsx2.join("inis")).unwrap();
        fs::write(pcsx2.join("portable.ini"), "").unwrap();
        fs::write(pcsx2.join("inis").join("secrets.ini"), "[Achievements]\nToken = OURS\n").unwrap();
        let dolphin = dir.path().join("dolphin");
        fs::create_dir_all(dolphin.join("User").join("Config")).unwrap();
        fs::write(dolphin.join("portable.txt"), "").unwrap();
        fs::write(dolphin.join("User").join("Config").join("RetroAchievements.ini"), "[Achievements]\nApiToken = THEIRS\n").unwrap();
        assert!(forget("pcsx2", &pcsx2.join("pcsx2-qt.exe"), "OURS"));
        assert!(!forget("dolphin", &dolphin.join("Dolphin.exe"), "OURS"));
        assert!(!fs::read_to_string(pcsx2.join("inis").join("secrets.ini")).unwrap().contains("OURS"));
        assert!(fs::read_to_string(dolphin.join("User").join("Config").join("RetroAchievements.ini")).unwrap().contains("THEIRS"));
    }

    #[test]
    fn a_settings_file_that_cant_be_read_is_never_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let ini = dir.path().join("settings.ini");
        // UTF-16 text (as some Windows tools save it): not readable as UTF-8.
        let mut utf16: Vec<u8> = vec![0xFF, 0xFE];
        utf16.extend("[Main]\r\nFoo = 1\r\n".encode_utf16().flat_map(|u| u.to_le_bytes()));
        fs::write(&ini, &utf16).unwrap();
        assert!(apply(&ini, Some("Cheevos"), &[("Notifications", "false")]).is_empty());
        keep(&ini, Some("Cheevos"), &[("Token", "")]);
        assert_eq!(fs::read(&ini).unwrap(), utf16, "the player's file is untouched");
    }

    #[test]
    fn settings_that_couldnt_be_put_back_are_tried_again_later() {
        let data = tempfile::tempdir().unwrap();
        let ini = data.path().join("PCSX2.ini");
        fs::write(&ini, "[Achievements]\nNotifications = true\n").unwrap();
        let session = Session { edits: apply(&ini, Some("Achievements"), &[("Notifications", "false")]), ..Session::default() };
        assert_eq!(session.edits.len(), 1);
        // The file can't be read now (as when it is in use, or saved in another encoding).
        fs::write(&ini, [0xFF, 0xFE, 0x5B, 0x00]).unwrap();
        finish(data.path(), &session);
        assert!(pending_file(data.path()).exists(), "kept to try again");
        assert_eq!(fs::read(&ini).unwrap(), [0xFF, 0xFE, 0x5B, 0x00], "and the file is left alone");
        fs::write(&ini, "[Achievements]\nNotifications = false\n").unwrap();
        restore_pending(data.path());
        assert!(fs::read_to_string(&ini).unwrap().contains("Notifications = true"), "put back on the next try");
        assert!(!pending_file(data.path()).exists());
    }

    #[test]
    fn unlocks_are_read_from_each_emulators_log() {
        let ra = parse(Format::RetroArch, "[INFO] [RCHEEVOS] Awarding achievement 12345: First Blood (Win a race)").unwrap();
        assert_eq!((ra.id, ra.title.as_str()), (12345, "First Blood"));
        let ds = parse(Format::DuckStation, "[  12.345] I(Achievements): Achievement 78910 (Wumpa Collector) for game 11 unlocked").unwrap();
        assert_eq!((ds.id, ds.title.as_str(), ds.game), (78910, "Wumpa Collector", Some(11)));
        let p2 = parse(Format::Pcsx2, "Achievements: Achievement Kamehameha (Wave) (4242) for game 77 unlocked").unwrap();
        assert_eq!((p2.id, p2.title.as_str(), p2.game), (4242, "Kamehameha (Wave)", Some(77)));
        // Seen in a real session: RetroAchievements' own warning.
        assert!(parse(Format::RetroArch, "[INFO] [RCHEEVOS] Awarding achievement 101000001: Warning: Unsupported Core").is_none());
        let pp = parse(Format::Ppsspp, "I[ACHIEVEMENTS]: Achievement unlocked: 'Prinny's Promise' (55501)").unwrap();
        assert_eq!((pp.id, pp.title.as_str()), (55501, "Prinny's Promise"));
        let fc = parse(Format::Flycast, "00:01:23 achievements.cpp:617 N[COMMON]: RA: Achievement Chao Garden (Rings) (31337) for game Sonic Adventure unlocked").unwrap();
        assert_eq!((fc.id, fc.title.as_str()), (31337, "Chao Garden (Rings)"));
        assert!(parse(Format::Flycast, "RA: Resetting runtime due to reset event").is_none());
        assert!(parse(Format::DuckStation, "Achievement 5 (x) for game 1 primed").is_none());
        assert!(parse(Format::RetroArch, "[RCHEEVOS]: Error awarding achievement 12: Speedy, retrying").is_none());
    }

    #[test]
    fn settings_change_for_the_session_and_go_back_after() {
        let dir = tempfile::tempdir().unwrap();
        let ini = dir.path().join("settings.ini");
        fs::write(&ini, "[Main]\nFoo = 1\n\n[Cheevos]\nEnabled = true\nNotifications = true\n\n[Logging]\nLogLevel = Info\n").unwrap();
        let edits = apply(&ini, Some("Cheevos"), &[("Notifications", "false"), ("SoundEffects", "false")]);
        let during = fs::read_to_string(&ini).unwrap();
        assert!(during.contains("Notifications = false") && during.contains("SoundEffects = false"));
        assert!(during.find("SoundEffects").unwrap() < during.find("[Logging]").unwrap(), "inside its section");
        assert_eq!(edits.len(), 2);
        undo_all(&edits);
        let after = fs::read_to_string(&ini).unwrap();
        assert!(after.contains("Notifications = true") && !after.contains("SoundEffects"), "{after}");
        assert!(after.contains("Foo = 1") && after.contains("LogLevel = Info"));
    }

    #[test]
    fn a_setting_the_player_changed_during_the_game_stays() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("retroarch.cfg");
        fs::write(&cfg, "video_fullscreen = \"true\"\ncheevos_visibility_unlock = \"true\"\n").unwrap();
        let edits = apply(&cfg, None, &[("cheevos_visibility_unlock", "false"), ("cheevos_unlock_sound_enable", "false")]);
        assert!(fs::read_to_string(&cfg).unwrap().contains("cheevos_visibility_unlock = \"false\""));
        // The player turned the sound on in RetroArch's menu while playing.
        let text = fs::read_to_string(&cfg).unwrap().replace("cheevos_unlock_sound_enable = \"false\"", "cheevos_unlock_sound_enable = \"true\"");
        fs::write(&cfg, text).unwrap();
        undo_all(&edits);
        let after = fs::read_to_string(&cfg).unwrap();
        assert!(after.contains("cheevos_visibility_unlock = \"true\"") && after.contains("cheevos_unlock_sound_enable = \"true\"") && after.contains("video_fullscreen"));
    }

    #[test]
    fn a_portable_emulator_skips_its_wizard_and_keeps_its_own_token() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("portable.txt"), "").unwrap();
        let exe = dir.path().join("duckstation-qt-x64-ReleaseLTCG.exe");
        skip_first_run_wizard("duckstation", &exe);
        let ini = dir.path().join("settings.ini");
        assert!(fs::read_to_string(&ini).unwrap().contains("SetupWizardIncomplete = false"));
        // DuckStation's own encrypted token stays; a plain one we left goes.
        fs::write(&ini, "[Cheevos]\nUsername = Player\nToken = ENCRYPTED\n").unwrap();
        let data = tempfile::tempdir().unwrap();
        let s = prepare(data.path(), "duckstation", &exe, Some(Account { user: "Player", token: "PLAIN" }), None);
        assert!(fs::read_to_string(&ini).unwrap().contains("Token = ENCRYPTED"));
        finish(data.path(), &s);
        fs::write(&ini, "[Cheevos]\nUsername = Player\nToken = PLAIN\n").unwrap();
        let s = prepare(data.path(), "duckstation", &exe, Some(Account { user: "Player", token: "PLAIN" }), None);
        assert!(!fs::read_to_string(&ini).unwrap().contains("PLAIN"));
        finish(data.path(), &s);
        // A wizard the player chose to see again isn't skipped.
        fs::write(&ini, "[Main]\nSetupWizardIncomplete = true\n").unwrap();
        skip_first_run_wizard("duckstation", &exe);
        assert!(fs::read_to_string(&ini).unwrap().contains("SetupWizardIncomplete = true"));
        let own = tempfile::tempdir().unwrap();
        skip_first_run_wizard("pcsx2", &own.path().join("pcsx2-qt.exe"));
        assert!(!own.path().join("inis").exists(), "a player's own install is left alone");
    }

    #[test]
    fn a_session_left_behind_is_undone_on_the_next_start() {
        let data = tempfile::tempdir().unwrap();
        let exe_dir = data.path().join("duck");
        fs::create_dir_all(&exe_dir).unwrap();
        fs::write(exe_dir.join("portable.txt"), "").unwrap();
        let exe = exe_dir.join("duckstation-qt-x64-ReleaseLTCG.exe");
        let s = prepare(data.path(), "duckstation", &exe, Some(Account { user: "Player", token: "TOKEN" }), None);
        let ini = fs::read_to_string(exe_dir.join("settings.ini")).unwrap();
        assert!(ini.contains("Notifications = false") && ini.contains("LogToFile = true") && !ini.contains("TOKEN"), "DuckStation signs in by itself");
        assert_eq!(s.log.as_deref(), Some(exe_dir.join("duckstation.log").as_path()));
        // Cerberus closed before the game did.
        restore_pending(data.path());
        let ini = fs::read_to_string(exe_dir.join("settings.ini")).unwrap();
        assert!(!ini.contains("Notifications = false") && !ini.contains("LogToFile"), "{ini}");
    }

    /// With copies of the player's real settings (the originals aren't touched):
    /// a session turns the pop-ups off, and finishing gives back the same file.
    /// `cargo test -p cerberus-launcher real_emulator_settings -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_emulator_settings() {
        let emulators = PathBuf::from(std::env::var("APPDATA").unwrap()).join("app.cerberus.launcher").join("emulators");
        let cases = [("retroarch", "RetroArch", "retroarch.cfg", "retroarch.exe", "cheevos_visibility_unlock = \"false\""), ("duckstation", "duckstation", "settings.ini", "duckstation-qt-x64-ReleaseLTCG.exe", "Notifications = false")];
        for (id, folder, file, exe, off) in cases {
            let Some(real) = fs::read_dir(emulators.join(folder)).ok().and_then(|_| {
                let direct = emulators.join(folder).join(file);
                direct.is_file().then_some(direct)
            }) else {
                println!("{id}: no {file} yet (never opened), skipped");
                continue;
            };
            let data = tempfile::tempdir().unwrap();
            let dir = data.path().join(folder);
            fs::create_dir_all(&dir).unwrap();
            fs::copy(&real, dir.join(file)).unwrap();
            fs::write(dir.join("portable.txt"), "").unwrap();
            let before = fs::read_to_string(dir.join(file)).unwrap();
            let session = prepare(data.path(), id, &dir.join(exe), None, None);
            let during = fs::read_to_string(dir.join(file)).unwrap();
            assert!(during.contains(off), "{id}: pop-ups not turned off");
            assert!(id != "retroarch" || during.contains("quit_on_close_content = \"1\""), "closing the game quits RetroArch");
            finish(data.path(), &session);
            let after = fs::read_to_string(dir.join(file)).unwrap();
            // Line endings aside (an emulator may write CRLF back): the same file.
            assert_eq!(after.replace("\r\n", "\n").trim_end(), before.replace("\r\n", "\n").trim_end(), "{id}: not the same after the session");
            println!("{id}: {} settings changed for the session, all back after ({} lines)", session.edits.len(), after.lines().count());
        }
    }

    #[test]
    fn dolphin_turns_its_messages_off_for_the_run_only() {
        let data = tempfile::tempdir().unwrap();
        let dir = data.path().join("dolphin");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("portable.txt"), "").unwrap();
        let s = prepare(data.path(), "dolphin", &dir.join("Dolphin.exe"), Some(Account { user: "Player", token: "TOKEN" }), None);
        assert!(s.edits.is_empty(), "no file of the player changes for the session");
        assert!(s.args.iter().any(|a| a == "--config=Dolphin.Interface.OnScreenDisplayMessages=False"));
        assert_eq!(s.log.as_deref(), Some(dir.join("User").join("Logs").join("dolphin.log").as_path()));
        let ra = fs::read_to_string(dir.join("User").join("Config").join("RetroAchievements.ini")).unwrap();
        assert!(ra.contains("Username = Player") && ra.contains("ApiToken = TOKEN"));
    }

    #[test]
    fn another_account_the_player_chose_is_kept() {
        assert!(may_sign_in(None, "Player") && may_sign_in(Some(String::new()), "Player") && may_sign_in(Some("player".into()), "Player"));
        assert!(!may_sign_in(Some("Someone".into()), "Player"));
    }

    #[test]
    fn the_log_is_read_a_whole_line_at_a_time() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("emu.log");
        fs::write(&log, "old line\n").unwrap();
        let from = fs::metadata(&log).unwrap().len();
        fs::write(&log, "old line\nnew one\nhalf").unwrap();
        let (lines, at) = read_new(&log, from);
        assert_eq!(lines, ["new one"]);
        fs::write(&log, "fresh\n").unwrap();
        assert_eq!(read_new(&log, at).0, ["fresh"], "a log started over is read from the start");
    }
}
