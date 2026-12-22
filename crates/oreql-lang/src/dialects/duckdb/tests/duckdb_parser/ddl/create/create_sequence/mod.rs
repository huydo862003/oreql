use super::*;

#[test]
fn duckdb__create_sequence__basic__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SEQUENCE seq",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq"))"#
  );
}

#[test]
fn duckdb__create_sequence__with_options__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SEQUENCE seq START 1 INCREMENT BY 1",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordStart "START")
  (Whitespace " ")
  (Number "1")
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (Number "1"))"#
  );
}

#[test]
fn duckdb__create_sequence__if_not_exists__should_parse() {
  assert_tree!(
    DuckdbDialect,
    "CREATE SEQUENCE IF NOT EXISTS seq",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (IfNotExistsClause
    (Whitespace " ")
    (KeywordIf "IF")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordExists "EXISTS"))
  (Whitespace " ")
  (Identifier "seq"))"#
  );
}
