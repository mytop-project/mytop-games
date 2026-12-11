//! The version a game's own files declare, for a folder whose name names none
//! (droidtop SPEC 7i, "The game page"; mytop-project/tracker#406): Ren'Py's
//! `define config.version = "..."` in `game/options.rpy`, the `version` an
//! RPG Maker MV or MZ (nw.js) developer put in `package.json`, and a GOG
//! install's build id from its `goggame-<id>.info`.
//!
//! One implementation for the computer and the handheld (tracker#867, step 5:
//! "version and title enrichment" lives with engine detection). It never
//! invents a version: a folder that declares none gives `None`, as the
//! Kotlin reader this was ported from does (`GameFileVersions`).
//!
//! A few small file reads, so not for a thread that draws a list.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::Value;

/// Bigger than any real options.rpy, package.json or .info; a file past it is not read.
const MAX_BYTES: u64 = 512 * 1024;

fn renpy_version() -> &'static Regex {
    static RX: OnceLock<Regex> = OnceLock::new();
    RX.get_or_init(|| {
        Regex::new(r#"(?m)^[ \t]*define[ \t]+config\.version[ \t]*=[ \t]*[urUR]?(?:"([^"]*)"|'([^']*)')"#)
            .expect("the Ren'Py version rule is a valid regex")
    })
}

/// The version `folder`'s own files declare: `game/options.rpy` first, then
/// `package.json` at the root or under `www`. File reads.
pub fn declared(folder: &Path) -> Option<String> {
    text(&folder.join("game/options.rpy"))
        .and_then(|t| from_renpy_options(&t))
        .or_else(|| ["package.json", "www/package.json"].iter().find_map(|f| text(&folder.join(f)).and_then(|t| from_package_json(&t))))
}

/// `config.version` from an options.rpy's text. Pure.
pub fn from_renpy_options(text: &str) -> Option<String> {
    let caps = renpy_version().captures(text)?;
    let v = caps.get(1).or_else(|| caps.get(2))?.as_str().trim();
    (!v.is_empty()).then(|| v.to_string())
}

/// The `version` string of an nw.js package.json's text. Pure.
pub fn from_package_json(text: &str) -> Option<String> {
    let v: Value = serde_json::from_str(text).ok()?;
    let s = v.get("version")?.as_str()?.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// The build id of a GOG install, from the game's own `goggame-<id>.info`
/// (the one whose `gameId` is its `rootGameId`, not a DLC's). GOG's `version`
/// field there is the file's schema number, so the build id is the usable
/// signal: it changes with each patch, and it is not a release number.
pub fn gog_build(folder: &Path) -> Option<String> {
    let mut found: Option<(bool, String)> = None;
    for entry in fs::read_dir(folder).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !(name.starts_with("goggame-") && name.ends_with(".info")) {
            continue;
        }
        let Some(t) = text(&entry.path()) else { continue };
        let Some(build) = from_gog_info(&t) else { continue };
        let own = build.0;
        if own || found.is_none() {
            found = Some((own, build.1));
        }
    }
    found.map(|(_, b)| b)
}

/// `(is the game's own, buildId)` from a goggame info file's text. Pure.
pub fn from_gog_info(text: &str) -> Option<(bool, String)> {
    let v: Value = serde_json::from_str(text).ok()?;
    let id = |k: &str| v.get(k).map(|x| x.to_string().trim_matches('"').to_string());
    let build = id("buildId").filter(|b| !b.is_empty() && b != "null")?;
    Some((id("gameId") == id("rootGameId"), build))
}

fn text(file: &Path) -> Option<String> {
    let meta = fs::metadata(file).ok()?;
    if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_BYTES {
        return None;
    }
    fs::read_to_string(file).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("engines-versions-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn renpys_config_version_is_read_comments_and_other_defines_aside() {
        let t = "## The version of the game.\n# define config.version = \"0.1\"\ndefine config.name = _(\"A Game\")\ndefine config.version = \"0.9.5b\"\n";
        assert_eq!(from_renpy_options(t).as_deref(), Some("0.9.5b"));
        assert_eq!(from_renpy_options("define config.version = '1.2'").as_deref(), Some("1.2"));
        assert_eq!(from_renpy_options("define config.version = u\"Chapter10\"").as_deref(), Some("Chapter10"));
        assert_eq!(from_renpy_options("define config.version = \"\""), None);
        assert_eq!(from_renpy_options("define build.name = \"Game\""), None);
    }

    #[test]
    fn an_rpg_maker_package_json_names_a_version_only_when_the_developer_set_one() {
        assert_eq!(from_package_json(r#"{"name":"Game","version":"1.0.3"}"#).as_deref(), Some("1.0.3"));
        assert_eq!(from_package_json(r#"{"name":"KADOKAWA/RPGMV","main":"index.html"}"#), None);
        assert_eq!(from_package_json("not json"), None);
    }

    #[test]
    fn a_folder_is_read_for_options_rpy_first_then_package_json_at_its_root_or_under_www() {
        let root = dir("folder");
        let renpy = root.join("renpy");
        fs::create_dir_all(renpy.join("game")).unwrap();
        fs::write(renpy.join("game/options.rpy"), "define config.version = \"2.0\"\n").unwrap();
        assert_eq!(declared(&renpy).as_deref(), Some("2.0"));
        let mv = root.join("mv");
        fs::create_dir_all(mv.join("www")).unwrap();
        fs::write(mv.join("www/package.json"), r#"{"version":"1.1"}"#).unwrap();
        assert_eq!(declared(&mv).as_deref(), Some("1.1"));
        assert_eq!(declared(&root.join("missing")), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_gog_install_gives_its_own_build_id_not_a_dlcs() {
        let root = dir("gog");
        fs::write(root.join("goggame-1.info"), r#"{"gameId":"1","rootGameId":"1","buildId":"111","version":1}"#).unwrap();
        fs::write(root.join("goggame-2.info"), r#"{"gameId":"2","rootGameId":"1","buildId":"222","version":1}"#).unwrap();
        assert_eq!(gog_build(&root).as_deref(), Some("111"));
        let none = dir("gog-none");
        assert_eq!(gog_build(&none), None);
        let _ = fs::remove_dir_all(root);
        let _ = fs::remove_dir_all(none);
    }
}
