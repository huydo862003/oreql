use super::*;
use crate::OreqlDiagnosticKind;

/// DEALLOCATE is a prepared statement cleanup command: hive does not support it
/// DEALLOCATE tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__deallocate__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "DEALLOCATE stmt",
    r#"(ErrorNode
  (Identifier "DEALLOCATE")
  (Whitespace " ")
  (Identifier "stmt"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
