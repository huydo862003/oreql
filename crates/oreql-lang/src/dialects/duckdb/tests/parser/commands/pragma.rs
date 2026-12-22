use super::*;

/// DuckDB `PRAGMA threads = 4`: set a configuration option
#[test]
fn duckdb__pragma__set__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PRAGMA threads = 4",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "threads")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (NumberLiteral
      (Whitespace " ")
      (Number "4"))))"#
  );
}

/// DuckDB `PRAGMA database_list`: query a configuration value
#[test]
fn duckdb__pragma__query__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "PRAGMA database_list",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "database_list"))"#
  );
}

/// DuckDB `FORCE CHECKPOINT`: force WAL checkpoint
#[test]
fn duckdb__force_checkpoint__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "FORCE CHECKPOINT",
    r#"(DuckdbForceCheckpointStatement
  (KeywordForce "FORCE")
  (Whitespace " ")
  (KeywordCheckpoint "CHECKPOINT"))"#
  );
}

/// DuckDB `SUMMARIZE t`: show column statistics for a table
#[test]
fn duckdb__summarize__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SUMMARIZE t",
    r#"(DuckdbSummarizeStatement
  (KeywordSummarize "SUMMARIZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
