use super::*;
use crate::OreqlDiagnosticKind;

/// DEALLOCATE is a prepared statement cleanup command: mysql does not support it
/// DEALLOCATE tokenizes as Identifier, producing ErrorNode
#[test]
fn mysql__commands__deallocate__parses_as_error_node() {
  assert_tree!(
    MysqlDialect,
    "DEALLOCATE stmt",
    r#"(ErrorNode
  (Identifier "DEALLOCATE")
  (Whitespace " ")
  (Identifier "stmt"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
