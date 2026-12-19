//! Template system for SolScript projects
//!
//! This module provides pre-defined project templates that can be used
//! to quickly scaffold new SolScript projects with working example code.

mod embedded;
mod registry;

pub use registry::{Difficulty, Template, TEMPLATES};

/// Get a template by its ID
pub fn get_template(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|t| t.metadata.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_template() {
        assert!(get_template("counter").is_some());
        assert!(get_template("nonexistent").is_none());
    }

    #[test]
    fn test_all_templates_exist() {
        for id in ["simple", "counter", "token", "voting", "escrow", "nft"] {
            assert!(get_template(id).is_some(), "Template '{}' should exist", id);
        }
    }

    /// Templates that still stop at the parser, and the issue that tracks it.
    const KNOWN_PARSE_FAILING: &[(&str, &str)] = &[
        ("voting", "#39 named struct construction"),
        ("escrow", "#39 named struct construction"),
    ];

    #[test]
    fn test_templates_parse_with_braceless_bodies() {
        // The templates use braceless `if` bodies, as Solidity allows (#57).
        for template in TEMPLATES {
            let id = template.metadata.id;
            let known = KNOWN_PARSE_FAILING.iter().find(|(t, _)| *t == id);
            match (solscript_parser::parse(template.main_sol), known) {
                (Ok(_), None) => {}
                (Ok(_), Some(_)) => {
                    panic!(
                        "Template '{}' parses now: remove it from KNOWN_PARSE_FAILING",
                        id
                    )
                }
                (Err(e), None) => panic!("Template '{}' does not parse: {:?}", id, e),
                (Err(e), Some((_, issue))) => {
                    let message = format!("{:?}", e);
                    assert!(
                        !message.contains("expected block"),
                        "Template '{}' should only fail on {}, got: {}",
                        id,
                        issue,
                        message
                    );
                }
            }
        }
    }
}
