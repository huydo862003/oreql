use super::*;

/// ClickHouse `arrayJoin(arr)` to expand array into rows
#[test]
fn clickhouse__expr__array_join__should_parse() {
  assert_expression!(
    ClickhouseDialect,
    "arrayJoin(arr)",
    r#"(CallExpression
  (Identifier "arrayJoin")
  (LParen "(")
  (Identifier "arr")
  (RParen ")"))"#
  );
}

/// ClickHouse lambda expressions in higher-order functions (single-param and multi-param)
#[test]
fn clickhouse__expr__lambda__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT arrayFilter(x -> x > 0, arr), arrayMap((x, y) -> x + y, a, b)",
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
        (RParen ")"))
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "arrayMap")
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
            (Identifier "x")
            (Operator
              (Whitespace " ")
              (Plus "+"))
            (Whitespace " ")
            (Identifier "y")))
        (Comma ",")
        (Whitespace " ")
        (Identifier "a")
        (Comma ",")
        (Whitespace " ")
        (Identifier "b")
        (RParen ")")))))"#
  );
}

/// ClickHouse array element, map value via subscript, and tuple/JSON field via dot
#[test]
fn clickhouse__expr__subscript_and_dot__should_parse() {
  assert_tree!(
    ClickhouseDialect,
    "SELECT arr[1], m['key'], t.field",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "arr")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (RBracket "]"))
      (Comma ",")
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "m")
        (LBracket "[")
        (StringLiteral
          (String "'key'"))
        (RBracket "]"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "field")))))"#
  );
}
