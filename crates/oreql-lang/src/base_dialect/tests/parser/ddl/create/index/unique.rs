use super::*;

#[test]
fn base__create_index__with_unique_modifier__should_parse() {
  assert_tree!(
    "CREATE UNIQUE INDEX idx ON t (a)",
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
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__unique_multi_col__should_parse() {
  assert_tree!(
    "CREATE UNIQUE INDEX idx ON t (a, b)",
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
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__unique_schema_qualified__should_parse() {
  assert_tree!(
    "CREATE UNIQUE INDEX sales.idx_order ON sales.orders (order_id)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUnique "UNIQUE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "idx_order"))
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "sales")
    (Dot ".")
    (Identifier "orders"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "order_id"))
  (RParen ")"))"#
  );
}
