use super::*;

#[test]
fn tsql__expressions__next_value_for_over__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEXT VALUE FOR dbo.seq_id OVER (ORDER BY id)",
    r#"(NextValueForExpression
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordFor "FOR")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "seq_id"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (OrderByClause
      (KeywordOrderBy "ORDER BY")
      (OrderedExpression
        (Whitespace " ")
        (Identifier "id")))
    (RParen ")")))"#
  );
}
