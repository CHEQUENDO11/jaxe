//! jaxe's D3D12 runtime (the repository's `d3d12/`, built as `jaxe.exe`). Its settings are `JAXE_*`.

/// The most of a value [`settings_line`] shows.
const SHOWN: usize = 120;

/// The line `run` logs at start: every `JAXE_` setting of `vars`, sorted, as `NAME=value`, so that a run's log
/// says what it ran with. A value with any character other than letters, digits, space and `._,:+=*-` (a folder,
/// which names the user, a file, a command line) shows only its length; one longer than [`SHOWN`] is cut.
pub fn settings_line<I>(vars: I) -> String
where
    I: IntoIterator<Item = (String, String)>,
{
    let mut set: Vec<(String, String)> = vars.into_iter().filter(|(k, _)| k.starts_with("JAXE_")).collect();
    if set.is_empty() {
        return "no JAXE_ settings".to_owned();
    }
    set.sort();
    let shown: Vec<String> = set
        .iter()
        .map(|(k, v)| {
            let n = v.chars().count();
            let plain = v.chars().all(|c| c.is_ascii_alphanumeric() || " ._,:+=*-".contains(c));
            let value = if !plain {
                format!("<hidden, {n} chars>")
            } else if n > SHOWN {
                format!("{}... ({n} chars)", v.chars().take(SHOWN).collect::<String>())
            } else {
                v.clone()
            };
            format!("{k}={value}")
        })
        .collect();
    format!("{} JAXE_ settings: {}", set.len(), shown.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }


    #[test]
    fn the_settings_line_lists_jaxe_settings_in_order() {
        let line = settings_line(
            vars(&[("PATH", "x"), ("JAXE_RELAY", "2"), ("JAXE_AB", "4,JAXE_X"), ("RUST_LOG", "info")])
        );
        assert_eq!(line, "2 JAXE_ settings: JAXE_AB=4,JAXE_X JAXE_RELAY=2");
        assert_eq!(settings_line(vars(&[("PATH", "x")])), "no JAXE_ settings");
    }

    #[test]
    fn the_settings_line_hides_folders_and_files() {
        let line = settings_line(
            vars(&[
                ("JAXE_GAME_DIR", r"C:\Users\someone\game"),
                ("JAXE_DLSS_DIR", r"\\server\share\dlss"),
                ("JAXE_CAPTURE", "/home/someone/capture"),
                ("JAXE_KEYS", "5:Enter,10-20:W"),
            ])
        );
        assert_eq!(
            line,
            "4 JAXE_ settings: JAXE_CAPTURE=<hidden, 21 chars> JAXE_DLSS_DIR=<hidden, 19 chars> \
             JAXE_GAME_DIR=<hidden, 21 chars> JAXE_KEYS=5:Enter,10-20:W"
        );
        assert!(!line.contains("someone"));
    }

    #[test]
    fn the_settings_line_cuts_long_values() {
        let long = "1,".repeat(100);
        let line = settings_line(vec![("JAXE_LONG".to_owned(), long.clone()), ("JAXE_RELAY".to_owned(), "1".to_owned())]);
        assert_eq!(line, format!("2 JAXE_ settings: JAXE_LONG={}... (200 chars) JAXE_RELAY=1", &long[..120]));
    }
}
