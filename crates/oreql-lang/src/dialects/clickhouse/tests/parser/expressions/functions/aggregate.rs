use super::*;

/// ClickHouse `groupArray(col)`: aggregate that collects values into an array
#[test]
fn clickhouse__expr__group_array__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT groupArray(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "groupArray")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `groupUniqArray(col)`: aggregate that collects unique values into an array
#[test]
fn clickhouse__expr__group_uniq_array__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT groupUniqArray(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "groupUniqArray")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `topK(10)(col)`: parameterized top-K aggregate (curried call syntax)
#[test]
fn clickhouse__expr__top_k_parameterized_aggregate__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT topK(10)(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "topK")
          (LParen "(")
          (NumberLiteral
            (Number "10"))
          (RParen ")"))
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `uniqExact(col)`: exact cardinality aggregate
#[test]
fn clickhouse__expr__uniq_exact__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT uniqExact(col) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "uniqExact")
        (LParen "(")
        (Identifier "col")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `countIf(col > 0)`: conditional count aggregate
#[test]
fn clickhouse__expr__count_if__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT countIf(col > 0) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "countIf")
        (LParen "(")
        (BinaryExpression
          (Identifier "col")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `sumIf(col, col > 0)`: conditional sum aggregate
#[test]
fn clickhouse__expr__sum_if__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT sumIf(col, col > 0) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "sumIf")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "col")
          (Operator
            (Whitespace " ")
            (Gt ">"))
          (NumberLiteral
            (Whitespace " ")
            (Number "0")))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
