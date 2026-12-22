use super::*;

#[test]
fn postgres__select__order_by_using_operator__should_parse() {
  assert_tree!(
    "SELECT * FROM t ORDER BY x USING <",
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
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "x")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordUsing "USING")
        (Operator
          (Whitespace " ")
          (Lt "<"))))))"#
  );
}

#[test]
fn postgres__select__order_by_using_desc__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t ORDER BY a USING <",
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
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordUsing "USING")
        (Operator
          (Whitespace " ")
          (Lt "<"))))))"#
  );
}

#[test]
fn postgres__select__order_by_using_multi__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT * FROM t ORDER BY a USING >, b USING <",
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
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordUsing "USING")
        (Operator
          (Whitespace " ")
          (Gt ">"))))
    (Comma ",")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "b")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordUsing "USING")
        (Operator
          (Whitespace " ")
          (Lt "<"))))))"#
  );
}
