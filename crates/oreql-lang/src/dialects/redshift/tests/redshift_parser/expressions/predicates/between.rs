use super::*;

#[test]
fn redshift__between__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "age BETWEEN 18 AND 65",
    r#"(BetweenExpression
  (Identifier "age")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "18"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "65")))"#
  );
}

#[test]
fn redshift__not_between__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "age NOT BETWEEN 18 AND 65",
    r#"(BetweenExpression
  (Identifier "age")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "18"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "65")))"#
  );
}
