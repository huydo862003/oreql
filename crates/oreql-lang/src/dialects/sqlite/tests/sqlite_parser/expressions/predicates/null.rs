use super::*;

/* null literal */

/// NULL literal
#[test]
fn sqlite__null__with_null_literal__should_parse() {
  assert_expression!(
    SqliteDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}
