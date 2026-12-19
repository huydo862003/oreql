use super::*;

/// CREATE TABLE with AUTOINCREMENT on INTEGER PRIMARY KEY
#[test]
fn sqlite__autoincrement() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER PRIMARY KEY AUTOINCREMENT)",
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
      (KeywordInt "INTEGER"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY"))
    (AutoIncrementConstraint
      (Whitespace " ")
      (KeywordAutoIncrement "AUTOINCREMENT")))
  (RParen ")"))"#
  );
}
