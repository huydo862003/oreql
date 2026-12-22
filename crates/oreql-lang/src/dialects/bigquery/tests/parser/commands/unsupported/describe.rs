use super::*;
use crate::OreqlDiagnosticKind;

/// DESCRIBE is not a BigQuery command: produces ErrorNode
#[test]
fn bigquery__commands__describe__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "DESCRIBE t",
    r#"(ErrorNode
  (Identifier "DESCRIBE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
