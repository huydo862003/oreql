use super::*;

/// Trino SHOW COLUMNS FROM t lists columns in a table
#[test]
fn trino__commands__show__columns_from__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SHOW COLUMNS FROM t",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordColumns "COLUMNS")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "t")))"#
  );
}
