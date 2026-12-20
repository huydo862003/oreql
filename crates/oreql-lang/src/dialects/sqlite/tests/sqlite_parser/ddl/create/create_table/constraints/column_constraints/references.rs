use super::*;

/// CREATE TABLE with REFERENCES column constraint
#[test]
fn sqlite__references_constraint() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE t (a INTEGER REFERENCES other(id))",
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
      (KeywordInt "INTEGER"))
    (ReferencesConstraint
      (Whitespace " ")
      (KeywordReferences "REFERENCES")
      (Whitespace " ")
      (Identifier "other")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")")))
  (RParen ")"))"#
  );
}

/* generated column - virtual */
