use super::*;

/// SQLite FILTER (WHERE cond) on aggregate function
#[test]
fn sqlite__expr__aggregate_filter__should_parse() {
  assert_expression!(
    SqliteDialect,
    "COUNT(*) FILTER (WHERE col > 0)",
    r#"(FilterExpression
  (CallExpression
    (Identifier "COUNT")
    (LParen "(")
    (StarExpression
      (Star "*"))
    (RParen ")"))
  (Whitespace " ")
  (KeywordFilter "FILTER")
  (Whitespace " ")
  (LParen "(")
  (KeywordWhere "WHERE")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "col")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (RParen ")"))"#
  );
}
