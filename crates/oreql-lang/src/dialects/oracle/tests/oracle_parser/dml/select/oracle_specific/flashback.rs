use super::*;

/// Oracle flashback query AS OF TIMESTAMP
#[test]
fn oracle__select__as_of_timestamp__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT * FROM t AS OF TIMESTAMP SYSDATE - 1",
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
        (KeywordTimestamp "TIMESTAMP")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "SYSDATE")
          (Operator
            (Whitespace " ")
            (Minus "-"))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))))"#
  );
}
