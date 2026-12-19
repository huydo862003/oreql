use super::*;

/// NULL literal
#[test]
fn postgres__null__null_literal__should_parse() {
  assert_expression!(
    PostgresDialect,
    "NULL",
    r#"(NullLiteral
  (KeywordNull "NULL"))"#
  );
}
