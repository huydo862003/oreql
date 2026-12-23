use super::*;

#[test]
fn redshift__select__join__cross__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT a.x, b.y FROM a CROSS JOIN b",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "x"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Identifier "y"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "b")))))"#
  );
}

#[test]
fn redshift__select__join__case_in_order_by__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT id, name FROM t ORDER BY CASE WHEN status = 1 THEN 0 ELSE 1 END, name",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (CaseExpression
        (Whitespace " ")
        (KeywordCase "CASE")
        (WhenClause
          (Whitespace " ")
          (KeywordWhen "WHEN")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "status")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))
          (Whitespace " ")
          (KeywordThen "THEN")
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (ElseClause
          (Whitespace " ")
          (KeywordElse "ELSE")
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (Whitespace " ")
        (KeywordEnd "END")))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "name"))))"#
  );
}
