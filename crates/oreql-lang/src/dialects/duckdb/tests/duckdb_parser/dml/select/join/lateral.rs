use super::*;

#[test]
fn duckdb__select__join__lateral_subquery__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT t.id, sub.v FROM t, LATERAL (SELECT 1 AS v) sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "sub")
        (Dot ".")
        (Identifier "v"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))
    (Comma ",")
    (TableExpression
      (TableAliasExpression
        (LateralExpression
          (Whitespace " ")
          (KeywordLateral "LATERAL")
          (SubqueryExpression
            (Whitespace " ")
            (LParen "(")
            (SelectStatement
              (SelectClause
                (KeywordSelect "SELECT")
                (SelectExpressionList
                  (AliasExpression
                    (NumberLiteral
                      (Whitespace " ")
                      (Number "1"))
                    (Whitespace " ")
                    (KeywordAs "AS")
                    (Whitespace " ")
                    (Identifier "v")))))
            (RParen ")")))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
