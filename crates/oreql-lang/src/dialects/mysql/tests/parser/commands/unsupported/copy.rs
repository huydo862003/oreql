use super::*;
use crate::OreqlDiagnosticKind;

/// COPY is a PostgreSQL/DuckDB command - MySQL has the COPY keyword
/// but no parser handler for this form, producing ErrorNode
#[test]
fn mysql__commands__copy__parses_as_error_node() {
  assert_tree!(
    MysqlDialect,
    "COPY users FROM '/tmp/data.csv'",
    r#"(ErrorNode
  (Identifier "COPY")
  (Whitespace " ")
  (Identifier "users")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'/tmp/data.csv'"))"#,
    vec![OreqlDiagnosticKind::ExpectedStatement]
  );
}
