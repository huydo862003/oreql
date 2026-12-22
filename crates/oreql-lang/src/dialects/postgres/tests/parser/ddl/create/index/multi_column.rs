use super::*;

/// CREATE INDEX on multiple columns
#[test]
fn postgres__create_index__multi_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (a, b)",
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
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__multi_column_desc__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (a DESC, b ASC)",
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
    (Identifier "a")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__multi_column_unique__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNIQUE INDEX idx ON t (a, b, c)",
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
