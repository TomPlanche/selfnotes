//! The metadata block a note may open with, in either of the two formats a note can use.
//!
//! A `+++` fence opens a TOML block and a `---` fence opens a YAML block, the conventions of Hugo and of Jekyll,
//! Obsidian and most Markdown tools respectively. The block must start on the very first line and close on a later
//! line holding the same fence. Both formats carry the same keys (`tags`, `title`, `aliases`, `status`); this module
//! only finds the block and edits YAML ones, while [`crate::notes`] and [`crate::status`] read and write the keys.
//!
//! A `---` line is also a Markdown thematic break, so a note that opens with a horizontal rule must not lose its first
//! section to the metadata. A `---` block therefore only counts as frontmatter when it parses as a YAML mapping (or is
//! empty); a TOML `+++` block counts as soon as it is closed, as it always has.

use serde::{Deserialize, Serialize};
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlLoader};

/// The language a frontmatter block is written in, which its opening fence decides.
///
/// It is also a config value (`frontmatter_format = "toml"` or `"yaml"`), which selects the format of a block that
/// `selfnotes` adds to a note that has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    /// `+++`-delimited TOML.
    Toml,
    /// `---`-delimited YAML.
    Yaml,
}

impl Format {
    /// The line that opens and closes a block of this format.
    pub const fn fence(self) -> &'static str {
        match self {
            Self::Toml => "+++",
            Self::Yaml => "---",
        }
    }

    /// The name of the format, for messages.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
        }
    }

    /// The value that selects this format in the config, `toml` or `yaml`.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Toml => "toml",
            Self::Yaml => "yaml",
        }
    }

    /// The format a config value selects, ignoring case.
    pub fn from_key(key: &str) -> Option<Self> {
        [Self::Toml, Self::Yaml]
            .into_iter()
            .find(|format| format.key().eq_ignore_ascii_case(key.trim()))
    }

    /// The format a fence line opens, if it is one.
    fn of_fence(line: &str) -> Option<Self> {
        match line.trim_end() {
            "+++" => Some(Self::Toml),
            "---" => Some(Self::Yaml),
            _ => None,
        }
    }

    /// Wrap `text` (the block's lines, each ending in a newline) in this format's fences.
    pub fn wrap(self, text: &str) -> String {
        let fence = self.fence();

        format!("{fence}\n{text}{fence}\n")
    }
}

/// Put an empty block of `format` in front of `content`, with a blank line after it, for a writer to fill in.
pub fn with_empty_block(content: &str, format: Format) -> String {
    format!("{}\n{content}", format.wrap(""))
}

/// A frontmatter block found at the top of a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frontmatter<'a> {
    /// The language the block is written in.
    pub format: Format,
    /// The lines between the two fences, each ending in a newline.
    pub text: &'a str,
}

/// Split a leading frontmatter block from the body.
///
/// The block must open on the very first line and close on a later line holding the same fence. Anything else (no
/// fence, an unterminated one, or a `---` block that is not a YAML mapping) is treated as having no frontmatter, and
/// the whole input is the body.
pub fn split(content: &str) -> (Option<Frontmatter<'_>>, &str) {
    let mut lines = content.split_inclusive('\n');

    let Some((first, format)) = lines.next().and_then(|line| Some((line, Format::of_fence(line)?))) else {
        return (None, content);
    };

    let start = first.len();
    let mut offset = start;

    for line in lines {
        if line.trim_end() == format.fence() {
            let text = &content[start..offset];
            let body = &content[offset + line.len()..];

            if format == Format::Yaml && parse_yaml(text).is_none() {
                break;
            }

            return (Some(Frontmatter { format, text }), body);
        }

        offset += line.len();
    }

    (None, content)
}

/// The format whose fence opens `content`, whether or not [`split`] accepted the block behind it.
///
/// Writers use it to tell "no frontmatter" from "a frontmatter that cannot be read", which they refuse to touch.
pub fn opening_fence(content: &str) -> Option<Format> {
    content.lines().next().and_then(Format::of_fence)
}

/// Parse a YAML block into its top-level mapping, or `None` when it is not one.
///
/// An empty block (or one holding only comments) is an empty mapping, so `---\n---` is a valid, empty frontmatter.
pub fn parse_yaml(text: &str) -> Option<Hash> {
    let mut documents = YamlLoader::load_from_str(text).ok()?;

    match documents.len() {
        0 => Some(Hash::new()),
        1 => match documents.pop()? {
            Yaml::Hash(mapping) => Some(mapping),
            Yaml::Null => Some(Hash::new()),
            _ => None,
        },
        _ => None,
    }
}

/// The value of a top-level key in a parsed YAML mapping.
pub fn yaml_get<'a>(mapping: &'a Hash, key: &str) -> Option<&'a Yaml> {
    mapping.get(&Yaml::String(key.to_owned()))
}

/// A scalar YAML value as text: a string as written, a number as its digits. `None` for anything else.
///
/// YAML types bare words, so `title: 2024` is a number and `status: 1` an integer; both still name something.
pub fn yaml_scalar(value: &Yaml) -> Option<String> {
    match value {
        Yaml::String(text) | Yaml::Real(text) => Some(text.clone()),
        Yaml::Integer(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Encode `text` as a YAML double-quoted scalar.
///
/// YAML 1.2 is a superset of JSON, so a JSON string is a valid YAML scalar with the same value, and it never reads as a
/// number, a boolean or a null by accident.
pub fn yaml_string(text: &str) -> String {
    serde_json::Value::String(text.to_owned()).to_string()
}

/// Rewrite one YAML block so its top-level `key` holds `encoded`, or `None` when that cannot be done safely.
///
/// `encoded` is the value as one line of YAML (a quoted scalar, or a flow sequence such as `["a", "b"]`), and
/// `expected` is what it must parse back to. Like the TOML status edit, this works on lines so that comments, key order
/// and formatting survive: an existing entry is replaced where it stands (its key line and every indented, `- item` or
/// blank line that continues it), otherwise the assignment goes after the last line of content.
///
/// The result is parsed back and checked: `key` must hold `expected` and every other key must be unchanged. That
/// catches the shapes a line-level edit cannot see through, such as a quoted `"status":` key that would otherwise be
/// duplicated.
pub fn set_yaml_entry(text: &str, key: &str, encoded: &str, expected: &Yaml) -> Option<String> {
    let original = parse_yaml(text)?;

    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    let assignment = format!("{key}: {encoded}\n");

    if let Some(index) = lines.iter().position(|line| assigns_key(line, key)) {
        let mut end = index + 1;

        for (offset, line) in lines[index + 1..].iter().enumerate() {
            if continues_entry(line) {
                end = index + 1 + offset + 1;
            } else if !line.trim().is_empty() {
                break;
            }
        }

        lines.splice(index..end, [assignment]);
    } else {
        // A key that parses but has no line of its own is written in a form this edit cannot find; leave it be.
        if yaml_get(&original, key).is_some() {
            return None;
        }

        let at = lines
            .iter()
            .rposition(|line| {
                let trimmed = line.trim();

                !trimmed.is_empty() && !trimmed.starts_with('#')
            })
            .map_or(0, |index| index + 1);

        lines.insert(at, assignment);
    }

    let updated = lines.concat();
    let parsed = parse_yaml(&updated)?;

    let others_kept = original
        .iter()
        .filter(|(name, _)| name.as_str() != Some(key))
        .all(|(name, value)| parsed.get(name) == Some(value));
    let added = usize::from(yaml_get(&original, key).is_none());

    (others_kept && parsed.len() == original.len() + added && yaml_get(&parsed, key) == Some(expected))
        .then_some(updated)
}

/// Whether a YAML line assigns the top-level `key`: no indentation, the bare key, then a `:` that ends the line or is
/// followed by whitespace.
fn assigns_key(line: &str, key: &str) -> bool {
    line.strip_prefix(key)
        .map(|rest| rest.trim_start_matches([' ', '\t']))
        .and_then(|rest| rest.strip_prefix(':'))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
}

/// Whether a YAML line belongs to the entry above it rather than starting a new one: it is indented, or it is an item
/// of a block sequence, which YAML allows at the same indentation as its key.
fn continues_entry(line: &str) -> bool {
    line.starts_with([' ', '\t']) || line.starts_with("- ") || line.trim_end() == "-"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(value: &str) -> Yaml {
        Yaml::String(value.to_owned())
    }

    #[test]
    fn split_reads_both_fences() {
        assert_eq!(
            split("+++\ntitle = \"x\"\n+++\n\nbody\n"),
            (
                Some(Frontmatter {
                    format: Format::Toml,
                    text: "title = \"x\"\n"
                }),
                "\nbody\n"
            )
        );
        assert_eq!(
            split("---\ntitle: x\n---\n\nbody\n"),
            (
                Some(Frontmatter {
                    format: Format::Yaml,
                    text: "title: x\n"
                }),
                "\nbody\n"
            )
        );
    }

    #[test]
    fn a_fence_only_closes_its_own_format() {
        let content = "---\ntitle: x\n+++\nbody\n";

        assert_eq!(split(content), (None, content));
    }

    #[test]
    fn an_empty_yaml_block_is_frontmatter() {
        assert_eq!(
            split("---\n---\nbody\n"),
            (
                Some(Frontmatter {
                    format: Format::Yaml,
                    text: ""
                }),
                "body\n"
            )
        );
    }

    #[test]
    fn horizontal_rules_are_not_frontmatter() {
        // Two thematic breaks around prose: the block is a YAML string, not a mapping, so it stays in the body.
        let content = "---\nSome opening prose.\n\n---\n\nMore prose.\n";

        assert_eq!(split(content), (None, content));
        assert_eq!(opening_fence(content), Some(Format::Yaml));
    }

    #[test]
    fn an_unclosed_fence_is_body() {
        let content = "---\ntitle: x\n\nbody\n";

        assert_eq!(split(content), (None, content));
    }

    #[test]
    fn crlf_fences_are_accepted() {
        let (frontmatter, body) = split("---\r\ntitle: x\r\n---\r\nbody\r\n");

        assert_eq!(frontmatter.map(|block| block.format), Some(Format::Yaml));
        assert_eq!(body, "body\r\n");
    }

    #[test]
    fn scalars_read_as_text() {
        assert_eq!(yaml_scalar(&Yaml::Integer(2024)), Some("2024".to_owned()));
        assert_eq!(yaml_scalar(&Yaml::Real("1.5".to_owned())), Some("1.5".to_owned()));
        assert_eq!(yaml_scalar(&Yaml::Boolean(true)), None);
    }

    #[test]
    fn an_existing_entry_is_replaced_in_place() {
        let text = "# what this note is\ntags: [idea]\nstatus: todo  # moved by hand\ntitle: Login bug\n";

        assert_eq!(
            set_yaml_entry(text, "status", "\"doing\"", &status("doing")).as_deref(),
            Some("# what this note is\ntags: [idea]\nstatus: \"doing\"\ntitle: Login bug\n")
        );
    }

    #[test]
    fn a_multi_line_entry_is_replaced_whole() {
        let text = "tags:\n  - a\n\n  - b\naliases:\n- x\ntitle: t\n";
        let expected = Yaml::Array(vec![status("a"), status("c")]);

        assert_eq!(
            set_yaml_entry(text, "tags", "[\"a\", \"c\"]", &expected).as_deref(),
            Some("tags: [\"a\", \"c\"]\naliases:\n- x\ntitle: t\n")
        );

        let expected = Yaml::Array(vec![status("y")]);

        assert_eq!(
            set_yaml_entry(text, "aliases", "[\"y\"]", &expected).as_deref(),
            Some("tags:\n  - a\n\n  - b\naliases: [\"y\"]\ntitle: t\n")
        );
    }

    #[test]
    fn a_missing_entry_goes_after_the_last_key() {
        let text = "title: t\n\n# trailing remark\n";

        assert_eq!(
            set_yaml_entry(text, "status", "\"todo\"", &status("todo")).as_deref(),
            Some("title: t\nstatus: \"todo\"\n\n# trailing remark\n")
        );
        assert_eq!(
            set_yaml_entry("", "status", "\"todo\"", &status("todo")).as_deref(),
            Some("status: \"todo\"\n")
        );
    }

    #[test]
    fn a_key_with_a_similar_prefix_is_not_the_key() {
        let text = "statuses: [a]\nstatus_note: b\n";

        assert_eq!(
            set_yaml_entry(text, "status", "\"todo\"", &status("todo")).as_deref(),
            Some("statuses: [a]\nstatus_note: b\nstatus: \"todo\"\n")
        );
    }

    #[test]
    fn unsafe_edits_are_refused() {
        // A quoted key the line edit cannot find, a nested `status` only, and a block that is not YAML at all.
        assert_eq!(
            set_yaml_entry("\"status\": todo\n", "status", "\"doing\"", &status("doing")),
            None
        );
        assert_eq!(
            set_yaml_entry("[a, b]\n", "status", "\"doing\"", &status("doing")),
            None
        );
        assert_eq!(
            set_yaml_entry("tags: [\n", "status", "\"doing\"", &status("doing")),
            None
        );
    }

    #[test]
    fn a_nested_key_is_left_alone() {
        let text = "meta:\n  status: old\n";

        assert_eq!(
            set_yaml_entry(text, "status", "\"todo\"", &status("todo")).as_deref(),
            Some("meta:\n  status: old\nstatus: \"todo\"\n")
        );
    }

    #[test]
    fn strings_are_quoted_so_they_stay_strings() {
        assert_eq!(yaml_string("yes"), "\"yes\"");
        assert_eq!(yaml_string("say \"hi\""), "\"say \\\"hi\\\"\"");
    }
}
