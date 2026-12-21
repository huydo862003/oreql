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
