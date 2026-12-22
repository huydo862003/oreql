use super::*;
use crate::OreqlDiagnosticKind;

/// Trino `MATCH_RECOGNIZE` clause is not supported: produces ErrorNode
#[test]
fn trino__select__match_recognize__parses_as_error_node() {
  assert_tree!(
    TrinoDialect,
    "MATCH_RECOGNIZE(id)",
    r#"(ErrorNode
  (Identifier "MATCH_RECOGNIZE")
  (LParen "(")
  (Identifier "id")
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
