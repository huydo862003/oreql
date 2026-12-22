use super::*;

#[test]
fn duckdb__checkpoint__numeric_db__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CHECKPOINT db2",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT")
  (Whitespace " ")
  (Identifier "db2"))"#
  );
}

#[test]
fn duckdb__checkpoint__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CHECKPOINT",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT"))"#
  );
}
