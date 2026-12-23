//! Experimental template rendering, independent of OpenAPI parsing.

pub mod aliases;
pub mod bodyless_operation;
pub mod client;
pub mod error;
pub mod form_operation;
pub mod get_operation;
pub mod json_operation;
pub mod list_operation;
pub mod models;
pub mod modules;
pub mod newtypes;
pub mod operation;
pub mod operation_errors;
pub mod operation_query;
pub mod pagination;
pub mod path;
pub mod query;
pub mod resource;
pub mod serde_helpers;
pub mod string_enums;
pub mod unions;
pub mod uuid_ids;
pub mod webhooks;

fn format_rust_file(path: &std::path::Path) -> Result<(), rrgen::Error> {
    let source = std::fs::read_to_string(path)?;
    let file = syn::parse_file(&source).map_err(|error| {
        rrgen::Error::Message(format!("invalid generated {}: {error}", path.display()))
    })?;
    std::fs::write(path, format_rust(file))?;
    Ok(())
}

/// Format declarations separately to retain space between top-level items.
fn format_rust(mut file: syn::File) -> String {
    let items = std::mem::take(&mut file.items);
    let mut output = prettyplease::unparse(&file);
    file.shebang = None;
    file.attrs.clear();
    let mut previous_is_import = false;
    let mut previous_is_module = false;

    for item in items {
        let is_import = matches!(&item, syn::Item::Use(_));
        let is_module = matches!(&item, syn::Item::Mod(module) if module.content.is_none());
        if !output.is_empty()
            && !(previous_is_import && is_import || previous_is_module && is_module)
        {
            output.push('\n');
        }
        file.items.push(item);
        output.push_str(&prettyplease::unparse(&file));
        file.items.clear();
        previous_is_import = is_import;
        previous_is_module = is_module;
    }

    output
}

/// Normalize line endings while preserving Markdown and paragraph breaks.
fn documentation_lines(description: Option<&str>) -> Vec<String> {
    description
        .unwrap_or_default()
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(documentation_line)
        .collect()
}

/// Prepare one line of a spec description for a rustdoc comment.
///
/// Angle brackets in plain text, such as the `{metadata.<key>}` placeholder,
/// are escaped so rustdoc does not parse them as HTML tags, and bare URLs are
/// wrapped in angle brackets so they render as clickable links. Inline code
/// spans are copied verbatim: escaping or linking inside them would show the
/// markup itself in the rendered documentation.
fn documentation_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut output = String::with_capacity(line.len() + 8);
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'`' {
            let delimiter = 1 + bytes[index + 1..].iter().take_while(|&&b| b == b'`').count();
            if let Some(end) = code_span_end(bytes, index + delimiter, delimiter) {
                output.push_str(&line[index..end]);
                index = end;
            } else {
                output.push('`');
                index += 1;
            }
            continue;
        }
        // Bare URLs become CommonMark autolinks. Markdown link destinations
        // are already preceded by `(` and stay verbatim, as do URLs glued to
        // a surrounding word.
        let bare_url =
            bytes[index..].starts_with(b"http://") || bytes[index..].starts_with(b"https://");
        let preceded_by_word = index > 0
            && (bytes[index - 1].is_ascii_alphanumeric()
                || matches!(bytes[index - 1], b'=' | b'/' | b'>' | b'@' | b'_'));
        if bare_url && !preceded_by_word && !bytes[..index].ends_with(b"(") {
            let mut end = index;
            while end < bytes.len()
                && !bytes[end].is_ascii_whitespace()
                && !matches!(bytes[end], b'`' | b'<' | b'>')
            {
                end += 1;
            }
            let url =
                line[index..end].trim_end_matches(['.', ',', ';', '!', '?', ':', '"', '\'', ')']);
            output.push('<');
            output.push_str(url);
            output.push('>');
            output.push_str(&line[index + url.len()..end]);
            index = end;
            continue;
        }
        if byte == b'<' {
            output.push_str("\\<");
            index += 1;
            continue;
        }
        let character = line[index..].chars().next().unwrap();
        output.push(character);
        index += character.len_utf8();
    }
    output
}

/// Return the end of a code span whose opening delimiter run has the given
/// length, or `None` when no matching run closes it. Only a backtick run of
/// exactly the same length closes a code span.
fn code_span_end(bytes: &[u8], mut search: usize, delimiter: usize) -> Option<usize> {
    while search < bytes.len() {
        if bytes[search] == b'`' {
            let run = 1 + bytes[search + 1..].iter().take_while(|&&b| b == b'`').count();
            if run == delimiter {
                return Some(search + run);
            }
            search += run;
        } else {
            search += 1;
        }
    }
    None
}

#[cfg(test)]
mod test_support {
    use std::{error::Error, fs, path::Path};

    pub(super) type TestResult = Result<(), Box<dyn Error>>;

    pub(super) fn assert_generated<T>(
        name: &str,
        relative_path: &str,
        generate: impl FnOnce(&Path) -> Result<T, rrgen::Error>,
    ) -> TestResult {
        let output = tempfile::tempdir()?;
        generate(output.path())?;
        let source = fs::read_to_string(output.path().join(relative_path))?;
        assert_source(name, &source);
        Ok(())
    }

    pub(super) fn assert_source(name: &str, source: &str) {
        insta::with_settings!({ snapshot_path => concat!(env!("CARGO_MANIFEST_DIR"), "/src/templates/snapshots"),
            prepend_module_to_snapshot => false, omit_expression => true }, {
            insta::assert_snapshot!(name, source);
        });
    }
}
