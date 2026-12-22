use super::*;

/// Trino TRY, TRANSFORM, FILTER, IF, REDUCE lambda functions
#[test]
fn trino__select__lambda_functions__should_parse() {
  // TRY(expr): returns NULL on error
  assert_tree!(
    TrinoDialect,
    "SELECT TRY(1/0)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "TRY")
        (LParen "(")
        (BinaryExpression
          (NumberLiteral
            (Number "1"))
          (Operator
            (Slash "/"))
          (NumberLiteral
            (Number "0")))
        (RParen ")")))))"#
  );
  // TRANSFORM(arr, x -> expr)
  assert_tree!(
    TrinoDialect,
    "SELECT TRANSFORM(arr, x -> x + 1)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "TRANSFORM")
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
              (Plus "+"))
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (RParen ")")))))"#
  );
  // FILTER(arr, x -> cond)
  assert_tree!(
    TrinoDialect,
    "SELECT FILTER(arr, x -> x > 0)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordFilter "FILTER")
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
        (RParen ")")))))"#
  );
  // IF(cond, true_val, false_val)
  assert_tree!(
    TrinoDialect,
    "SELECT IF(1 = 1, 'yes', 'no')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (KeywordIf "IF")
        (LParen "(")
        (BinaryExpression
          (NumberLiteral
            (Number "1"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'yes'"))
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'no'"))
        (RParen ")")))))"#
  );
}

#[test]
fn trino__select__reduce_multi_param_lambda__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT REDUCE(arr, 0, (acc, x) -> acc + x, s -> s)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "REDUCE")
        (LParen "(")
        (Identifier "arr")
        (Comma ",")
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))
        (Comma ",")
        (LambdaExpression
          (TupleExpression
            (Whitespace " ")
            (LParen "(")
            (Identifier "acc")
            (Comma ",")
            (Whitespace " ")
            (Identifier "x")
            (RParen ")"))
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
        (LambdaExpression
          (Whitespace " ")
          (Identifier "s")
          (Whitespace " ")
          (Arrow "->")
          (Whitespace " ")
          (Identifier "s"))
        (RParen ")")))))"#
  );
}
