use super::*;
use crate::OreqlDiagnosticKind;

/// NOTIFY is a PostgreSQL-specific pub/sub command
/// tsql does not support NOTIFY: it tokenizes as Identifier, producing ErrorNode
#[test]
fn tsql__commands__notify__parses_as_error_node() {
  assert_tree!(
    TsqlDialect,
    "NOTIFY channel",
    r#"(ErrorNode
  (Identifier "NOTIFY")
  (Whitespace " ")
  (Identifier "channel"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
