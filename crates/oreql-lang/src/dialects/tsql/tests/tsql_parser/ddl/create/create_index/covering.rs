use super::*;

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
  (DotExpression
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
