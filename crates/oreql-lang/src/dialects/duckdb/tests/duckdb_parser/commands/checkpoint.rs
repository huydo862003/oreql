use super::*;

#[test]
fn duckdb__checkpoint__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CHECKPOINT",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT"))"#
  );
}

#[test]
fn duckdb__checkpoint__with_database__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CHECKPOINT mydb",
    r#"(CheckpointStatement
  (KeywordCheckpoint "CHECKPOINT")
  (Whitespace " ")
  (Identifier "mydb"))"#
  );
}
