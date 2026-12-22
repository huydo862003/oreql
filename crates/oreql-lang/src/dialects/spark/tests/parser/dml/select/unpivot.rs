use super::*;

/// Spark UNPIVOT - pivot columns back into rows
#[test]
fn spark__select__unpivot__should_parse() {
  assert_tree!(
    SparkDialect,
    "SELECT * FROM t UNPIVOT (sales FOR region IN (east, west))",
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
            (Identifier "region")
            (Whitespace " ")
            (KeywordIn "IN")
            (Whitespace " ")
            (LParen "(")
            (Identifier "east")
            (Comma ",")
            (Whitespace " ")
            (Identifier "west")
            (RParen ")"))
          (RParen ")"))))))"#
  );
}
