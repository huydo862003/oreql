use super::*;
use crate::OreqlDiagnosticKind;

/// EXPLAIN is not a recognized statement keyword in this dialect
#[test]
fn bigquery__commands__explain__parses_as_error_node() {
  assert_tree!(
    BigqueryDialect,
    "EXPLAIN SELECT 1",
    r#"(ErrorNode
  (Identifier "EXPLAIN")
  (Whitespace " ")
  (KeywordSelect "SELECT")
  (Whitespace " ")
  (Number "1"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
