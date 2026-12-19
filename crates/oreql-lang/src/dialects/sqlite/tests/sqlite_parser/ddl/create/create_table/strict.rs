use super::*;

/// CREATE TABLE with STRICT property
#[test]
fn sqlite__strict() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER) STRICT",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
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
  (RParen ")")
  (StrictProperty
    (Whitespace " ")
    (KeywordStrict "STRICT")))"#
  );
}
