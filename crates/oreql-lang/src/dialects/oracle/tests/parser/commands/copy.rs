use super::*;

/// Oracle does not support PostgreSQL-style COPY command for bulk data transfer
/// However, COPY is a base dialect keyword so it parses as CopyStatement via base dispatch
/// This test documents the actual parse behavior
#[test]
fn oracle__commands__copy__parses_as_copy_statement() {
  assert_tree!(
    OracleDialect,
    "COPY my_table FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (Whitespace " ")
  (Identifier "my_table")
  (CopyDirectionClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (String "'/tmp/data.csv'")))"#,
    vec![]
  );
}
