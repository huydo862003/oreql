use super::*;

#[test]
fn redshift__select__top__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT TOP 10 id, name FROM t WHERE id > 0",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))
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
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

#[test]
fn redshift__select__top_percent__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT TOP 50 PERCENT id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "50"))
      (Whitespace " ")
      (KeywordPercent "PERCENT"))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn redshift__select__top_subexpr__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT TOP 5 id FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "5")))
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
