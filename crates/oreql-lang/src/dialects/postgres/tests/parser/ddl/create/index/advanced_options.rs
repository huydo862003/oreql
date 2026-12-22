use super::*;

#[test]
fn postgres__create_index__only_partitioned__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx_only ON ONLY partitioned_t (id)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_only")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordOnly "ONLY")
  (Whitespace " ")
  (Identifier "partitioned_t")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "id"))
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_index__advanced_concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX CONCURRENTLY idx ON t (a) WHERE a IS NOT NULL",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (KeywordConcurrently "CONCURRENTLY")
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
