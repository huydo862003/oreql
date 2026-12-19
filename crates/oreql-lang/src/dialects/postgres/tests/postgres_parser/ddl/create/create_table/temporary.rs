use super::*;

/// CREATE TEMP TABLE for temporary table creation
#[test]
fn postgres__create_table__temporary__should_parse() {
  assert_tree!(
    PostgresDialect,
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
