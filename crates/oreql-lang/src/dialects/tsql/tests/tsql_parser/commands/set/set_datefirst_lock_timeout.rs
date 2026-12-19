use super::*;

#[test]
fn tsql__commands__set_datefirst__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET DATEFIRST 1",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordDatefirst "DATEFIRST")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

#[test]
fn tsql__commands__set_lock_timeout__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SET LOCK_TIMEOUT 5000",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLockTimeout "LOCK_TIMEOUT")
  (NumberLiteral
    (Whitespace " ")
    (Number "5000")))"#
  );
}
