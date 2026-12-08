use super::*;

/* GLOB */

/// GLOB pattern matching expression
#[test]
fn glob_expression() {
  assert_expression!(
    SqliteDialect,
    "x GLOB '*test*'",
    r#"(GlobExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*test*'")))"#
  );
}

/* NOT */

/// Unary NOT expression
#[test]
fn not_expression() {
  assert_expression!(
    SqliteDialect,
    "NOT x",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "x")))"#
  );
}

/* unary minus */

/// Unary minus expression
#[test]
fn unary_minus_expression() {
  assert_expression!(
    SqliteDialect,
    "-x",
    r#"(UnaryExpression
  (Operator
    (Minus "-"))
  (ColumnReference
    (Identifier "x")))"#
  );
}

/* bitwise NOT */

/// Unary bitwise NOT expression
#[test]
fn bitwise_not_expression() {
  assert_expression!(
    SqliteDialect,
    "~x",
    r#"(UnaryExpression
  (Operator
    (Tilde "~"))
  (ColumnReference
    (Identifier "x")))"#
  );
}

/* unary plus */

/// Unary plus expression
#[test]
fn unary_plus_expression() {
  assert_expression!(
    SqliteDialect,
    "+x",
    r#"(UnaryExpression
  (Operator
    (Plus "+"))
  (ColumnReference
    (Identifier "x")))"#
  );
}

/* arithmetic operators */

/// Addition operator
#[test]
fn addition() {
  assert_expression!(
    SqliteDialect,
    "x + y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Plus "+"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Subtraction operator
#[test]
fn subtraction() {
  assert_expression!(
    SqliteDialect,
    "x - y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Minus "-"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Multiplication operator
#[test]
fn multiplication() {
  assert_expression!(
    SqliteDialect,
    "x * y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Star "*"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Division operator
#[test]
fn division() {
  assert_expression!(
    SqliteDialect,
    "x / y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Slash "/"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Modulo operator
#[test]
#[ignore]
fn modulo() {
  assert_expression!(
    SqliteDialect,
    "x % y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Percent "%"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/* bitwise operators */

/// Bitwise AND operator
#[test]
fn bitwise_and() {
  assert_expression!(
    SqliteDialect,
    "x & y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Amp "&"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Bitwise OR operator
#[test]
fn bitwise_or() {
  assert_expression!(
    SqliteDialect,
    "x | y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Pipe "|"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/* comparison operators */

/// Equality operator
#[test]
fn equality() {
  assert_expression!(
    SqliteDialect,
    "x = y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Eq "="))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Not equal operator using !=
#[test]
fn not_equal() {
  assert_expression!(
    SqliteDialect,
    "x != y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Neq "!="))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Not equal operator using <>
#[test]
fn not_equal_alt() {
  assert_expression!(
    SqliteDialect,
    "x <> y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Neq "<>"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Less than operator
#[test]
fn less_than() {
  assert_expression!(
    SqliteDialect,
    "x < y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Lt "<"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Greater than operator
#[test]
fn greater_than() {
  assert_expression!(
    SqliteDialect,
    "x > y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Less than or equal operator
#[test]
fn less_or_equal() {
  assert_expression!(
    SqliteDialect,
    "x <= y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Lte "<="))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/// Greater than or equal operator
#[test]
fn greater_or_equal() {
  assert_expression!(
    SqliteDialect,
    "x >= y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (Gte ">="))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/* MATCH */

/// MATCH pattern matching operator
#[test]
#[ignore]
fn match_operator() {
  assert_expression!(
    SqliteDialect,
    "x MATCH 'pattern'",
    r#"(MatchExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordMatch "MATCH")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/* string concatenation */

/// String concatenation with double pipe operator
#[test]
#[ignore]
fn string_concatenation() {
  assert_expression!(
    SqliteDialect,
    "x || y",
    r#"(BinaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (DPipe "||"))
  (ColumnReference
    (Whitespace " ")
    (Identifier "y")))"#
  );
}

/* REGEXP */

/// REGEXP operator uses RlikeExpression node
#[test]
fn regexp_operator() {
  assert_expression!(
    SqliteDialect,
    "x REGEXP 'pattern'",
    r#"(RlikeExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordRlike "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/* ISNULL */

/// Postfix ISNULL tests if expression is null
#[test]
#[ignore]
fn postfix_isnull() {
  assert_expression!(
    SqliteDialect,
    "x ISNULL",
    r#"(UnaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (KeywordIsnull "ISNULL")))"#
  );
}

/* NOTNULL */

/// Postfix NOTNULL tests if expression is not null
#[test]
#[ignore]
fn postfix_notnull() {
  assert_expression!(
    SqliteDialect,
    "x NOTNULL",
    r#"(UnaryExpression
  (ColumnReference
    (Identifier "x"))
  (Operator
    (Whitespace " ")
    (KeywordNotnull "NOTNULL")))"#
  );
}

/* IS NOT NULL */

/// IS NOT NULL uses IsExpression with NOT keyword
#[test]
fn is_not_null() {
  assert_expression!(
    SqliteDialect,
    "x IS NOT NULL",
    r#"(IsExpression
  (ColumnReference
    (Identifier "x"))
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
