use super::*;

#[test]
fn mysql__kill__connection__should_parse() {
  assert_tree!(
    MysqlDialect,
    "KILL 42",
    r#"(KillStatement
  (KeywordKill "KILL")
  (NumberLiteral
    (Whitespace " ")
    (Number "42")))"#
  );
}
