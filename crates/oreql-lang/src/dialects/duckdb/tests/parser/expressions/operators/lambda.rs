use super::*;

#[test]
fn duckdb__expr__lambda__multi_param__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "(x, y) -> x + y",
    r#"(LambdaExpression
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
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

#[test]
fn duckdb__expr__lambda__in_list_transform__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT list_transform([1, 2, 3], x -> x * 2)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "list_transform")
        (LParen "(")
        (ArrayExpression
          (LBracket "[")
          (NumberLiteral
            (Number "1"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))
          (Comma ",")
          (NumberLiteral
            (Whitespace " ")
            (Number "3"))
          (RBracket "]"))
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
          (Identifier "x")
          (Whitespace " ")
          (Arrow "->")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (Star "*"))
            (NumberLiteral
              (Whitespace " ")
              (Number "2"))))
        (RParen ")")))))"#
  );
}

#[test]
fn duckdb__expr__lambda__filter_function__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SELECT list_filter(arr, x -> x > 0) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "list_filter")
        (LParen "(")
        (Identifier "arr")
        (Comma ",")
        (LambdaExpression
          (Whitespace " ")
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
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn duckdb__expr__lambda__boolean_condition__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x -> x > 0",
    r#"(LambdaExpression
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
      (Number "0"))))"#
  );
}
