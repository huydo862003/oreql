use super::*;

#[test]
fn duckdb__subquery__derived_table__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT * FROM (SELECT id FROM t) sub",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "id")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "sub")))))"#
  );
}
