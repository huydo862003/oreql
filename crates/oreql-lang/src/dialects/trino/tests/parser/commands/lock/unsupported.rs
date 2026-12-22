use super::*;
use crate::OreqlDiagnosticKind;

/// LOCK TABLE is a PostgreSQL-specific statement for explicit table locking
/// trino does not support LOCK TABLE - LOCK tokenizes as Identifier, producing ErrorNode
#[test]
fn trino__lock__table__parses_as_error_node() {
  assert_tree!(
    TrinoDialect,
    "LOCK TABLE t",
    r#"(ErrorNode
  (Identifier "LOCK")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
