use super::*;

use crate::types::OreqlDiagnosticKind;

/// Array constructor
#[test]
fn base__constructors__array_constructor__should_parse() {
  assert_expression!(
    "ARRAY[1, 2, 3]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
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
  (RBracket "]"))"#
  );
}

/// ROW constructor
#[test]
fn base__constructors__row_constructor__should_parse() {
  assert_expression!(
    "ROW(1, 2)",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// Array constructor with column references
#[test]
fn base__constructors__array_constructor_identifiers__should_parse() {
  assert_expression!(
    "ARRAY[a, b, c]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RBracket "]"))"#
  );
}

/// ROW constructor with mixed types
#[test]
fn base__constructors__row_constructor_mixed__should_parse() {
  assert_expression!(
    "ROW(1, 'text', true)",
    r#"(RowExpression
  (KeywordRow "ROW")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'text'"))
  (Comma ",")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "true"))
  (RParen ")"))"#
  );
}

/// Parenthesized row value constructor
#[test]
fn base__constructors__row_value_tuple__should_parse() {
  assert_expression!(
    "(1, 2, 3)",
    r#"(TupleExpression
  (LParen "(")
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
  (RParen ")"))"#
  );
}

/// MAP constructor with paren syntax (key, value, key, value)
#[test]
fn base__constructors__map_paren__should_parse() {
  assert_expression!(
    "MAP('a', 1, 'b', 2)",
    r#"(MapExpression
  (KeywordMap "MAP")
  (LParen "(")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

/// STRUCT constructor
#[test]
fn base__constructors__struct__should_parse() {
  assert_expression!(
    "STRUCT(1, 'text')",
    r#"(StructExpression
  (KeywordStruct "STRUCT")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'text'"))
  (RParen ")"))"#
  );
}

/// ARRAY without bracket or paren emits a diagnostic
#[test]
fn base__constructors__array_missing_delimiter__should_parse() {
  assert_expression!(
    "ARRAY foo",
    r#"(ArrayExpression
  (KeywordArray "ARRAY"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: "[" }]
  );
}

/// ARRAY(SELECT ...) subquery constructor (BigQuery)
#[test]
fn base__constructors__array_subquery__should_parse() {
  assert_expression!(
    "ARRAY(SELECT 1)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (SubqueryExpression
    (LParen "(")
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))
    (RParen ")")))"#
  );
}
