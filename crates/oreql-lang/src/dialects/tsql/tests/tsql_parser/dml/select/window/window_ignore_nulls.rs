use super::*;

#[test]
fn tsql__select__first_value_ignore_nulls__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT FIRST_VALUE(val) IGNORE NULLS OVER (ORDER BY id) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (UnaryExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "FIRST_VALUE")
            (LParen "(")
            (Identifier "val")
            (RParen ")"))
          (Operator
            (Whitespace " ")
            (KeywordIgnore "IGNORE")
            (Whitespace " ")
            (KeywordNulls "NULLS")))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
