use super::*;

/// CREATE TEMP TABLE for temporary table creation
#[test]
fn sqlite__temp_table() {
  assert_tree!(
    SqliteDialect,
    "CREATE TEMP TABLE t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTemporary "TEMP")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INTEGER")))
  (RParen ")"))"#
  );
}
