use crate::meta::Document;

/// A deterministic score from 0 through 100, with short notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    /// Total from 0 through 100.
    pub value: u8,
    /// The checks that did not receive full points.
    pub notes: Vec<String>,
}

/// Score the fields on a document.
///
/// A title of 30 to 60 characters, a description of 120 to 160 characters, a
/// canonical URL, and an image can reach 100. Pass HTML to [`score_html`]
/// when headings and image alternatives should count too.
pub fn score_document(document: &Document) -> Score {
    score(document, None)
}

/// Score the document and a fragment of HTML.
///
/// The HTML check looks for exactly one `h1` and for `alt` on every `img`.
/// Those 20 points are awarded automatically by [`score_document`] when no
/// HTML is available.
pub fn score_html(document: &Document, html: &str) -> Score {
    score(document, Some(html))
}

fn score(document: &Document, html: Option<&str>) -> Score {
    let mut value = 0;
    let mut notes = Vec::new();
    let title_len = document.title().chars().count();
    match title_len {
        30..=60 => value += 30,
        10..=29 | 61..=70 => {
            value += 15;
            notes.push("title length is outside 30 to 60 characters".to_owned());
        }
        _ => notes.push("title length is outside 30 to 60 characters".to_owned()),
    }
    match document.description().map(|text| text.chars().count()) {
        Some(120..=160) => value += 25,
        Some(50..=119 | 161..=220) => {
            value += 12;
            notes.push("description length is outside 120 to 160 characters".to_owned());
        }
        Some(_) => notes.push("description length is outside 120 to 160 characters".to_owned()),
        None => notes.push("description is missing".to_owned()),
    }
    if document.canonical().is_some() {
        value += 15;
    } else {
        notes.push("canonical URL is missing".to_owned());
    }
    if document.image().is_some() {
        value += 10;
    } else {
        notes.push("image is missing".to_owned());
    }
    match html {
        None => value += 20,
        Some(html) => {
            let h1 = count_element(html, "h1");
            if h1 == 1 {
                value += 10;
            } else {
                notes.push("the page should contain one h1".to_owned());
            }
            if images_have_alt(html) {
                value += 10;
            } else {
                notes.push("an image is missing alt text".to_owned());
            }
        }
    }
    Score { value, notes }
}

fn count_element(html: &str, name: &str) -> usize {
    let open = format!("<{name}");
    html.to_ascii_lowercase()
        .match_indices(&open)
        .filter(|(index, _)| {
            let next = html.as_bytes().get(index + open.len()).copied();
            next.is_none_or(|byte| byte == b'>' || byte.is_ascii_whitespace() || byte == b'/')
        })
        .count()
}

fn images_have_alt(html: &str) -> bool {
    let lower = html.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(index) = rest.find("<img") {
        let after = index + 4;
        let boundary = rest.as_bytes().get(after).copied();
        if boundary.is_some_and(|byte| byte != b'>' && !byte.is_ascii_whitespace() && byte != b'/')
        {
            rest = &rest[after..];
            continue;
        }
        let end = rest[after..]
            .find('>')
            .map(|offset| after + offset)
            .unwrap_or(rest.len());
        if !rest[index..end].contains("alt=") {
            return false;
        }
        rest = &rest[end..];
    }
    true
}
