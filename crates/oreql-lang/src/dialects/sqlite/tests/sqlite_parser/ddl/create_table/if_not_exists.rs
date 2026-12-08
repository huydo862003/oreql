use super::*;

/// CREATE TABLE with IF NOT EXISTS guard
#[test]
fn if_not_exists() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE IF NOT EXISTS t (a INTEGER)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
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
