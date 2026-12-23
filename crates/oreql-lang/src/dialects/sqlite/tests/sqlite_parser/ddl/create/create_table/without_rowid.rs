use super::*;

/// CREATE TABLE with WITHOUT ROWID property
#[test]
fn sqlite__create_table__without_rowid__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER PRIMARY KEY) WITHOUT ROWID",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInteger "INTEGER"))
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
