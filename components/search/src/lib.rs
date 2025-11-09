mod elasticlunr;
mod fuse;

use libs::ammonia;
use libs::once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};

use config::Search;
use content::Page;
use libs::tera::Value;

pub use elasticlunr::{ELASTICLUNR_JS, build_index as build_elasticlunr};
pub use fuse::build_index as build_fuse;

static AMMONIA: Lazy<ammonia::Builder<'static>> = Lazy::new(|| {
    let mut clean_content = HashSet::new();
    clean_content.insert("script");
    clean_content.insert("style");
    clean_content.insert("pre");
    let mut builder = ammonia::Builder::new();
    builder
        .tags(HashSet::new())
        .tag_attributes(HashMap::new())
        .generic_attributes(HashSet::new())
        .link_rel(None)
        .allowed_classes(HashMap::new())
        .clean_content_tags(clean_content);
    builder
});

/// Uses ammonia to clean the body, and truncates it to `truncate_content_length`.
/// Removes extra whitespace and blank lines.
pub fn clean_and_truncate_body(truncate_content_length: Option<usize>, body: &str) -> String {
    let mut clean = AMMONIA
        .clean(body)
        .to_string()
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if let Some(new_len) = truncate_content_length {
        clean.truncate(clean.char_indices().nth(new_len).map(|(i, _)| i).unwrap_or(clean.len()))
    }
    clean
}

pub fn build_taxonomy_index<'a>(
    page: &'a Page,
    config: &'a Search,
) -> Option<HashMap<&'a str, &'a Vec<String>>> {
    match &config.include_taxonomies {
        Some(config_taxonomies) => {
            let mut taxonomies = HashMap::new();
            for taxa in config_taxonomies {
                if let Some(vals) = page.meta.taxonomies.get(taxa) {
                    taxonomies.insert(taxa.as_ref(), vals);
                }
            }
            Some(taxonomies)
        }
        None => None,
    }
}

pub fn build_extra_index<'a>(
    page: &'a Page,
    config: &'a Search,
) -> Option<HashMap<&'a str, &'a Value>> {
    match &config.include_extras {
        Some(config_extras) => {
            let mut extras = HashMap::new();
            for extra in config_extras {
                if let Some(vals) = page.meta.extra.get(extra) {
                    extras.insert(extra.as_ref(), vals);
                }
            }
            Some(extras)
        }
        None => None,
    }
}

#[cfg(test)]
#[test]
fn clean_and_truncate_body_test() {
    assert_eq!(clean_and_truncate_body(None, "hello world"), "hello world");
    assert_eq!(
        clean_and_truncate_body(None, "hello <script>alert('xss')</script> world"),
        "hello world"
    );
    assert_eq!(clean_and_truncate_body(Some(100), "hello"), "hello");
    assert_eq!(clean_and_truncate_body(Some(2), "hello"), "he");
    assert_eq!(clean_and_truncate_body(Some(6), "hello \u{202E} world"), "hello ");
    assert_eq!(clean_and_truncate_body(Some(7), "hello \u{202E} world"), "hello \u{202e}");
    assert_eq!(clean_and_truncate_body(None, "hello        world"), "hello world");
    assert_eq!(clean_and_truncate_body(None, "hello    \n    world"), "hello\nworld");
    assert_eq!(clean_and_truncate_body(None, "\n hello  \n \n \n   world\n   "), "hello\nworld");
}
