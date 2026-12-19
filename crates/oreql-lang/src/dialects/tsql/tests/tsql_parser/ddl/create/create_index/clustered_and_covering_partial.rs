use super::*;

#[test]
fn tsql__create_index__clustered_and_unique_clustered__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CLUSTERED INDEX ix_t_id ON dbo.t (id); CREATE UNIQUE CLUSTERED INDEX ix_v_id ON dbo.v (id)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordClustered "CLUSTERED"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_id")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "id"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__create_index__covering_and_partial__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE NONCLUSTERED INDEX ix_t_cov ON dbo.t (a, b) INCLUDE (c, d) WHERE active = 1",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordNonclustered "NONCLUSTERED"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_cov")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (Comma ",")
  (OrderedExpression
    (Whitespace " ")
    (Identifier "b"))
  (RParen ")")
  (Whitespace " ")
  (KeywordInclude "INCLUDE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "c")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d")
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
