use super::*;
use crate::OreqlDiagnosticKind;

/// PREPARE is a prepared statement command: hive does not support it
/// PREPARE tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__prepare__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "PREPARE stmt",
    r#"(ErrorNode
  (Identifier "PREPARE")
  (Whitespace " ")
  (Identifier "stmt"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
