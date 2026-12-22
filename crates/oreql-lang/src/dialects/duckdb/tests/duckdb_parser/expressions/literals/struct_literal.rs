use super::*;

#[test]
fn duckdb__expr__struct__basic__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "{'key': 'value'}",
    r#"(StructExpression
  (LBrace "{")
  (StringLiteral
    (String "'key'"))
  (Colon ":")
  (StringLiteral
    (Whitespace " ")
    (String "'value'"))
  (RBrace "}"))"#
  );
}

#[test]
fn duckdb__expr__struct__multi_field__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "{'a': 1, 'b': 2}",
    r#"(StructExpression
  (LBrace "{")
  (StringLiteral
    (String "'a'"))
  (Colon ":")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Colon ":")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RBrace "}"))"#
  );
}

#[test]
fn duckdb__expr__struct__nested__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "{'outer': {'inner': 42}}",
    r#"(StructExpression
  (LBrace "{")
  (StringLiteral
    (String "'outer'"))
  (Colon ":")
  (StructExpression
    (Whitespace " ")
    (LBrace "{")
    (StringLiteral
      (String "'inner'"))
    (Colon ":")
    (NumberLiteral
      (Whitespace " ")
      (Number "42"))
    (RBrace "}"))
  (RBrace "}"))"#
  );
}
