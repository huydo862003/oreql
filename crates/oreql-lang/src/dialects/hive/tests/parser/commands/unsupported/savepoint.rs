use super::*;
use crate::OreqlDiagnosticKind;

/// SAVEPOINT is a transaction command - Hive does not support it
/// SAVEPOINT tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__savepoint__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "SAVEPOINT sp1",
    r#"(ErrorNode
  (Identifier "SAVEPOINT")
  (Whitespace " ")
  (Identifier "sp1"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
