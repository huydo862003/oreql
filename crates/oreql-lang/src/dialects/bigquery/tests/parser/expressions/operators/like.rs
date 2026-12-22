use super::*;

/// BigQuery LIKE ANY (p1, p2) quantified LIKE (LikeExpression with AnyExpression)
#[test]
fn bigquery__expr__like_any__should_parse() {
  assert_expression!(
    BigqueryDialect,
    "col LIKE ANY ('a%', 'b%')",
    r#"(LikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'a%'"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'b%'"))
      (RParen ")"))))"#
  );
}
