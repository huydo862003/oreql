use super::*;

#[test]
fn tsql__kill__spid__should_parse() {
  assert_tree!(
    TsqlDialect,
    "KILL 52",
    r#"(KillStatement
  (KeywordKill "KILL")
  (NumberLiteral
    (Whitespace " ")
    (Number "52")))"#
  );
}
