use super::*;
use crate::OreqlDiagnosticKind;

/// VACUUM is a PostgreSQL-specific maintenance command
/// bigquery does not support VACUUM: it tokenizes as Identifier, producing ErrorNode
#[test]
fn bigquery__commands__vacuum__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "VACUUM t",
    r#"(ErrorNode
  (Identifier "VACUUM")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
