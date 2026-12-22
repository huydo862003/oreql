use super::*;
use crate::OreqlDiagnosticKind;

/// LISTEN is a PostgreSQL-specific command for subscribing to a notification channel
/// clickhouse does not have this command - LISTEN tokenizes as Identifier, producing ErrorNode
#[test]
fn clickhouse__commands__listen__parses_as_error_node() {
  assert_tree!(
    ClickhouseDialect,
    "LISTEN channel_name",
    r#"(ErrorNode
  (Identifier "LISTEN")
  (Whitespace " ")
  (Identifier "channel_name"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
