use super::*;

#[test]
fn oracle__between__basic__should_parse() {
  assert_expression!(
    OracleDialect,
    "x BETWEEN 1 AND 10",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}
