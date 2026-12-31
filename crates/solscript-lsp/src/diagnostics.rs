//! Diagnostics generation for the language server

use crate::Document;
use tower_lsp::lsp_types::*;

/// Get diagnostics for a document
pub fn get_diagnostics(doc: &Document) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for error in &doc.parse_errors {
        diagnostics.push(diagnostic("parse-error", error, label_range(doc, error)));
    }
    for error in &doc.type_errors {
        diagnostics.push(diagnostic("type-error", error, label_range(doc, error)));
    }
    if let Some(error) = &doc.codegen_error {
        // Codegen errors do not carry source spans.
        diagnostics.push(diagnostic("codegen-error", error, Range::default()));
    }
    diagnostics
}

fn label_range(doc: &Document, error: &dyn miette::Diagnostic) -> Range {
    let Some(label) = error.labels().and_then(|mut labels| labels.next()) else {
        return Range::default();
    };
    let position = |offset| {
        let (line, character) = doc.position_at(offset);
        Position::new(line, character)
    };
    Range::new(
        position(label.offset()),
        position(label.offset() + label.len()),
    )
}

fn diagnostic(code: &str, error: &dyn std::error::Error, range: Range) -> Diagnostic {
    Diagnostic {
        range,
        severity: Some(DiagnosticSeverity::ERROR),
        code: Some(NumberOrString::String(code.to_string())),
        source: Some("solscript".to_string()),
        message: error.to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_error_uses_utf16_label_range() {
        let source = "contract C {\n    function f() public {\n\n\n/* 😀 */ missing;\n    }\n}";
        let doc = Document::new(source.into(), 1);
        let diagnostics = get_diagnostics(&doc);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "Undefined variable: `missing`");
        assert_eq!(
            diagnostics[0].range,
            Range::new(Position::new(4, 9), Position::new(4, 16))
        );
    }

    #[test]
    fn offset_at_inverts_position_at_on_non_ascii_line() {
        let source = "contract C {\n/* 😀 é */ uint256 x;\n}";
        let doc = Document::new(source.into(), 1);
        let offset = source.find("uint256").unwrap();
        let (line, character) = doc.position_at(offset);
        assert_eq!((line, character), (1, 11));
        assert_eq!(doc.offset_at(line, character), Some(offset));
    }

    #[test]
    fn parse_error_at_eof_uses_display_message_and_valid_range() {
        let source = "contract C {\n";
        let doc = Document::new(source.into(), 1);
        let diagnostics = get_diagnostics(&doc);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(
            diagnostics[0].message,
            solscript_parser::parse(source).unwrap_err().to_string()
        );
        assert_eq!(
            diagnostics[0].range,
            Range::new(Position::new(1, 0), Position::new(1, 0))
        );
    }

    #[test]
    fn tuple_error_only_appears_after_clean_type_check() {
        let mut doc = Document::new("contract C { (uint256, bool) pair; }".into(), 1);
        let diagnostics = get_diagnostics(&doc);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "Unsupported feature: Tuple types");

        doc.update(
            "contract C { (uint256, bool) pair; function f() public { missing; } }".into(),
            2,
        );
        let diagnostics = get_diagnostics(&doc);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "Undefined variable: `missing`");
    }
}
