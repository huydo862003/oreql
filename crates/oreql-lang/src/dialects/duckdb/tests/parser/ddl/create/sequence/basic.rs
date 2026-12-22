use super::*;

/// DuckDB CREATE SEQUENCE basic
#[test]
fn duckdb__create_sequence__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SEQUENCE s",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s"))"#
  );
}

/// DuckDB DROP SEQUENCE
#[test]
fn duckdb__drop_sequence__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "DROP SEQUENCE IF EXISTS s",
    r#"(DropSequenceStatement
  (KeywordDrop "DROP")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "s"))"#
  );
}
