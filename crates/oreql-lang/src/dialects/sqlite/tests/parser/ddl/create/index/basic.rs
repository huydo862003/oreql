use super::*;

/// SQLite CREATE INDEX basic and partial
#[test]
fn sqlite__create_index__basic__should_parse() {
  // basic
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
  // UNIQUE
  assert_tree!(
    SqliteDialect,
    "CREATE UNIQUE INDEX idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")"))"#
  );
}

/// SQLite CREATE INDEX partial (WHERE clause)
#[test]
fn sqlite__create_index__partial__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (col) WHERE col IS NOT NULL",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "col"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (Whitespace " ")
      (Identifier "col")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

/// SQLite expression index - CREATE INDEX with function expression
#[test]
fn sqlite__create_index__expression__should_parse() {
  assert_tree!(
    SqliteDialect,
    "CREATE INDEX idx ON t (lower(col))",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "lower")
      (LParen "(")
      (Identifier "col")
      (RParen ")")))
  (RParen ")"))"#
  );
}
