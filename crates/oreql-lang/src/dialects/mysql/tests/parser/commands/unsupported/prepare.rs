use super::*;
use crate::OreqlDiagnosticKind;

/// PREPARE is a prepared statement command: mysql does not support it
/// PREPARE tokenizes as Identifier, producing ErrorNode
#[test]
fn mysql__commands__prepare__parses_as_error_node() {
  assert_tree!(
    MysqlDialect,
    "PREPARE stmt",
    r#"(ErrorNode
  (Identifier "PREPARE")
  (Whitespace " ")
  (Identifier "stmt"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
