use super::*;

#[test]
fn tsql__commands__kill_spid__should_parse() {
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

#[test]
fn tsql__commands__checkpoint__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CHECKPOINT 10",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}
