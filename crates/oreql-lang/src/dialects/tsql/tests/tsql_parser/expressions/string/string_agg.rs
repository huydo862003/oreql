use super::*;

#[test]
fn tsql__expressions__string_agg_within_group__should_parse() {
  assert_expression!(
    TsqlDialect,
    "STRING_AGG(name, ', ') WITHIN GROUP (ORDER BY name)",
    r#"(WithinGroupExpression
  (CallExpression
    (Identifier "STRING_AGG")
    (LParen "(")
    (Identifier "name")
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "', '"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordWithinGroup "WITHIN GROUP")
  (Whitespace " ")
  (LParen "(")
  (OrderByClause
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name")))
  (RParen ")"))"#
  );
}
