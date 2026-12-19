use super::*;

/* COALESCE */

/// COALESCE function call with three arguments
#[test]
fn sqlite__coalesce__with_coalesce_function__should_parse() {
  assert_expression!(
    SqliteDialect,
    "COALESCE(a, b, c)",
    r#"(CallExpression
  (Identifier "COALESCE")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}
