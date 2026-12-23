use super::*;

/// UNPIVOT: rotate columns into rows
#[test]
fn base__select__unpivot__should_parse() {
  assert_tree!(
    "SELECT * FROM sales UNPIVOT (amount FOR quarter IN (q1, q2)) AS u",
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
        (UnpivotExpression
          (Whitespace " ")
          (Identifier "sales")
          (UnpivotClause
            (Whitespace " ")
            (KeywordUnpivot "UNPIVOT")
            (Whitespace " ")
            (LParen "(")
            (Identifier "amount")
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
            (RParen ")")))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "u")))))"#
  );
}
