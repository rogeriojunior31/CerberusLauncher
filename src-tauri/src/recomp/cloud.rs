//! A local marker records which synced folder a backup was made for.
use cerberus_shared::tr;
use std::{fs, io, path::{Path, PathBuf}};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use super::Folders;

pub(super) fn queue(archive: &Path, destination: &Path) -> io::Result<()> {
    let parent = archive.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let marker = NamedTempFile::new_in(parent)?;
    serde_json::to_writer(marker.as_file(), destination)?;
    marker.as_file().sync_all()?;
    marker.persist(archive.with_extension("upload"))?;
    Ok(())
}

fn entries(dir: &Path) -> io::Result<impl Iterator<Item = io::Result<fs::DirEntry>>> {
    let list = match fs::read_dir(dir) {
        Ok(entries) => Some(entries),
        Err(e) if e.kind() == io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    Ok(list.into_iter().flatten())
}

/// A copy on its way into a synced folder. Written there (a rename is only
/// whole within one folder) under a name every PC knows as ours.
const PARTIAL_PREFIX: &str = ".cerberus-";
const PARTIAL_SUFFIX: &str = ".part";
/// A partial copy this old was left by a Cerberus that stopped (a crash, a power
/// cut) on some PC: no save upload takes that long.
const PARTIAL_STALE: std::time::Duration = std::time::Duration::from_secs(6 * 60 * 60);

pub(super) fn stage(mut source: impl io::Read, dir: &Path) -> io::Result<NamedTempFile> {
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::Builder::new().prefix(PARTIAL_PREFIX).suffix(PARTIAL_SUFFIX).tempfile_in(dir)?;
    io::copy(&mut source, temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    Ok(temp)
}

fn digest(file: &Path) -> io::Result<[u8; 32]> {
    let mut hash = Sha256::new();
    io::copy(&mut fs::File::open(file)?, &mut hash)?;
    Ok(hash.finalize().into())
}

pub(super) fn publish(temp: NamedTempFile, target: &Path) -> io::Result<()> {
    match temp.persist_noclobber(target) {
        Ok(_) => Ok(()),
        // A restart after publishing, or another retry in flight.
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
            if digest(target)? == digest(e.file.path())? { Ok(()) } else { Err(e.error) }
        }
        Err(e) => Err(e.error),
    }
}

/// Partial copies left in a synced folder by a Cerberus that never finished:
/// otherwise they stay there, and on every PC, for good.
fn sweep_partials(dir: &Path, older_than: std::time::Duration) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with(PARTIAL_PREFIX) && name.ends_with(PARTIAL_SUFFIX)) {
            continue;
        }
        let age = entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if age.is_some_and(|age| age > older_than) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn send(archive: &Path, root: &Path, destination: &Path, folders: &Folders) -> io::Result<()> {
    // A missing sync root can be an unmounted drive.
    if !root.is_dir() { return Err(io::ErrorKind::NotFound.into()); }
    let name = archive.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    sweep_partials(destination, PARTIAL_STALE);
    let temp = stage(fs::File::open(archive)?, destination)?;
    // Disabling or switching sync while the copy ran cancels its publication.
    // Only checked here, not held: the publication below is I/O in a folder
    // that can be slow (a network drive, OneDrive), and choosing another
    // folder in Settings waits for this lock.
    let current = folders.cloud.read().unwrap_or_else(|p| p.into_inner()).as_deref() == Some(root);
    if current {
        publish(temp, &destination.join(name))?;
        super::saves::prune_cloud(destination, &name.to_string_lossy());
        // Sent: this is now the version this PC and the cloud agree on.
        if let (Some(print), Some(backups)) = (super::saves::fingerprint_in(archive), archive.parent()) {
            super::saves::set_anchor(backups, destination, &print);
        }
        match fs::remove_file(archive.with_extension("upload")) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            result => result?,
        }
    }
    Ok(())
}

fn pending(backups: &Path, destination: &Path) -> io::Result<Vec<PathBuf>> {
    let mut pending = Vec::new();
    for file in entries(backups)? {
        let marker = file?.path();
        if marker.extension().is_none_or(|ext| ext != "upload") { continue; }
        let receipt = match fs::File::open(&marker) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue, // Another retry finished.
            Err(e) => return Err(e),
        };
        // A damaged marker (power cut, a sync tool) is skipped, not a reason to stop every other upload.
        let Ok(queued) = serde_json::from_reader::<_, PathBuf>(receipt) else {
            eprintln!("cloud: unreadable upload marker {}", marker.display());
            continue;
        };
        let archive = marker.with_extension("zip");
        if !archive.try_exists()? {
            // Its copy is gone (removed by hand): nothing left to send. A new
            // marker is written just before its copy takes its name, so only an old one goes.
            let age = fs::metadata(&marker).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
            if age.is_some_and(|age| age > PARTIAL_STALE) {
                let _ = fs::remove_file(&marker);
            }
            continue;
        }
        if same_folder(&queued, destination) {
            pending.push(archive);
        } else {
            // Made for a cloud folder that isn't the one chosen now: it will never go
            // there, and the next copy goes to the new one. The local copy stays.
            let _ = fs::remove_file(&marker);
        }
    }
    Ok(pending)
}

fn same_folder(a: &Path, b: &Path) -> bool {
    // The same folder however it was spelled: `/` or `\`, a slash at the end, letter case (Windows).
    let key = |p: &Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
    key(a) == key(b)
}

pub(super) fn retry_game(folders: &Folders, id: &str) -> Result<(), String> {
    let root = folders.cloud.read().unwrap_or_else(|p| p.into_inner()).clone();
    let Some(root) = root else { return Ok(()) };
    let destination = root.join("Cerberus Saves").join(id);
    let mut result = Ok(());
    let mut archives = pending(&folders.backups_dir(id), &destination)
        .map_err(|e| tr!("Não foi possível ler os envios pendentes de {}: {}", id, e))?;
    // Oldest first: the last one sent (the newest) is the one agreed on.
    archives.sort();
    for archive in archives {
        if let Err(e) = send(&archive, &root, &destination, folders) {
            result = Err(tr!("Backup local guardado. Falha ao enviar para {0}: {1}", destination.display(), e));
        }
    }
    result
}

fn games(folders: &Folders) -> io::Result<Vec<String>> {
    let mut games = Vec::new();
    for entry in entries(&folders.saves)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && let Ok(id) = entry.file_name().into_string() {
            games.push(id);
        }
    }
    Ok(games)
}

pub(crate) fn pending_count(folders: &Folders) -> usize {
    let root = folders.cloud.read().unwrap_or_else(|p| p.into_inner()).clone();
    let Some(root) = root else { return 0 };
    let Ok(games) = games(folders) else { return 0 };
    games.iter().filter_map(|id| pending(&folders.backups_dir(id), &root.join("Cerberus Saves").join(id)).ok())
        .map(|archives| archives.len()).sum()
}

pub(crate) fn retry(folders: &Folders) -> Result<(), String> {
    if folders.cloud.read().unwrap_or_else(|p| p.into_inner()).is_none() { return Ok(()); }
    let mut result = Ok(());
    for id in games(folders).map_err(|e| tr!("Não foi possível consultar a pasta de backups: {}", e))? {
        if let Err(e) = retry_game(folders, &id) { result = Err(e); }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn partial_copies_are_hidden_and_name_collisions_preserve_both_versions() {
        struct Disconnected;
        impl Read for Disconnected {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let interrupted = (&b"partial"[..]).chain(Disconnected);
        assert!(stage(interrupted, dir.path()).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
        let target = dir.path().join("test.zip");
        publish(stage(&b"complete"[..], dir.path()).unwrap(), &target).unwrap();
        publish(stage(&b"complete"[..], dir.path()).unwrap(), &target).unwrap();
        assert!(publish(stage(&b"other"[..], dir.path()).unwrap(), &target).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"complete");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_partial_copy_left_by_a_crash_is_swept_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        // A Cerberus killed mid-copy never runs the temp file's cleanup.
        let left = stage(&b"half"[..], dir.path()).unwrap().into_temp_path().keep().unwrap();
        let name = left.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with(PARTIAL_PREFIX) && name.ends_with(PARTIAL_SUFFIX), "{name}");
        fs::write(dir.path().join("1-desktop.zip"), b"a backup").unwrap();
        fs::write(dir.path().join(".cerberus-notes.txt"), b"not ours to sweep").unwrap();
        sweep_partials(dir.path(), std::time::Duration::from_secs(3600));
        assert!(left.exists(), "one being written right now stays");
        sweep_partials(dir.path(), std::time::Duration::ZERO);
        assert!(!left.exists());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn uploads_queued_for_another_cloud_folder_are_dropped_not_their_copies() {
        let backups = tempfile::tempdir().unwrap();
        let (now, before) = (Path::new(r"D:\OneDrive\Cerberus Saves\zelda"), Path::new(r"E:\Dropbox\Cerberus Saves\zelda"));
        for (name, destination) in [("1-a.zip", before), ("2-b.zip", now)] {
            let archive = backups.path().join(name);
            fs::write(&archive, b"zip").unwrap();
            queue(&archive, destination).unwrap();
        }
        // Spelled another way, still the folder chosen now.
        let found = pending(backups.path(), Path::new("d:/onedrive/Cerberus Saves/zelda/")).unwrap();
        assert_eq!(found, vec![backups.path().join("2-b.zip")]);
        assert!(!backups.path().join("1-a.upload").exists(), "never sent there now");
        assert!(backups.path().join("1-a.zip").exists(), "the local copy stays");
        assert!(backups.path().join("2-b.upload").exists());
    }
}
