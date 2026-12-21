use super::*;

#[test]
fn oracle__subquery__derived_table__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT d.x FROM (SELECT a AS x FROM t) d",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "d")
        (Dot ".")
        (Identifier "x"))))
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
                (AliasExpression
                  (Whitespace " ")
                  (KeywordA "a")
                  (Whitespace " ")
                  (KeywordAs "AS")
                  (Whitespace " ")
                  (Identifier "x"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (Whitespace " ")
        (Identifier "d")))))"#
  );
}
