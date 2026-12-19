use super::*;

#[test]
fn tsql__create_index__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX ix_t_a ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_a")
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

#[test]
fn tsql__create_index__composite_asc_desc__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE INDEX ix_t_ab ON dbo.t (a ASC, b DESC)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "ix_t_ab")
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
