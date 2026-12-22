use super::*;

/// CREATE INDEX with WHERE clause (partial index)
#[test]
fn postgres__create_index__partial__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (a) WHERE a IS NOT NULL",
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
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (IsExpression
      (Whitespace " ")
      (Identifier "a")
      (Whitespace " ")
      (KeywordIs "IS")
      (Whitespace " ")
      (KeywordNot "NOT")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn postgres__create_index__partial_expr__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t (a) WHERE a > 0 AND b IS NOT NULL",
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
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (BinaryExpression
        (Whitespace " ")
        (Identifier "a")
        (Operator
          (Whitespace " ")
          (Gt ">"))
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))
      (Operator
        (Whitespace " ")
        (KeywordAnd "AND"))
      (IsExpression
        (Whitespace " ")
        (Identifier "b")
        (Whitespace " ")
        (KeywordIs "IS")
        (Whitespace " ")
        (KeywordNot "NOT")
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL"))))))"#
  );
}
