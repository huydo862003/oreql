use super::*;

/// Scalar subquery in SELECT list
#[test]
fn base__subquery__scalar_in_select__should_parse() {
  assert_tree!(
    "SELECT (SELECT 1) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
