use super::*;

#[test]
fn redshift__subquery__scalar__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT (SELECT MAX(salary) FROM t) AS max_sal",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (AliasExpression
        (SubqueryExpression
          (Whitespace " ")
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (CallExpression
                  (Whitespace " ")
                  (Identifier "MAX")
                  (LParen "(")
                  (Identifier "salary")
                  (RParen ")"))))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "max_sal")))))"#
  );
}
