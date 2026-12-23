use super::*;

/// CREATE TABLE with REFERENCES ON DELETE CASCADE
#[test]
fn mysql__create_table__fk_on_delete_cascade__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT REFERENCES s(id) ON DELETE CASCADE)",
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
      (KeywordInt "INT"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "s")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (OnDeleteAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordDelete "DELETE")
        (Whitespace " ")
        (KeywordCascade "CASCADE"))))
  (RParen ")"))"#
  );
}

/// CREATE TABLE with REFERENCES ON UPDATE SET NULL
#[test]
fn mysql__create_table__fk_on_update_set_null__should_parse() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT REFERENCES s(id) ON UPDATE SET NULL)",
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
      (KeywordInt "INT"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "s")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")
      (OnUpdateAction
        (Whitespace " ")
        (KeywordOn "ON")
        (Whitespace " ")
        (KeywordUpdate "UPDATE")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (KeywordNull "NULL"))))
  (RParen ")"))"#
  );
}
