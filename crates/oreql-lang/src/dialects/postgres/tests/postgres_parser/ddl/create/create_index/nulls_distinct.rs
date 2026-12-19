use super::*;

#[test]
fn postgres__create_index__unique_nulls_not_distinct__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE UNIQUE INDEX idx_email ON t (email) NULLS NOT DISTINCT",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_email")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "email"))
  (RParen ")")
  (Whitespace " ")
  (KeywordNulls "NULLS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT"))"#
  );
}
