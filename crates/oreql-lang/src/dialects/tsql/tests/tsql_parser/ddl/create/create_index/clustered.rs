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
  (DotExpression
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
