use super::*;
use crate::OreqlDiagnosticKind;

/// COPY tokenizes as Identifier in Trino (fresh config), producing ErrorNode
#[test]
fn trino__commands__copy__parses_as_error_node() {
  assert_tree!(
    TrinoDialect,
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
