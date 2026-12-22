use super::*;
use crate::OreqlDiagnosticKind;

/// LISTEN is a PostgreSQL-specific command for subscribing to a notification channel
/// hive does not have this command - LISTEN tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__listen__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
    "LISTEN channel_name",
    r#"(ErrorNode
  (Identifier "LISTEN")
  (Whitespace " ")
  (Identifier "channel_name"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
