use super::*;

#[test]
fn tsql__commands__throw_with_args__should_parse() {
  assert_tree!(
    TsqlDialect,
    "THROW 50000, 'error', 1",
    r#"(ThrowStatement
  (KeywordThrow "THROW")
  (NumberLiteral
    (Whitespace " ")
    (Number "50000"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'error'"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

#[test]
fn tsql__commands__throw_rethrow__should_parse() {
  assert_tree!(
    TsqlDialect,
    "THROW",
    r#"(ThrowStatement
  (KeywordThrow "THROW"))"#
  );
}
