use super::*;

#[test]
fn redshift__arithmetic__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a + b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__string_concat__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SELECT 'hello' || ' ' || 'world'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (BinaryExpression
        (BinaryExpression
          (StringLiteral
            (Whitespace " ")
            (String "'hello'"))
          (Operator
            (Whitespace " ")
            (DPipe "||"))
          (StringLiteral
            (Whitespace " ")
            (String "' '")))
        (Operator
          (Whitespace " ")
          (DPipe "||"))
        (StringLiteral
          (Whitespace " ")
          (String "'world'"))))))"#
  );
}

#[test]
fn redshift__unary_minus__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "-a",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (Identifier "a"))"#
  );
}

#[test]
fn redshift__modulo__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a % b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__division__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a / b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__integer_division__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "10 / 3",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "10"))
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (NumberLiteral
    (Whitespace " ")
    (Number "3")))"#
  );
}

#[test]
fn redshift__exponentiation__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "POWER(2, 10)",
    r#"(CallExpression
  (Identifier "POWER")
  (LParen "(")
  (NumberLiteral
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__multiplication__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a * b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Star "*"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn redshift__subtraction__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "a - b",
    r#"(BinaryExpression
  (Identifier "a")
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (Whitespace " ")
  (Identifier "b"))"#
  );
}
