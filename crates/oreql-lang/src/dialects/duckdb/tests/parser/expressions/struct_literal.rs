use super::*;

/// DuckDB struct literal `{key: value}`
#[test]
fn duckdb__expressions__struct_literal__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "{'name': 'alice', 'age': 30}",
    r#"(StructExpression
  (LBrace "{")
  (StringLiteral
    (String "'name'"))
  (Colon ":")
  (StringLiteral
    (Whitespace " ")
    (String "'alice'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'age'"))
  (Colon ":")
  (NumberLiteral
    (Whitespace " ")
    (Number "30"))
  (RBrace "}"))"#
  );
}

/// DuckDB struct_update(s, key := new_val)
#[test]
fn duckdb__struct_update__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "struct_update(s, key := 1)",
    r#"(CallExpression
  (Identifier "struct_update")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (BinaryExpression
    (Whitespace " ")
    (KeywordKey "key")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (RParen ")"))"#
  );
}

/// DuckDB struct_insert(s, new_key := val) struct mutation
#[test]
fn duckdb__struct_insert__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "struct_insert(s, new_key := 42)",
    r#"(CallExpression
  (Identifier "struct_insert")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "new_key")
    (Operator
      (Whitespace " ")
      (ColonEq ":="))
    (NumberLiteral
      (Whitespace " ")
      (Number "42")))
  (RParen ")"))"#
  );
}
