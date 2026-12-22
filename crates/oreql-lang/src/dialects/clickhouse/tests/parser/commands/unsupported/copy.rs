use super::*;
use crate::OreqlDiagnosticKind;

/// COPY tokenizes as Identifier in ClickHouse (fresh config), producing ErrorNode
#[test]
fn clickhouse__commands__copy__parses_as_error_node() {
  assert_tree!(
    ClickhouseDialect,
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
