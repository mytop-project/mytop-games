//! The one title key every device gives a game with no store id
//! (mytop-project/tracker#870; the owner, 2026-11-05: "letters and digits only,
//! but with space-to-hyphen conversion. Lutris's standard"): `title2:` and the
//! title's Lutris slug. "Being a DIK" is `title2:being-a-dik`.
//!
//! droidtop's `TitleKeys.slug` is the same function, so a game keyed on the
//! computer and on a handheld meets. The older key, `title:` and the title's
//! letters and digits joined by single spaces (sync-core's `title_key`), stays
//! a game's alias, so what was stored under it is linked to the new key.

use unicode_normalization::UnicodeNormalization;

use crate::Found;

/// The prefix of the title key.
pub const TITLE2: &str = "title2:";

/// Python's `\s` and `str.strip()` on an ASCII string: space, `\t` to `\r`,
/// and the separators `\x1c` to `\x1f`.
fn py_space(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r' | '\x1c'..='\x1f')
}

/// Lutris's `slugify` (lutris/lutris `lutris/util/strings.py` at
/// 4d9939e468de, GPL-3.0), re-implemented from its behaviour:
/// - NFD, then everything outside ASCII is dropped;
/// - every character but letters, digits, `_`, whitespace and `-` is removed;
/// - the ends are stripped of whitespace, and it is lower-cased;
/// - each run of hyphens and whitespace becomes one hyphen.
///
/// A leading or trailing hyphen stays (`"  -- Hello -- World"` is
/// `-hello-world`), as in Lutris. A title with nothing left (no Latin letters
/// or digits) is the UUID-5 of the title as given, in the URL namespace.
pub fn slug(title: &str) -> String {
    let kept: String =
        title.nfd().filter(|c| c.is_ascii() && (c.is_ascii_alphanumeric() || *c == '_' || *c == '-' || py_space(*c))).collect();
    let mut out = String::with_capacity(kept.len());
    let mut in_run = false;
    for c in kept.trim_matches(py_space).chars() {
        if c == '-' || py_space(c) {
            if !in_run {
                out.push('-');
            }
            in_run = true;
        } else {
            out.push(c.to_ascii_lowercase());
            in_run = false;
        }
    }
    if out.is_empty() {
        return uuid5(title);
    }
    out
}

/// A letter the slug drops because its script is not Latin (Japanese, Cyrillic,
/// Greek...). Latin letters outside ASCII (`é`, `ß`, `ø`) are left to the slug as
/// Lutris has them, so those titles keep the keys they have.
fn unlatin_letter(c: char) -> bool {
    c.is_alphabetic() && !matches!(c, '\u{00C0}'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}') && !c.is_ascii()
}

/// The key of a game with no store id: `title2:` and [`slug`]. A title with
/// non-Latin letters the slug dropped, and Latin ones left, would share its key
/// with every other title that has the same Latin remnant (`新生活は妹ちゃんと!ver1.8`
/// and `ver1.8` alike are `ver18`), so the first eight characters of the title's
/// UUID-5 (the one `slug` uses when nothing Latin is left) follow the remnant:
/// `ver18-5f0c1d2e`. A title with nothing Latin left is the whole UUID already.
pub fn title_key(title: &str) -> String {
    let slug = slug(title);
    let lost = title.nfd().any(unlatin_letter);
    if lost && !is_uuid(&slug) {
        return format!("{TITLE2}{slug}-{}", &uuid5(title)[..8]);
    }
    format!("{TITLE2}{slug}")
}

/// The key [`title_key`] gave `title` before it told apart titles that differ in
/// non-Latin letters, when that is not the key it gives now.
pub fn plain_title_key(title: &str) -> Option<String> {
    let old = format!("{TITLE2}{}", slug(title));
    (old != title_key(title)).then_some(old)
}

fn uuid5(title: &str) -> String {
    uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, title.as_bytes()).to_string()
}

fn is_uuid(slug: &str) -> bool {
    uuid::Uuid::parse_str(slug).is_ok()
}

/// A game the scan keyed by the older `title:` key, re-keyed: its key becomes
/// [`title_key`] of its title and the old key one of its aliases. Any other
/// key is left as it is.
pub fn rekey(found: &mut Found) {
    if !found.game.key.starts_with("title:") {
        return;
    }
    let new = title_key(&found.game.title);
    let old = std::mem::replace(&mut found.game.key, new);
    // What a computer on the key before the non-Latin fix stored its marks under stays an alias too.
    for alias in std::iter::once(old).chain(plain_title_key(&found.game.title)) {
        if !found.aliases.contains(&alias) {
            found.aliases.push(alias);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each title's slug from Lutris's own `slugify`, run in Python 3 on the
    /// source at 4d9939e468de.
    const LUTRIS: &[(&str, &str)] = &[
        ("Being a DIK", "being-a-dik"),
        ("Assassin's Creed\u{00ae} II", "assassins-creed-ii"),
        ("S.T.A.L.K.E.R.", "stalker"),
        ("foo_bar-baz", "foo_bar-baz"),
        ("  -- Hello -- World", "-hello-world"),
        ("Pok\u{00e9}mon Caf\u{00e9}", "pokemon-cafe"),
        ("Half-Life 2: Episode One", "half-life-2-episode-one"),
        ("The Witcher 3: Wild Hunt \u{2013} GOTY", "the-witcher-3-wild-hunt-goty"),
        ("\u{30c9}\u{30ad}\u{30c9}\u{30ad}\u{6587}\u{82b8}\u{90e8}", "eb63f7d1-d5d1-571f-8642-44e41fd745dc"),
        ("Tab\tand\nnewline", "tab-and-newline"),
        ("Trailing - ", "trailing-"),
        ("\u{2122}", "62090136-1413-5465-ac9a-a32a05cf96e3"),
        ("Eternum 0.9.5", "eternum-095"),
        ("\u{00c6}on Flux", "on-flux"),
        ("Thief of Hearts", "thief-of-hearts"),
        ("ThiefofHearts", "thiefofhearts"),
    ];

    #[test]
    fn slug_is_lutris_slugify() {
        for (title, want) in LUTRIS {
            assert_eq!(slug(title), *want, "{title:?}");
        }
    }

    #[test]
    fn titles_that_differ_in_non_latin_letters_have_different_keys() {
        let jp = title_key("新生活は妹ちゃんと!ver1.8");
        assert!(jp.starts_with("title2:ver18-") && jp.len() == "title2:ver18-".len() + 8, "{jp}");
        assert_ne!(jp, title_key("ver1.8"));
        assert_ne!(jp, title_key("別のゲーム ver1.8"));
        assert_eq!(plain_title_key("新生活は妹ちゃんと!ver1.8").as_deref(), Some("title2:ver18"));
        // Latin titles, accents and ß included, keep the keys they have; a title with nothing Latin is its UUID.
        assert_eq!(title_key("Being a DIK"), "title2:being-a-dik");
        assert_eq!(title_key("Straße"), "title2:strae");
        assert_eq!(plain_title_key("Straße"), None);
        assert!(title_key("新生活").starts_with("title2:") && is_uuid(&title_key("新生活")["title2:".len()..]));
    }

    #[test]
    fn title_keyed_games_move_to_title2_and_keep_the_old_key() {
        let mut found = crate::pc_game("title:being a dik".into(), "Being a DIK".into(), None, "folder", 0, None);
        rekey(&mut found);
        assert_eq!(found.game.key, "title2:being-a-dik");
        assert_eq!(found.aliases, ["title:being a dik"]);

        let mut jp = crate::pc_game("title:ver1 8".into(), "新生活は妹ちゃんと!ver1.8".into(), None, "folder", 0, None);
        rekey(&mut jp);
        assert!(jp.game.key.starts_with("title2:ver18-"));
        assert_eq!(jp.aliases, ["title:ver1 8", "title2:ver18"]);

        let mut store = crate::pc_game("steam:1".into(), "Being a DIK".into(), None, "steam", 0, None);
        rekey(&mut store);
        assert_eq!(store.game.key, "steam:1");
        assert!(store.aliases.is_empty());
    }
}
