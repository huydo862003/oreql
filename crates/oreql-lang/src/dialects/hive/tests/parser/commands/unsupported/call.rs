use super::*;
use crate::OreqlDiagnosticKind;

/// CALL is not a supported statement in Hive: produces ErrorNode
#[test]
fn hive__commands__call__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "CALL my_proc('arg1')",
    r#"(ErrorNode
  (Identifier "CALL")
  (Whitespace " ")
  (Identifier "my_proc")
  (LParen "(")
  (String "'arg1'")
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
