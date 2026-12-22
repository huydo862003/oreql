use super::*;
use crate::OreqlDiagnosticKind;

/// ATTACH DATABASE is a SQLite-specific command
/// oracle does not support ATTACH: it tokenizes as Identifier, producing ErrorNode
#[test]
fn oracle__commands__attach__parses_as_error_node() {
  assert_tree!(
    OracleDialect,
    "ATTACH DATABASE 'file.db' AS db",
    r#"(ErrorNode
  (Identifier "ATTACH")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (String "'file.db'")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "db"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
