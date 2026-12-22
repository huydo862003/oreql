use super::*;
use crate::OreqlDiagnosticKind;

/// USE db is not a BigQuery command: produces ErrorNode
#[test]
fn bigquery__commands__use_statement__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "USE mydb",
    r#"(ErrorNode
  (Identifier "USE")
  (Whitespace " ")
  (Identifier "mydb"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
