use super::*;

/// MySQL col DIV 3: integer division operator
#[test]
fn mysql__expr__div_operator__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT col DIV 3 FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (KeywordDiv "DIV"))
        (NumberLiteral
          (Whitespace " ")
          (Number "3")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// MySQL col XOR col2: logical XOR operator
#[test]
fn mysql__expr__xor_operator__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT col XOR col2 FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (KeywordXor "XOR"))
        (Whitespace " ")
        (Identifier "col2"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
