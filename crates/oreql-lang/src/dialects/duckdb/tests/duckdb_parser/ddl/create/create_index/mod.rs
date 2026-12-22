use super::*;

#[test]
fn duckdb__create_index__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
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
}

#[test]
fn duckdb__create_index__unique__should_parse() {
  assert_tree!(
    DuckdbDialect,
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

#[test]
fn duckdb__create_index__if_not_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX IF NOT EXISTS idx ON t (col)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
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

#[test]
fn duckdb__create_index__multi_column__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX idx ON t (a, b, c)",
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
    (Identifier "a"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "c"))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_index__expression__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX idx ON t (lower(name))",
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
      (Identifier "name")
      (RParen ")")))
  (RParen ")"))"#
  );
}

#[test]
fn duckdb__create_index__partial__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE INDEX idx ON t (id) WHERE active = true",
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
    (Identifier "id"))
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#
  );
}
