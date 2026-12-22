use super::*;

/// ClickHouse arraySort([func], arr): sort an array optionally using a comparator lambda
#[test]
fn clickhouse__array_sort__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arraySort(arr)",
    r#"(CallExpression
  (Identifier "arraySort")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// ClickHouse arraySort with lambda comparator
#[test]
fn clickhouse__array_sort__with_lambda__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arraySort((x, y) -> y - x, arr)",
    r#"(CallExpression
  (Identifier "arraySort")
  (LParen "(")
  (LambdaExpression
    (TupleExpression
      (LParen "(")
      (Identifier "x")
      (Comma ",")
      (Whitespace " ")
      (Identifier "y")
      (RParen ")"))
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "y")
      (Operator
        (Whitespace " ")
        (Minus "-"))
      (Whitespace " ")
      (Identifier "x")))
  (Comma ",")
  (Whitespace " ")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// ClickHouse arrayCumSum([func], arr): cumulative sum of array elements
#[test]
fn clickhouse__array_cum_sum__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arrayCumSum(arr)",
    r#"(CallExpression
  (Identifier "arrayCumSum")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// ClickHouse arrayFill(func, arr): fill array elements conditionally using a lambda
#[test]
fn clickhouse__array_fill__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arrayFill(x -> x > 0, arr)",
    r#"(CallExpression
  (Identifier "arrayFill")
  (LParen "(")
  (LambdaExpression
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (Comma ",")
  (Whitespace " ")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// ClickHouse arrayFold(lambda, arr, init): fold/reduce over array
#[test]
fn clickhouse__array_fold__basic__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arrayFold(acc, x -> acc + x, arr, 0)",
    r#"(CallExpression
  (Identifier "arrayFold")
  (LParen "(")
  (Identifier "acc")
  (Comma ",")
  (LambdaExpression
    (Whitespace " ")
    (Identifier "x")
    (Whitespace " ")
    (Arrow "->")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "acc")
      (Operator
        (Whitespace " ")
        (Plus "+"))
      (Whitespace " ")
      (Identifier "x")))
  (Comma ",")
  (Whitespace " ")
  (Identifier "arr")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

/// ClickHouse `arrayMap(x -> x + 1, arr)`: higher-order array map with lambda
#[test]
fn clickhouse__expr__array_map_lambda__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT arrayMap(x -> x + 1, arr) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "arrayMap")
        (LParen "(")
        (LambdaExpression
          (Identifier "x")
          (Whitespace " ")
          (Arrow "->")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (Comma ",")
        (Whitespace " ")
        (Identifier "arr")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ClickHouse `arrayFilter(x -> x > 0, arr)`: higher-order array filter with lambda
#[test]
fn clickhouse__expr__array_filter_lambda__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT arrayFilter(x -> x > 0, arr) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "arrayFilter")
        (LParen "(")
        (LambdaExpression
          (Identifier "x")
          (Whitespace " ")
          (Arrow "->")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (Gt ">"))
            (NumberLiteral
              (Whitespace " ")
              (Number "0"))))
        (Comma ",")
        (Whitespace " ")
        (Identifier "arr")
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
