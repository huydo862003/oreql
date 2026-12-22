use super::*;

#[test]
fn postgres__create_index__include__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx_t_a ON t (a) INCLUDE (b)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_t_a")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "b")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__include_multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (a) INCLUDE (b, c, d)",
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
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__include_unique__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNIQUE INDEX idx ON t (a) INCLUDE (b)",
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
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "b")
  (RParen ")"))"#
  );
}
