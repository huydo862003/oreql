use super::*;

#[test]
fn postgres__select__order_by_using_operator__should_parse() {
  assert_tree!(
    "SELECT * FROM t ORDER BY x USING <",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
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
