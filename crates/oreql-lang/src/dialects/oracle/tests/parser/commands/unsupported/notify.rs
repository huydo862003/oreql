use super::*;
use crate::OreqlDiagnosticKind;

/// NOTIFY is a PostgreSQL-specific pub/sub command
/// oracle does not support NOTIFY: it tokenizes as Identifier, producing ErrorNode
#[test]
fn oracle__commands__notify__parses_as_error_node() {
  assert_tree!(
    OracleDialect,
    "NOTIFY channel",
    r#"(ErrorNode
  (Identifier "NOTIFY")
  (Whitespace " ")
  (Identifier "channel"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
