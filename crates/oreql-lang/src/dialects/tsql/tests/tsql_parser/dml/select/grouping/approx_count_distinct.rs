use super::*;

#[test]
fn tsql__select__approx_count_distinct__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT APPROX_COUNT_DISTINCT(user_id) FROM events",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "APPROX_COUNT_DISTINCT")
        (LParen "(")
        (Identifier "user_id")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "events"))))"#
  );
}
