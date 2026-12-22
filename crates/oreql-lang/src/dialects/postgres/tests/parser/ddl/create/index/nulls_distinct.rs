use super::*;

#[test]
fn postgres__create_index__nulls_not_distinct__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNIQUE INDEX idx ON t (a) NULLS NOT DISTINCT",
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
  (NullsDistinctClause
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordDistinct "DISTINCT")))"#
  );
}

#[test]
fn postgres__create_index__nulls_distinct_multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNIQUE INDEX idx ON t (a, b) NULLS DISTINCT",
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
  (RParen ")")
  (NullsDistinctClause
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (KeywordDistinct "DISTINCT")))"#
  );
}
