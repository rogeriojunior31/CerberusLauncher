//! A PlayStation `PARAM.SFO` (PS3, PS4, PS Vita, PSP): the game's name, id and
//! kind (game, patch, add-on), as key and value pairs.

use std::collections::HashMap;
use std::path::Path;

/// Every field, text or number (numbers as decimal text). Nothing when it isn't an SFO.
pub fn fields(bytes: &[u8]) -> HashMap<String, String> {
    read(bytes).unwrap_or_default()
}

fn read(bytes: &[u8]) -> Option<HashMap<String, String>> {
    let u32_at = |at: usize| -> Option<usize> { Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize) };
    let u16_at = |at: usize| -> Option<usize> { Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?) as usize) };
    if bytes.get(..4)? != b"\0PSF" {
        return None;
    }
    let (keys, data, count) = (u32_at(8)?, u32_at(12)?, u32_at(16)?);
    let mut out = HashMap::new();
    for i in 0..count.min(256) {
        let entry = 20 + i * 16;
        let key_at = keys.checked_add(u16_at(entry)?)?;
        let key_end = bytes.get(key_at..)?.iter().position(|b| *b == 0)? + key_at;
        let key = String::from_utf8_lossy(&bytes[key_at..key_end]).into_owned();
        let (format, len, at) = (u16_at(entry + 2)?, u32_at(entry + 4)?, data.checked_add(u32_at(entry + 12)?)?);
        let Some(raw) = bytes.get(at..at.saturating_add(len)) else { continue };
        let value = match format {
            // 32-bit number.
            0x0404 => u32::from_le_bytes(raw.get(..4).and_then(|r| r.try_into().ok()).unwrap_or_default()).to_string(),
            // Text, with or without its closing zero.
            _ => String::from_utf8_lossy(raw).trim_end_matches('\0').trim().to_string(),
        };
        out.insert(key, value);
    }
    Some(out)
}

/// The fields of the SFO at `path`, matching its parts' names in any case.
pub fn at(dir: &Path, parts: &[&str]) -> Option<HashMap<String, String>> {
    let mut at = dir.to_path_buf();
    for part in parts {
        at = std::fs::read_dir(&at).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part))?.path();
    }
    read(&std::fs::read(at).ok()?)
}

#[cfg(test)]
pub(crate) fn build(entries: &[(&str, &str)]) -> Vec<u8> {
    let count = entries.len();
    let keys_at = 20 + count * 16;
    let mut keys = Vec::new();
    let mut data = Vec::new();
    let mut index = Vec::new();
    for (k, v) in entries {
        let value = [v.as_bytes(), b"\0"].concat();
        index.extend_from_slice(&(keys.len() as u16).to_le_bytes());
        index.extend_from_slice(&0x0204u16.to_le_bytes());
        index.extend_from_slice(&(value.len() as u32).to_le_bytes());
        index.extend_from_slice(&(value.len() as u32).to_le_bytes());
        index.extend_from_slice(&(data.len() as u32).to_le_bytes());
        keys.extend_from_slice(k.as_bytes());
        keys.push(0);
        data.extend_from_slice(&value);
    }
    while keys.len() % 4 != 0 {
        keys.push(0);
    }
    let mut out = b"\0PSF\x01\x01\0\0".to_vec();
    out.extend_from_slice(&(keys_at as u32).to_le_bytes());
    out.extend_from_slice(&((keys_at + keys.len()) as u32).to_le_bytes());
    out.extend_from_slice(&(count as u32).to_le_bytes());
    out.extend(index);
    out.extend(keys);
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_text_field() {
        let sfo = build(&[("CATEGORY", "DG"), ("TITLE", "Demon's Souls"), ("TITLE_ID", "BLUS30443")]);
        let f = fields(&sfo);
        assert_eq!(f["TITLE"], "Demon's Souls");
        assert_eq!(f["TITLE_ID"], "BLUS30443");
        assert_eq!(f["CATEGORY"], "DG");
    }

    #[test]
    fn anything_else_is_no_fields() {
        assert!(fields(b"not an sfo at all").is_empty());
        assert!(fields(b"\0PSF\x01\x01\0\0\xff\xff\xff\xff\0\0\0\0\x05\0\0\0").is_empty());
    }
}
