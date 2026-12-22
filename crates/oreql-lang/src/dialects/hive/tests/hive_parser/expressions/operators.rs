use super::*;

#[test]
fn hive__expression__addition__should_parse() {
  assert_expression!(
    HiveDialect,
    "x + y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__subtraction__should_parse() {
  assert_expression!(
    HiveDialect,
    "x - y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__multiplication__should_parse() {
  assert_expression!(
    HiveDialect,
    "x * y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Star "*"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__division__should_parse() {
  assert_expression!(
    HiveDialect,
    "x / y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__modulo__should_parse() {
  assert_expression!(
    HiveDialect,
    "x % y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__not_equal__should_parse() {
  assert_expression!(
    HiveDialect,
    "x <> y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Neq "<>"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__less_than_equal__should_parse() {
  assert_expression!(
    HiveDialect,
    "x <= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lte "<="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__greater_than_equal__should_parse() {
  assert_expression!(
    HiveDialect,
    "x >= y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gte ">="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__logical_and__should_parse() {
  assert_expression!(
    HiveDialect,
    "a AND b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__expression__logical_or__should_parse() {
  assert_expression!(
    HiveDialect,
    "a OR b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__expression__unary_not__should_parse() {
  assert_expression!(
    HiveDialect,
    "NOT flag",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (Whitespace " ")
  (Identifier "flag"))"#
  );
}

#[test]
fn hive__expression__unary_minus__should_parse() {
  assert_expression!(
    HiveDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "x"))"#
  );
}

#[test]
fn hive__expression__bitwise_and__should_parse() {
  assert_expression!(
    HiveDialect,
    "a & b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__expression__bitwise_or__should_parse() {
  assert_expression!(
    HiveDialect,
    "a | b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__expression__bitwise_xor__should_parse() {
  assert_expression!(
    HiveDialect,
    "a ^ b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Caret "^"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn hive__expression__bitwise_not__should_parse() {
  assert_expression!(
    HiveDialect,
    "~x",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (Identifier "x"))"#
  );
}

#[test]
fn hive__expression__rlike__should_parse() {
  assert_expression!(
    HiveDialect,
    "col RLIKE '^[a-z]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]+'")))"#
  );
}

#[test]
fn hive__expression__array_index__should_parse() {
  assert_expression!(
    HiveDialect,
    "arr[0]",
    r#"(SubscriptExpression
  (Identifier "arr")
  (LBracket "[")
  (NumberLiteral
    (Number "0"))
  (RBracket "]"))"#
  );
}

#[test]
fn hive__expression__regexp__alias__should_parse() {
  assert_expression!(
    HiveDialect,
    "col REGEXP '^[a-z]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordRlike "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]+'")))"#
  );
}

#[test]
fn hive__expression__map_subscript__should_parse() {
  assert_expression!(
    HiveDialect,
    "m['key']",
    r#"(SubscriptExpression
  (Identifier "m")
  (LBracket "[")
  (StringLiteral
    (String "'key'"))
  (RBracket "]"))"#
  );
}

#[test]
fn hive__expression__struct_field__should_parse() {
  assert_expression!(
    HiveDialect,
    "named_struct('x', 1, 'y', 2)",
    r#"(CallExpression
  (Identifier "named_struct")
  (LParen "(")
  (StringLiteral
    (String "'x'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'y'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__arithmetic_precedence__should_parse() {
  assert_expression!(
    HiveDialect,
    "a + b * c - d / e",
    r#"(BinaryExpression
  (BinaryExpression
    (Identifier "a")
    (Operator
      (Whitespace " ")
      (Plus "+"))
    (BinaryExpression
      (Whitespace " ")
      (Identifier "b")
      (Operator
        (Whitespace " ")
        (Star "*"))
      (Whitespace " ")
      (Identifier "c")))
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "d")
    (Operator
      (Whitespace " ")
      (Slash "/"))
    (Whitespace " ")
    (Identifier "e")))"#
  );
}

#[test]
fn hive__unary_plus__should_parse() {
  assert_expression!(
    HiveDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (Identifier "x"))"#
  );
}

#[test]
fn hive__or_and_precedence__should_parse() {
  assert_expression!(
    HiveDialect,
    "a OR b AND c",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (KeywordOr "OR"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "b")
    (Operator
      (Whitespace " ")
      (KeywordAnd "AND"))
    (Whitespace " ")
    (Identifier "c")))"#
  );
}

#[test]
fn hive__expression__equality__should_parse() {
  assert_expression!(
    HiveDialect,
    "x = y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__less_than__should_parse() {
  assert_expression!(
    HiveDialect,
    "x < y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}

#[test]
fn hive__expression__greater_than__should_parse() {
  assert_expression!(
    HiveDialect,
    "x > y",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (Whitespace " ")
  (Identifier "y"))"#
  );
}
