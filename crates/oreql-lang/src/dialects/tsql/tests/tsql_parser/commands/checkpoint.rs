use super::*;

#[test]
fn tsql__checkpoint__basic__should_parse() {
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
