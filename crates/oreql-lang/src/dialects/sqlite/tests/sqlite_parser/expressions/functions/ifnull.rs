use super::*;

/* IFNULL */

/// IFNULL function call with two arguments
#[test]
fn sqlite__ifnull__with_ifnull_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "IFNULL(a, b)",
    r#"(CallExpression
  (Identifier "IFNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}

/* NULLIF */

/// NULLIF function call with two arguments
#[test]
fn sqlite__ifnull__with_nullif_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "NULLIF(a, b)",
    r#"(CallExpression
  (Identifier "NULLIF")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (RParen ")"))"#
  );
}
