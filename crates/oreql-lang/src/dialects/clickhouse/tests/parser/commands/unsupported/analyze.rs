use super::*;
use crate::OreqlDiagnosticKind;

/// ANALYZE TABLE is not a ClickHouse command - ANALYZE tokenizes as Identifier, producing ErrorNode
#[test]
fn clickhouse__commands__analyze__parses_as_error_node() {
  assert_tree!(
    ClickhouseDialect,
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
