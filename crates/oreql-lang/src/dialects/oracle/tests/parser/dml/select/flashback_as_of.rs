use super::*;

#[test]
fn oracle__select__flashback_as_of_timestamp__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM emp AS OF TIMESTAMP SYSTIMESTAMP - INTERVAL '1' HOUR",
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
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "emp")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordOf "OF")
        (Whitespace " ")
        (KeywordTimestamp "TIMESTAMP")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "SYSTIMESTAMP")
          (Operator
            (Whitespace " ")
            (Minus "-"))
          (IntervalLiteral
            (Whitespace " ")
            (KeywordInterval "INTERVAL")
            (StringLiteral
              (Whitespace " ")
              (String "'1'"))
            (Whitespace " ")
            (Identifier "HOUR")))))))"#
  );
}

#[test]
fn oracle__select__flashback_as_of_scn__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t AS OF SCN 12345",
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
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "t")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordOf "OF")
        (Whitespace " ")
        (Identifier "SCN")
        (NumberLiteral
          (Whitespace " ")
          (Number "12345"))))))"#
  );
}

#[test]
fn oracle__select__flashback_as_of_scn_expr__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT id FROM orders AS OF SCN 99999",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableSampleExpression
        (Whitespace " ")
        (Identifier "orders")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (KeywordOf "OF")
        (Whitespace " ")
        (Identifier "SCN")
        (NumberLiteral
          (Whitespace " ")
          (Number "99999"))))))"#
  );
}
