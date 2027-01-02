//! The game's `settings.ini`. Lines nobody here knows stay as they are.
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::Result;

fn pair(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with(['#', ';', '[']) {
        return None;
    }
    let (key, value) = line.split_once('=')?;
    Some((key.trim(), value.trim()))
}

pub fn read(path: &Path) -> BTreeMap<String, String> {
    let text = fs::read_to_string(path).unwrap_or_default();
    text.trim_start_matches('\u{feff}').lines().filter_map(pair).map(|(k, v)| (k.to_owned(), v.to_owned())).collect()
}

/// The text with other values; an empty one takes the line out.
fn changed(text: &str, values: &BTreeMap<String, String>) -> String {
    let mut left = values.clone();
    let mut lines: Vec<String> = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines() {
        match pair(line).and_then(|(key, _)| Some((key, values.get(key)?))) {
            // (The first line with a key keeps its place, and others with the same one go.)
            Some((key, value)) => {
                if left.remove(key).is_some() && !value.is_empty() {
                    lines.push(format!("{key} = {value}"));
                }
            }
            None => lines.push(line.to_owned()),
        }
    }
    let new: Vec<String> = left.iter().filter(|(_, v)| !v.is_empty()).map(|(k, v)| format!("{k} = {v}")).collect();
    if !new.is_empty() {
        let head = lines.iter().position(|l| l.trim() == "[picture]").unwrap_or_else(|| {
            lines.insert(0, "[picture]".into());
            0
        });
        lines.splice(head + 1..head + 1, new);
    }
    lines.join("\r\n") + "\r\n"
}

pub fn write(path: &Path, values: &BTreeMap<String, String>) -> Result<()> {
    let text = fs::read_to_string(path).unwrap_or_default();
    crate::config::write(path, &changed(&text, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_meant_change() {
        let old = "[picture]\r\nupscaler = dlss\r\n# mine\r\ntaa = 2\r\nupscaler = off\r\n[untested]\r\nstrange = 1\r\n";
        let of = |list: &[(&str, &str)]| list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<BTreeMap<_, _>>();
        let new = changed(old, &of(&[("upscaler", "off"), ("taa", ""), ("gamma", "15")]));
        assert_eq!(new, "[picture]\r\ngamma = 15\r\nupscaler = off\r\n# mine\r\n[untested]\r\nstrange = 1\r\n");
        assert_eq!(changed("", &of(&[("a", "b"), ("c", "")])), "[picture]\r\na = b\r\n");
    }
}
