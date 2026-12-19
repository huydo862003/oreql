use super::*;

/// CREATE TABLE with WITHOUT ROWID property
#[test]
fn sqlite__without_rowid() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER PRIMARY KEY) WITHOUT ROWID",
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
      (KeywordPrimaryKey "PRIMARY KEY")))
  (RParen ")")
  (WithoutRowidProperty
    (Whitespace " ")
    (KeywordWithout "WITHOUT")
    (Whitespace " ")
    (KeywordRowid "ROWID")))"#
  );
}
