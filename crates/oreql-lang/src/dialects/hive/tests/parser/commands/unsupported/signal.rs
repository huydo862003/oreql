use super::*;
use crate::OreqlDiagnosticKind;

/// SIGNAL is an ISO SQL PSM command - Hive does not support it
/// SIGNAL tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__signal__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "SIGNAL my_error",
    r#"(ErrorNode
  (Identifier "SIGNAL")
  (Whitespace " ")
  (Identifier "my_error"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
