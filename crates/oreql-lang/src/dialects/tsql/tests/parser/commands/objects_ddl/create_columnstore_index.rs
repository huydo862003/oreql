use super::*;

#[test]
fn tsql__commands__create_clustered_columnstore_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CLUSTERED COLUMNSTORE INDEX cci_t ON dbo.t",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordClustered "CLUSTERED")
    (Whitespace " ")
    (KeywordColumnstore "COLUMNSTORE"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "cci_t")
  (Whitespace " ")
  (KeywordOn "ON")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_columnstore_index__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE NONCLUSTERED COLUMNSTORE INDEX ncci_sales ON sales.orders (order_id, amount)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED")
    (Whitespace " ")
    (KeywordColumnstore "COLUMNSTORE"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ncci_sales")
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
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "amount"))
  (RParen ")"))"#
  );
}
