//! A copy of the player's own Cerberus data in one `.zip`, to keep or to carry
//! to another PC: the library and what they added to it (favorites,
//! collections, notes, custom art), play history, and settings.
//!
//! Keys and tokens never go into the copy. Restoring keeps this PC's keys,
//! folders and accounts, saves what's here first (in `before-restore-<time>`),
//! and only takes the files a copy can have, so a zip from elsewhere can't
//! write anything else.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use cerberus_shared::tr;
use serde_json::Value;

/// The files a copy holds, beside the data folder's `covers/` pictures.
const FILES: [&str; 9] = [
    "library.json",
    "favorites.json",
    "collections.json",
    "game-notes.json",
    "classics.json",
    "art.json",
    "sessions.jsonl",
    "trail.jsonl",
    "store-playtime.json",
];
const SETTINGS: &str = "settings.json";
/// The achievements seen (a consistent copy of the database): merged on a
/// restore, so nothing unlocked on either PC goes away.
const ACHIEVEMENTS: &str = "achievements.db";
const MARK: &str = "cerberus-backup.json";
/// Never written into a copy.
/// (The store accounts' refresh tokens too: a copy must never sign someone in.)
const SECRETS: [&str; 6] = ["steam_key", "ra_key", "ra_token", "steamgriddb_key", "epic_refresh", "xbox_refresh"];
/// Belong to this PC: a restore leaves them as they are.
/// (The store accounts signed in here stay too: a restore never swaps or signs out an account.)
const THIS_PC: [&str; 17] = [
    "steam_key", "steam_id", "ra_user", "ra_key", "ra_token", "steamgriddb_key", "recomps_dir", "rom_dirs", "cloud_dir", "retroarch", "monitor",
    "epic_user", "epic_refresh", "epic_id", "xbox_user", "xbox_refresh", "xbox_xuid",
];

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or_default()
}

/// A picture name from `covers/`, with nothing that could leave the folder.
fn plain_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', ':']) && !name.starts_with('.')
}

/// Writes the copy to `out`; returns how many files went in.
pub fn export(data: &Path, out: &Path) -> Result<usize, String> {
    // Written beside it and given its name only when whole: a cut (a full
    // disk, a USB drive pulled) never leaves a half copy that looks good.
    let folder = out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let temp = tempfile::Builder::new().prefix(".cerberus-").suffix(".tmp").tempfile_in(folder)
        .map_err(|e| tr!("Não foi possível criar a cópia: {}", e))?;
    let file = temp.as_file().try_clone().map_err(|e| tr!("Não foi possível criar a cópia: {}", e))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut count = 0;
    let mut put = |zip: &mut zip::ZipWriter<fs::File>, name: &str, bytes: &[u8]| -> Result<(), String> {
        zip.start_file(name, options).map_err(|e| e.to_string())?;
        zip.write_all(bytes).map_err(|e| e.to_string())?;
        count += 1;
        Ok(())
    };
    let mark = serde_json::json!({ "app": "Cerberus Launcher", "version": env!("CARGO_PKG_VERSION"), "made": now() });
    put(&mut zip, MARK, mark.to_string().as_bytes())?;
    for name in FILES {
        if let Ok(bytes) = fs::read(data.join(name)) {
            put(&mut zip, name, &bytes)?;
        }
    }
    if let Ok(text) = fs::read_to_string(data.join(SETTINGS)) {
        let mut settings: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        if let Some(map) = settings.as_object_mut() {
            for key in SECRETS {
                map.remove(key);
            }
        }
        put(&mut zip, SETTINGS, serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?.as_bytes())?;
    }
    if let Ok(entries) = fs::read_dir(data.join("covers")) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().is_file() && plain_name(&name)
                && let Ok(bytes) = fs::read(entry.path()) {
                    put(&mut zip, &format!("covers/{name}"), &bytes)?;
                }
        }
    }
    // Beside the copy being written, not in the data folder.
    let copy = out.with_extension("achievements.db");
    if crate::achievements::store::copy_to(data, &copy).is_ok() {
        if let Ok(bytes) = fs::read(&copy) {
            put(&mut zip, ACHIEVEMENTS, &bytes)?;
        }
        let _ = fs::remove_file(&copy);
    }
    zip.finish().map_err(|e| e.to_string())?.sync_all().map_err(|e| e.to_string())?;
    temp.persist(out).map_err(|e| tr!("Não foi possível criar a cópia: {}", e.error))?;
    // The mark doesn't count as one of the player's files.
    Ok(count - 1)
}

/// Where a copy waits, checked and unpacked, until Cerberus starts again.
fn staging(data: &Path) -> std::path::PathBuf {
    data.join("restore-staging")
}

fn pending_mark(data: &Path) -> std::path::PathBuf {
    data.join("restore-pending.json")
}

/// A file of a copy bigger than this is refused (a copy holds text and small pictures).
const MOST_PER_FILE: u64 = 256 * 1024 * 1024;

/// Checks a copy and unpacks it beside the data, to be put in place the next
/// time Cerberus starts (`apply_pending`), before anything reads the data: the
/// running app (its library in memory, the play-time counter) can't write over
/// it. Returns how many files the copy has.
pub fn stage(data: &Path, from: &Path) -> Result<usize, String> {
    let file = fs::File::open(from).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|_| tr!("Esse arquivo não é uma cópia do Cerberus.").to_string())?;
    if zip.by_name(MARK).is_err() {
        return Err(tr!("Esse arquivo não é uma cópia do Cerberus.").into());
    }
    let stage = staging(data);
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(stage.join("covers")).map_err(|e| e.to_string())?;
    let mut count = 0;
    let result = (|| -> Result<(), String> {
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().to_string();
            let target = if FILES.contains(&name.as_str()) || name == SETTINGS || name == ACHIEVEMENTS {
                stage.join(&name)
            } else if let Some(picture) = name.strip_prefix("covers/").filter(|n| plain_name(n)) {
                stage.join("covers").join(picture)
            } else {
                // The mark, or anything a copy doesn't have.
                continue;
            };
            if entry.size() > MOST_PER_FILE {
                return Err(tr!("A cópia tem um arquivo grande demais ({}): ela não parece ser do Cerberus.", name));
            }
            let mut bytes = Vec::new();
            entry.by_ref().take(MOST_PER_FILE + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
            if name == SETTINGS {
                // Checked now, so a broken copy is refused before the restart.
                merged_settings(data, &String::from_utf8_lossy(&bytes))?;
            }
            crate::state_file::write_bytes(&target, &bytes)?;
            count += 1;
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }
    crate::state_file::write_bytes(&pending_mark(data), now().to_string().as_bytes())?;
    Ok(count)
}

/// Puts a staged copy in place (called first thing when Cerberus starts).
/// What's here is kept first in `before-restore-<time>`; if that can't be
/// done, nothing is replaced. Play time is merged (the larger of the two for
/// each game), so hours played since the copy was made aren't lost.
/// `None` when no copy was waiting.
pub fn apply_pending(data: &Path) -> Option<Result<(usize, std::path::PathBuf), String>> {
    if !pending_mark(data).exists() {
        return None;
    }
    let result = apply(data);
    let _ = fs::remove_file(pending_mark(data));
    let _ = fs::remove_dir_all(staging(data));
    // A failed restore was put back as it was; its own `before` folder is not one to rotate others out for.
    if result.is_ok() {
        prune_before(data, 3);
    }
    Some(result)
}

fn apply(data: &Path) -> Result<(usize, std::path::PathBuf), String> {
    let stage = staging(data);
    let before = data.join(format!("before-restore-{}", now()));
    let mut replacing = false;
    let result = apply_into(data, &stage, &before, &mut replacing);
    // Half done (a file in use midway): what was here goes back, all of it. A
    // failure while `before` was still being made replaced nothing (and `before`
    // may be incomplete), so nothing is put back then.
    if result.is_err() && replacing {
        undo(data, &before);
    }
    result
}

/// Puts back what `apply_into` kept in `before`: its files copied over, and
/// the ones this PC didn't have before the restore removed.
fn undo(data: &Path, before: &Path) {
    let put_back = |kept: &Path, here: &Path| {
        if kept.exists() {
            if let Ok(bytes) = fs::read(kept) {
                let _ = crate::state_file::write_bytes(here, &bytes);
            }
        } else {
            let _ = fs::remove_file(here);
        }
    };
    for name in FILES.iter().chain([&SETTINGS]) {
        put_back(&before.join(name), &data.join(name));
    }
    for entry in fs::read_dir(data.join("covers")).into_iter().flatten().flatten() {
        put_back(&before.join("covers").join(entry.file_name()), &entry.path());
    }
    for entry in fs::read_dir(before.join("covers")).into_iter().flatten().flatten() {
        put_back(&entry.path(), &data.join("covers").join(entry.file_name()));
    }
}

fn apply_into(data: &Path, stage: &Path, before: &Path, replacing: &mut bool) -> Result<(usize, std::path::PathBuf), String> {
    // What's here now, kept before anything is replaced: all of it, or nothing is replaced.
    fs::create_dir_all(before.join("covers")).map_err(|e| e.to_string())?;
    for name in FILES.iter().chain([&SETTINGS]) {
        let here = data.join(name);
        if here.exists() {
            fs::copy(&here, before.join(name)).map_err(|e| tr!("Não foi possível guardar os dados atuais antes de trazer a cópia ({}): nada foi trocado.", e))?;
        }
    }
    for entry in fs::read_dir(data.join("covers")).into_iter().flatten().flatten() {
        fs::copy(entry.path(), before.join("covers").join(entry.file_name())).map_err(|e| tr!("Não foi possível guardar os dados atuais antes de trazer a cópia ({}): nada foi trocado.", e))?;
    }
    let incoming_achievements = stage.join(ACHIEVEMENTS);
    if incoming_achievements.exists() && data.join(ACHIEVEMENTS).exists() {
        crate::achievements::store::copy_to(data, &before.join(ACHIEVEMENTS)).map_err(|e| tr!("Não foi possível guardar os dados atuais antes de trazer a cópia ({}): nada foi trocado.", e))?;
    }
    *replacing = true;
    let mut count = 0;
    for name in FILES {
        let incoming = stage.join(name);
        if !incoming.exists() {
            continue;
        }
        if matches!(name, "store-playtime.json" | "classics.json") {
            merge_time(&data.join(name), &incoming)?;
        }
        if name == "library.json" {
            merge_library(&data.join(name), &incoming)?;
        }
        replace(&incoming, &data.join(name))?;
        count += 1;
    }
    if stage.join(SETTINGS).exists() {
        let text = fs::read_to_string(stage.join(SETTINGS)).map_err(|e| e.to_string())?;
        let settings = merged_settings(data, &text)?;
        crate::settings::save(data, &settings)?;
        count += 1;
    }
    fs::create_dir_all(data.join("covers")).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(stage.join("covers")).into_iter().flatten().flatten() {
        replace(&entry.path(), &data.join("covers").join(entry.file_name()))?;
        count += 1;
    }
    // Achievements are joined, not replaced: what either PC saw stays.
    if incoming_achievements.exists() {
        crate::achievements::store::merge_from(data, &incoming_achievements)?;
        count += 1;
    }
    Ok((count, before.to_path_buf()))
}

fn replace(from: &Path, to: &Path) -> Result<(), String> {
    let temp = to.with_extension("restoring");
    fs::copy(from, &temp).map_err(|e| e.to_string())?;
    fs::rename(&temp, to).map_err(|e| e.to_string())
}

/// Play time in the copy (`incoming`) merged with this PC's: for each game the
/// larger time and the latest day, written back into `incoming`.
fn merge_time(here: &Path, incoming: &Path) -> Result<(), String> {
    let read = |p: &Path| -> serde_json::Map<String, Value> { fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() };
    let mut theirs = read(incoming);
    for (game, mine) in read(here) {
        let num = |v: &Value, k: &str| v.get(k).and_then(Value::as_u64).unwrap_or(0);
        match theirs.get_mut(&game) {
            Some(other) if other.is_object() => {
                if let Some(obj) = other.as_object_mut() {
                    for key in ["seconds", "last"] {
                        let best = num(&mine, key).max(obj.get(key).and_then(Value::as_u64).unwrap_or(0));
                        obj.insert(key.into(), Value::from(best));
                    }
                }
            }
            _ => {
                theirs.insert(game, mine);
            }
        }
    }
    crate::state_file::write_bytes(incoming, serde_json::to_string_pretty(&theirs).map_err(|e| e.to_string())?.as_bytes())
}

/// The library from the copy, with each game's play time and last session the
/// larger of the two, and games added here since the copy kept (a recomp
/// installed after it is still on disk).
fn merge_library(here: &Path, incoming: &Path) -> Result<(), String> {
    let read = |p: &Path| -> Vec<Value> { fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default() };
    let mine = read(here);
    if mine.is_empty() {
        return Ok(());
    }
    let mut theirs = read(incoming);
    let id = |g: &Value| g.get("id").and_then(Value::as_str).map(str::to_string);
    for game in mine {
        let Some(game_id) = id(&game) else { continue };
        match theirs.iter_mut().find(|g| id(g).as_deref() == Some(&game_id)) {
            Some(other) => {
                if let Some(obj) = other.as_object_mut() {
                    for key in ["playtime_secs", "last_played"] {
                        let a = game.get(key).and_then(Value::as_u64);
                        let b = obj.get(key).and_then(Value::as_u64);
                        if let Some(best) = a.max(b) {
                            obj.insert(key.into(), Value::from(best));
                        }
                    }
                }
            }
            None => theirs.push(game),
        }
    }
    crate::state_file::write_bytes(incoming, serde_json::to_string_pretty(&theirs).map_err(|e| e.to_string())?.as_bytes())
}

/// Keeps only the newest `keep` `before-restore-*` folders.
fn prune_before(data: &Path, keep: usize) {
    let mut found: Vec<_> = fs::read_dir(data).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("before-restore-")).map(|e| e.path()).collect();
    found.sort();
    let extra = found.len().saturating_sub(keep);
    for old in found.into_iter().take(extra) {
        let _ = fs::remove_dir_all(old);
    }
}

/// Puts a copy back at once (staged, then applied); returns how many files came
/// from it and where the previous data was saved. The app uses `stage` and
/// applies it when it starts again.
#[cfg(test)]
pub fn restore(data: &Path, from: &Path) -> Result<(usize, std::path::PathBuf), String> {
    stage(data, from)?;
    apply_pending(data).unwrap_or_else(|| Err(tr!("Esse arquivo não é uma cópia do Cerberus.").into()))
}

/// The copy's settings, with this PC's keys, accounts and folders kept.
fn merged_settings(data: &Path, text: &str) -> Result<crate::settings::Settings, String> {
    let mut incoming: Value = serde_json::from_str(text).map_err(|_| tr!("As configurações da cópia estão corrompidas.").to_string())?;
    let current: Value = fs::read_to_string(data.join(SETTINGS)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let Some(map) = incoming.as_object_mut() else { return Err(tr!("As configurações da cópia estão corrompidas.").into()) };
    for key in THIS_PC {
        match current.get(key) {
            Some(v) => {
                map.insert(key.to_string(), v.clone());
            }
            None => {
                map.remove(key);
            }
        }
    }
    // Checked against the app's own settings before it's written.
    serde_json::from_value(incoming).map_err(|_| tr!("As configurações da cópia estão corrompidas.").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This PC's real data, exported to a temporary folder (nothing in the data folder changes).
    /// `cargo test -p cerberus-launcher real_export -- --ignored --nocapture`
    #[test]
    #[ignore = "reads this PC's Cerberus data"]
    fn real_export_carries_the_achievements() {
        let data = std::path::PathBuf::from(std::env::var("APPDATA").unwrap()).join("app.cerberus.launcher");
        let out = tempfile::tempdir().unwrap();
        let zip_path = out.path().join("copy.zip");
        let files = export(&data, &zip_path).unwrap();
        let zip = zip::ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
        let db = zip.file_names().any(|n| n == ACHIEVEMENTS);
        println!("{files} files, achievements in the copy: {db}, {} KB", fs::metadata(&zip_path).unwrap().len() / 1024);
        assert!(db);
        assert!(!data.join("achievements-export.db").exists());
    }

    #[test]
    fn achievements_travel_in_the_copy_and_are_joined_not_replaced() {
        use crate::achievements::store::{Scope, Store};
        use cerberus_shared::AchievementSource;
        let unlock = |id: &str| cerberus_shared::Achievement {
            id: id.into(), name: id.into(), description: String::new(), icon: None, icon_locked: None, hidden: false,
            unlocked_at: Some(1_700_000_000), hardcore_at: None, points: 0, rarity: None,
        };
        let scope = Scope::new(AchievementSource::Epic, "player");
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), "library.json", "[]");
        Store::open(old_pc.path()).unwrap().keep_unlocks(&scope, "game", &[unlock("from-old-pc")]);
        let zip = old_pc.path().join("copy.zip");
        export(old_pc.path(), &zip).unwrap();

        let here = tempfile::tempdir().unwrap();
        write(here.path(), "library.json", "[]");
        Store::open(here.path()).unwrap().keep_unlocks(&scope, "game", &[unlock("from-this-pc")]);
        stage(here.path(), &zip).unwrap();
        let (_, before) = apply_pending(here.path()).unwrap().unwrap();
        let ids: std::collections::BTreeSet<String> = Store::open(here.path()).unwrap().recent(&[scope], 10).into_iter().map(|r| r.achievement.id).collect();
        assert!(ids.contains("from-old-pc") && ids.contains("from-this-pc"), "{ids:?}");
        assert!(before.join(ACHIEVEMENTS).exists(), "this PC's database kept first");
    }

    #[test]
    fn a_restore_that_fails_midway_puts_everything_back() {
        use crate::achievements::store::{Scope, Store};
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), "library.json", r#"[{"id":"from-copy"}]"#);
        write(old_pc.path(), "collections.json", r#"{"collections":[]}"#);
        Store::open(old_pc.path()).unwrap().keep_unlocks(&Scope::new(cerberus_shared::AchievementSource::Epic, "p"), "g", &[]);
        let zip = old_pc.path().join("copy.zip");
        export(old_pc.path(), &zip).unwrap();

        let here = tempfile::tempdir().unwrap();
        write(here.path(), "library.json", r#"[{"id":"mine"}]"#);
        Store::open(here.path()).unwrap();
        stage(here.path(), &zip).unwrap();
        // The copy's achievements can't be read: the last step fails after the files were replaced.
        fs::write(staging(here.path()).join(ACHIEVEMENTS), b"not a database").unwrap();
        assert!(apply_pending(here.path()).unwrap().is_err());
        assert_eq!(fs::read_to_string(here.path().join("library.json")).unwrap(), r#"[{"id":"mine"}]"#, "this PC's library is back");
        assert!(!here.path().join("collections.json").exists(), "a file only the copy had is gone again");
    }

    #[test]
    fn a_copy_keeps_recomp_hours_played_since_and_games_added_after_it() {
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), "library.json", r#"[{"id":"recomp:a","playtime_secs":100,"last_played":10,"note":"copy"}]"#);
        let zip = old_pc.path().join("copy.zip");
        export(old_pc.path(), &zip).unwrap();

        let here = tempfile::tempdir().unwrap();
        write(here.path(), "library.json", r#"[{"id":"recomp:a","playtime_secs":900,"last_played":50},{"id":"recomp:b","playtime_secs":5}]"#);
        stage(here.path(), &zip).unwrap();
        apply_pending(here.path()).unwrap().unwrap();
        let games: Vec<Value> = serde_json::from_str(&fs::read_to_string(here.path().join("library.json")).unwrap()).unwrap();
        let a = games.iter().find(|g| g["id"] == "recomp:a").unwrap();
        assert_eq!((a["playtime_secs"].as_u64(), a["last_played"].as_u64()), (Some(900), Some(50)), "hours played since the copy stay");
        assert_eq!(a["note"], "copy", "the rest comes from the copy");
        assert!(games.iter().any(|g| g["id"] == "recomp:b"), "a game added after the copy stays");
    }

    #[test]
    fn a_staged_copy_waits_for_the_restart_and_keeps_the_hours_played_since() {
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), "library.json", "[]");
        write(old_pc.path(), "store-playtime.json", r#"{"steam:1":{"seconds":100,"last":10},"steam:2":{"seconds":50,"last":5}}"#);
        let zip = old_pc.path().join("copy.zip");
        export(old_pc.path(), &zip).unwrap();

        let here = tempfile::tempdir().unwrap();
        write(here.path(), "library.json", r#"[{"x":1}]"#);
        write(here.path(), "store-playtime.json", r#"{"steam:1":{"seconds":900,"last":99}}"#);
        stage(here.path(), &zip).unwrap();
        // Nothing replaced while the app runs.
        assert_eq!(fs::read_to_string(here.path().join("library.json")).unwrap(), r#"[{"x":1}]"#);
        let (_, before) = apply_pending(here.path()).unwrap().unwrap();
        assert_eq!(fs::read_to_string(here.path().join("library.json")).unwrap(), "[]");
        assert_eq!(fs::read_to_string(before.join("library.json")).unwrap(), r#"[{"x":1}]"#);
        let time: Value = serde_json::from_str(&fs::read_to_string(here.path().join("store-playtime.json")).unwrap()).unwrap();
        assert_eq!(time["steam:1"]["seconds"], 900, "this PC's larger time stays");
        assert_eq!(time["steam:1"]["last"], 99);
        assert_eq!(time["steam:2"]["seconds"], 50, "the copy's games come in");
        assert!(apply_pending(here.path()).is_none(), "applied once");
    }

    fn write(dir: &Path, name: &str, text: &str) {
        fs::write(dir.join(name), text).unwrap();
    }

    #[test]
    fn a_copy_leaves_keys_out_and_a_restore_keeps_this_pcs() {
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), "favorites.json", r#"["steam:1"]"#);
        write(old_pc.path(), "trail.jsonl", "{\"a\":1}\n");
        write(old_pc.path(), SETTINGS, r#"{"steam_key":"SECRET","ra_token":"TOKEN","start_page":"library","recomps_dir":"D:\\old"}"#);
        fs::create_dir_all(old_pc.path().join("covers")).unwrap();
        write(&old_pc.path().join("covers"), "steam_1-cover.jpg", "jpg");
        let zip = old_pc.path().join("copy.zip");
        assert_eq!(export(old_pc.path(), &zip).unwrap(), 4);
        let mut text = String::new();
        let mut archive = zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap();
        archive.by_name(SETTINGS).unwrap().read_to_string(&mut text).unwrap();
        assert!(!text.contains("SECRET") && !text.contains("TOKEN"), "{text}");

        let new_pc = tempfile::tempdir().unwrap();
        write(new_pc.path(), SETTINGS, r#"{"steam_key":"MINE","recomps_dir":"E:\\new"}"#);
        write(new_pc.path(), "favorites.json", r#"["epic:x"]"#);
        let (count, before) = restore(new_pc.path(), &zip).unwrap();
        assert_eq!(count, 4);
        assert_eq!(fs::read_to_string(new_pc.path().join("favorites.json")).unwrap(), r#"["steam:1"]"#);
        assert_eq!(fs::read_to_string(before.join("favorites.json")).unwrap(), r#"["epic:x"]"#, "what was here is kept");
        assert!(new_pc.path().join("covers").join("steam_1-cover.jpg").exists());
        let settings = crate::settings::load(new_pc.path());
        assert_eq!(settings.steam_key.as_deref(), Some("MINE"));
        assert_eq!(settings.recomps_dir.as_deref(), Some(Path::new("E:\\new")));
        assert_eq!(settings.start_page, "library", "choices come from the copy");
        assert!(settings.ra_token.is_none());
    }

    #[test]
    fn store_accounts_never_go_into_a_copy_nor_change_on_restore() {
        let old_pc = tempfile::tempdir().unwrap();
        write(old_pc.path(), SETTINGS, r#"{"epic_user":"Old","epic_refresh":"EPIC-TOKEN","xbox_user":"OldTag","xbox_refresh":"XBOX-TOKEN","start_page":"library"}"#);
        let zip = old_pc.path().join("copy.zip");
        export(old_pc.path(), &zip).unwrap();
        let mut text = String::new();
        zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap().by_name(SETTINGS).unwrap().read_to_string(&mut text).unwrap();
        assert!(!text.contains("EPIC-TOKEN") && !text.contains("XBOX-TOKEN"), "{text}");

        // A PC signed in to other accounts keeps them; one signed out stays signed out.
        let new_pc = tempfile::tempdir().unwrap();
        write(new_pc.path(), SETTINGS, r#"{"epic_user":"Mine","epic_refresh":"MY-TOKEN"}"#);
        restore(new_pc.path(), &zip).unwrap();
        let settings = crate::settings::load(new_pc.path());
        assert_eq!((settings.epic_user.as_deref(), settings.epic_refresh.as_deref()), (Some("Mine"), Some("MY-TOKEN")));
        assert!(settings.xbox_user.is_none() && settings.xbox_refresh.is_none(), "no account appears from a copy");
        assert_eq!(settings.start_page, "library");
    }

    /// With the real data folder (read only): its copy, put back into an empty
    /// folder, has the same files, and no key.
    /// `cargo test -p cerberus-launcher real_backup -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_backup() {
        let real = std::path::PathBuf::from(std::env::var("APPDATA").unwrap()).join("app.cerberus.launcher");
        let out = tempfile::tempdir().unwrap();
        let zip = out.path().join("copy.zip");
        let count = export(&real, &zip).unwrap();
        println!("{count} files, {} KB", fs::metadata(&zip).unwrap().len() / 1024);
        let mut text = String::new();
        zip::ZipArchive::new(fs::File::open(&zip).unwrap()).unwrap().by_name(SETTINGS).unwrap().read_to_string(&mut text).unwrap();
        for key in SECRETS {
            assert!(!text.contains(&format!("\"{key}\"")), "{key} went into the copy");
        }
        let fresh = out.path().join("fresh");
        fs::create_dir_all(&fresh).unwrap();
        let (back, _) = restore(&fresh, &zip).unwrap();
        assert_eq!(back, count);
        for name in FILES {
            if matches!(name, "store-playtime.json" | "classics.json") {
                // Merged play time is written again: the same values, maybe in another order.
                let parse = |p: std::path::PathBuf| fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
                assert_eq!(parse(real.join(name)), parse(fresh.join(name)), "{name}");
                continue;
            }
            let a = fs::read(real.join(name)).ok();
            assert_eq!(a, fs::read(fresh.join(name)).ok(), "{name}");
        }
        let settings = crate::settings::load(&fresh);
        assert!(settings.steam_key.is_none() && settings.ra_token.is_none(), "an empty PC gets no keys");
        assert!(settings.epic_refresh.is_none() && settings.xbox_refresh.is_none(), "an empty PC gets no store account");
        println!("restored {back} files, the same as the originals");
    }

    #[test]
    fn a_zip_that_isnt_a_copy_or_reaches_out_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("plain.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&plain).unwrap());
        zip.start_file("library.json", zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(b"[]").unwrap();
        zip.finish().unwrap();
        assert!(restore(dir.path(), &plain).is_err(), "no mark, not a copy");

        let sly = dir.path().join("sly.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&sly).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        zip.start_file(MARK, o).unwrap();
        zip.write_all(b"{}").unwrap();
        zip.start_file("covers/../../evil.txt", o).unwrap();
        zip.write_all(b"x").unwrap();
        zip.start_file("other.exe", o).unwrap();
        zip.write_all(b"x").unwrap();
        zip.finish().unwrap();
        let data = dir.path().join("data");
        fs::create_dir_all(&data).unwrap();
        let (count, _) = restore(&data, &sly).unwrap();
        assert_eq!(count, 0);
        assert!(!dir.path().join("evil.txt").exists() && !data.join("other.exe").exists());
    }
}
