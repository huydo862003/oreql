use super::*;

/// CREATE INDEX CONCURRENTLY (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__create_index__concurrently__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX CONCURRENTLY idx ON t (a)",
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
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}
