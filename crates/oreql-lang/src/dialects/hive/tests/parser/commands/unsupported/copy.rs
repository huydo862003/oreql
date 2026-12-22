use super::*;
use crate::OreqlDiagnosticKind;

/// COPY is a PostgreSQL/DuckDB command - Hive does not support it
/// COPY tokenizes as Identifier, producing ErrorNode
#[test]
fn hive__commands__copy__parses_as_error_node() {
  assert_tree!(
    HiveDialect,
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
