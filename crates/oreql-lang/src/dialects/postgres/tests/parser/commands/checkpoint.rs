use super::*;

/// PostgreSQL `CHECKPOINT`: force a WAL checkpoint
#[test]
fn postgres__checkpoint__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CHECKPOINT",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT"))"#
  );
}
