use super::*;

/// ClickHouse COLUMNS(lambda c: condition): colon-lambda syntax
#[test]
fn clickhouse__expr__columns_lambda_colon__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT COLUMNS(lambda c: c > 0) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "COLUMNS")
        (LParen "(")
        (LambdaExpression
          (KeywordLambda "lambda")
          (Whitespace " ")
          (Identifier "c")
          (Colon ":")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "c")
            (Operator
              (Whitespace " ")
              (Gt ">"))
            (NumberLiteral
              (Whitespace " ")
              (Number "0"))))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse COLUMNS(*) APPLY(func): APPLY postfix modifier
#[test]
fn clickhouse__expr__columns_apply__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT COLUMNS(*) APPLY(toString) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (ApplyExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "COLUMNS")
          (LParen "(")
          (StarExpression
            (Star "*"))
          (RParen ")"))
        (Whitespace " ")
        (KeywordApply "APPLY")
        (LParen "(")
        (Identifier "toString")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
