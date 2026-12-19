use super::*;

/* ON CONFLICT clause in table constraint */

/// CREATE TABLE with UNIQUE constraint and ON CONFLICT IGNORE
#[test]
fn sqlite__create_table__with_on_conflict_ignore__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE TABLE a (b, c, UNIQUE (b, c) ON CONFLICT IGNORE)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "a"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "b")
    (DataType))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "c")
    (DataType))
  (Comma ",")
  (UniqueConstraint
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (ColumnReference
        (Identifier "b")))
    (Comma ",")
    (OrderedExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "c")))
    (RParen ")")
    (Whitespace " ")
    (KeywordOn "ON")
    (Whitespace " ")
    (KeywordConflict "CONFLICT")
    (Whitespace " ")
    (KeywordIgnore "IGNORE"))
  (RParen ")"))"#
  );
}
