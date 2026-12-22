use super::*;
use crate::OreqlDiagnosticKind;

/// ANALYZE TABLE is not a BigQuery command: produces ErrorNode
#[test]
fn bigquery__commands__analyze__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "ANALYZE TABLE t",
    r#"(ErrorNode
  (Identifier "ANALYZE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
