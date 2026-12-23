use super::*;

#[test]
fn duckdb__subquery__scalar__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT (SELECT 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubqueryExpression
        (Whitespace " ")
        (LParen "(")
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (NumberLiteral
                (Whitespace " ")
                (Number "1")))))
        (RParen ")")))))"#
  );
}
