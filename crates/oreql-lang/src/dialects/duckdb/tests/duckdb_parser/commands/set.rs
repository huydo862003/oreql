use super::*;

#[test]
fn duckdb__show__tables__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SHOW TABLES",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (Identifier "TABLES"))"#
  );
}

#[test]
fn duckdb__show__all__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SHOW ALL",
    r#"(ShowStatement
  (KeywordShow "SHOW")
  (Whitespace " ")
  (KeywordAll "ALL"))"#
  );
}

#[test]
fn duckdb__set__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SET threads = 4",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "threads")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "4")))"#
  );
}

#[test]
fn duckdb__set__string_value__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "SET memory_limit = '1GB'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "memory_limit")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'1GB'")))"#
  );
}

#[test]
fn duckdb__reset__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "RESET threads",
    r#"(ResetStatement
  (KeywordReset "RESET")
  (Whitespace " ")
  (Identifier "threads"))"#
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

#[test]
fn duckdb__truncate__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "TRUNCATE TABLE t",
    r#"(TruncateTableStatement
  (KeywordTruncate "TRUNCATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}
