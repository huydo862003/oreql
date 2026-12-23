use super::*;

#[test]
fn redshift__select__unpivot__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT * FROM t UNPIVOT (sales FOR quarter IN (q1, q2))",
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
      (UnpivotExpression
        (Whitespace " ")
        (Identifier "t")
        (UnpivotClause
          (Whitespace " ")
          (KeywordUnpivot "UNPIVOT")
          (Whitespace " ")
          (LParen "(")
          (Identifier "sales")
          (Whitespace " ")
          (KeywordFor "FOR")
          (InExpression
            (Whitespace " ")
            (Identifier "quarter")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "q1")
            (Comma ",")
            (Whitespace " ")
            (Identifier "q2")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
