use super::*;
use crate::OreqlDiagnosticKind;

/// PRAGMA is a SQLite-specific maintenance statement
/// mysql does not support PRAGMA: it tokenizes as Identifier, producing ErrorNode
#[test]
fn mysql__commands__pragma__parses_as_error_node() {
  assert_tree!(
    MysqlDialect,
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
