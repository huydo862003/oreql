use super::*;

#[test]
fn base__create_index__on_schema_qualified_table__should_parse() {
  assert_tree!(
    "CREATE INDEX idx ON myschema.t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__schema_qualified_unique__should_parse() {
  assert_tree!(
    "CREATE UNIQUE INDEX sales.idx_order_date ON sales.orders (order_date)",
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
    (Identifier "idx_order_date"))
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
    (Identifier "order_date"))
  (RParen ")"))"#
  );
}

#[test]
fn base__create_index__schema_qualified_multi__should_parse() {
  assert_tree!(
    "CREATE INDEX public.idx_name ON public.users (last_name, first_name)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (DotExpression
    (Whitespace " ")
    (Identifier "public")
    (Dot ".")
    (Identifier "idx_name"))
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "public")
    (Dot ".")
    (Identifier "users"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "last_name"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "first_name"))
  (RParen ")"))"#
  );
}
