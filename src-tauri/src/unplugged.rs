//! Store games installed on a drive that isn't connected now.
//!
//! Steam's and the Xbox app's own records of a game are on the drive it's
//! installed on, so with the drive unplugged (or a network share offline) a
//! scan finds nothing and the game would vanish, or show as "Install" and be
//! downloaded all over again. Like Playnite, which never drops a game from the
//! library on its own, Cerberus remembers the store games it saw installed and,
//! while their drive is missing, keeps them in the list marked unavailable.
//! A game whose folder is gone from a drive that *is* there was uninstalled:
//! it's forgotten.

use std::path::Path;

use cerberus_shared::{Game, NextStep, Source};

fn file(data: &Path) -> std::path::PathBuf {
    data.join("cache").join("store-installs.json")
}

/// Adds to `found` (this scan's store games) the ones remembered from before
/// that are on a drive not connected now, and remembers this scan's.
pub fn fill(data: &Path, found: &mut Vec<Game>) {
    let remembered: Vec<Game> = crate::state_file::load_or_default(&file(data));
    let before = serde_json::to_value(&remembered).ok();
    // Remembered as installed (a store that already says "unavailable" too, as Epic does).
    let mut kept: Vec<Game> = found
        .iter()
        .filter(|g| is_store(g) && !g.install_dir.is_empty() && matches!(g.next_step, NextStep::Play | NextStep::Unavailable { .. }))
        .cloned()
        .map(|mut g| {
            g.next_step = NextStep::Play;
            g
        })
        .collect();
    for mut game in remembered {
        if found.iter().any(|g| g.id == game.id) {
            continue;
        }
        let Some(drive) = crate::disk::missing_root(Path::new(&game.install_dir)) else {
            // Its drive is here and the scan didn't find it: uninstalled.
            continue;
        };
        kept.push(game.clone());
        // A picture on that drive too (the Xbox app's) can't show: the store's own address does.
        let away = |p: &Option<String>| p.as_deref().is_some_and(|p| crate::disk::missing_root(Path::new(p)).is_some());
        if away(&game.cover_path) {
            game.cover_path = None;
        }
        if away(&game.hero_path) {
            game.hero_path = None;
        }
        game.next_step = NextStep::Unavailable { reason: crate::disk::not_connected(&drive) };
        found.push(game);
    }
    // Listed every few seconds while the library is open: written only when it changed.
    if serde_json::to_value(&kept).ok() != before {
        let _ = crate::state_file::save(&file(data), &kept);
    }
}

fn is_store(game: &Game) -> bool {
    matches!(game.source, Source::Steam { .. } | Source::Epic { .. } | Source::Xbox { .. })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn game(id: &str, dir: &str) -> Game {
        let mut g: Game = serde_json::from_value(serde_json::json!({"id": id, "name": id, "install_dir": dir, "source": {"kind": "steam", "app_id": 1}})).unwrap();
        g.next_step = NextStep::Play;
        g
    }

    #[test]
    fn a_game_on_an_unplugged_drive_stays_and_an_uninstalled_one_goes() {
        let data = tempfile::tempdir().unwrap();
        let free = ('D'..='Z').rev().find(|l| !Path::new(&format!("{l}:\\")).exists()).expect("a free drive letter");
        let here = data.path().join("Games").join("here");
        let away = format!("{free}:\\Games\\away");
        // First scan: both installed (the external drive was plugged in then).
        let mut first = vec![game("steam:1", &here.to_string_lossy()), game("steam:2", &away)];
        fill(data.path(), &mut first);
        assert_eq!(first.len(), 2);
        // Now: neither found. One's drive is gone, the other was uninstalled.
        let mut now = Vec::new();
        fill(data.path(), &mut now);
        assert_eq!(now.len(), 1);
        assert_eq!(now[0].id, "steam:2");
        assert!(matches!(&now[0].next_step, NextStep::Unavailable { reason } if reason.contains(&format!("{free}:"))));
        // Still remembered while its drive is away; a found copy wins.
        let mut again = vec![game("steam:2", &away)];
        fill(data.path(), &mut again);
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].next_step, NextStep::Play);
    }
}
