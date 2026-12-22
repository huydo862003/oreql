use super::*;
use crate::OreqlDiagnosticKind;

/// PRAGMA is a SQLite-specific maintenance statement
/// clickhouse does not support PRAGMA: it tokenizes as Identifier, producing ErrorNode
#[test]
fn clickhouse__commands__pragma__parses_as_error_node() {
  assert_tree!(
    ClickhouseDialect,
    "PRAGMA table_info(t)",
    r#"(ErrorNode
  (Identifier "PRAGMA")
  (Whitespace " ")
  (Identifier "table_info")
  (LParen "(")
  (Identifier "t")
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
