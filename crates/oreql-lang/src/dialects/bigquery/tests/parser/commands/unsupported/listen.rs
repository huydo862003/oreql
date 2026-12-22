use super::*;
use crate::OreqlDiagnosticKind;

/// LISTEN is a PostgreSQL-specific command for subscribing to a notification channel
/// bigquery does not have this command - LISTEN tokenizes as Identifier, producing ErrorNode
#[test]
fn bigquery__commands__listen__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "LISTEN channel_name",
    r#"(ErrorNode
  (Identifier "LISTEN")
  (Whitespace " ")
  (Identifier "channel_name"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
