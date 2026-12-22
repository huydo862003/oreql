use super::*;
use crate::OreqlDiagnosticKind;

/// PRAGMA is a SQLite-specific maintenance statement
/// databricks does not support PRAGMA: it tokenizes as Identifier, producing ErrorNode
#[test]
fn databricks__commands__pragma__parses_as_error_node() {
  assert_tree!(
    DatabricksDialect,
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
