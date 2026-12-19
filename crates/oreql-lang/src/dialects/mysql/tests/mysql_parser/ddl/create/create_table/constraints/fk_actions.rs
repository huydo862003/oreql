use super::*;

/// CREATE TABLE with REFERENCES ON DELETE CASCADE
#[test]
fn mysql__fk_on_delete_cascade() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT REFERENCES s(id) ON DELETE CASCADE)",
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
      (KeywordInt "INT"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "s"))
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "id")))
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
fn mysql__fk_on_update_set_null() {
  assert_tree!(
    MysqlDialect,
    "CREATE TABLE t (a INT REFERENCES s(id) ON UPDATE SET NULL)",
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
      (KeywordInt "INT"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (TableReference
        (Whitespace " ")
        (Identifier "s"))
      (LParen "(")
      (OrderedExpression
        (ColumnReference
          (Identifier "id")))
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
