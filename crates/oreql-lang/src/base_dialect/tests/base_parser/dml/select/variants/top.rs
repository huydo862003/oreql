use super::*;

/// SELECT TOP n
#[test]
fn base__select__top_n__should_parse() {
  assert_tree!(
    "SELECT TOP 10 a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10")))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// SELECT TOP n PERCENT
#[test]
fn base__select__top_percent__should_parse() {
  assert_tree!(
    "SELECT TOP 10 PERCENT a FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (TopClause
      (Whitespace " ")
      (KeywordTop "TOP")
      (NumberLiteral
        (Whitespace " ")
        (Number "10"))
      (Whitespace " ")
      (KeywordPercent "PERCENT"))
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}
