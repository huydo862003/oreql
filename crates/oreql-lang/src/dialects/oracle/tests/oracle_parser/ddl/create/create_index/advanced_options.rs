use super::*;

#[test]
fn oracle__create_index__reverse_and_tablespace_online_parallel__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx_rev ON t (id) REVERSE",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_rev")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "id"))
  (RParen ")")
  (Whitespace " ")
  (KeywordReverse "REVERSE"))"#
  );
  assert_tree!(
    OracleDialect,
    "CREATE INDEX idx_opts ON t (LOWER(email) DESC) TABLESPACE ts_idx ONLINE PARALLEL 4",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_opts")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (CallExpression
      (Identifier "LOWER")
      (LParen "(")
      (Identifier "email")
      (RParen ")"))
    (Whitespace " ")
    (KeywordDesc "DESC"))
  (RParen ")")
  (Whitespace " ")
  (KeywordTablespace "TABLESPACE")
  (Whitespace " ")
  (Identifier "ts_idx")
  (Whitespace " ")
  (KeywordOnline "ONLINE")
  (Whitespace " ")
  (KeywordParallel "PARALLEL")
  (NumberLiteral
    (Whitespace " ")
    (Number "4")))"#
  );
}

#[test]
fn oracle__create_index__bitmap_join_index__should_parse() {
  assert_tree!(
    OracleDialect,
    "CREATE BITMAP INDEX idx_bm_join ON orders (c.region) FROM orders o, customers c WHERE o.cust_id = c.id",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordBitmap "BITMAP"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx_bm_join")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "orders"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (DotExpression
      (Identifier "c")
      (Dot ".")
      (Identifier "region")))
  (RParen ")")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "orders"))
        (Whitespace " ")
        (Identifier "o")))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "customers"))
        (Whitespace " ")
        (Identifier "c"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "o")
        (Dot ".")
        (Identifier "cust_id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "c")
        (Dot ".")
        (Identifier "id")))))"#
  );
}
