use super::*;

/// CREATE INDEX USING access method (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__create_index__using_gin__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t USING gin (search_vector)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "gin")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "search_vector"))
  (RParen ")"))"#
  );
}

/// CREATE INDEX USING btree with ASC/DESC ordering (Postgres-specific, expected to fail until implemented)
#[test]
fn postgres__create_index__using_btree_with_ordering__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE INDEX idx ON t USING btree (a ASC, b DESC)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "btree")
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a")
    (Whitespace " ")
    (KeywordAsc "ASC"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b")
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")"))"#
  );
}
