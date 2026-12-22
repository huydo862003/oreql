use super::*;

/// Snowflake supports COPY INTO with its own syntax: the PostgreSQL-style COPY form
/// is not Snowflake SQL but parses via the inherited base dialect handler as CopyStatement
/// This test documents the actual parse behavior
#[test]
fn snowflake__commands__copy__parses_as_copy_statement() {
  assert_tree!(
    SnowflakeDialect,
    "COPY users FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "users")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'/tmp/data.csv'")))"#,
    vec![]
  );
}
