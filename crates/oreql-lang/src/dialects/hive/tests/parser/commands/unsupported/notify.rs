use super::*;
use crate::OreqlDiagnosticKind;

/// NOTIFY is a PostgreSQL-specific pub/sub command
/// hive does not support NOTIFY: it tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__notify__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "NOTIFY channel",
    r#"(ErrorNode
  (Identifier "NOTIFY")
  (Whitespace " ")
  (Identifier "channel"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
