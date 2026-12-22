use super::*;

/// Snowflake CREATE SEQUENCE s START WITH n INCREMENT BY n
#[test]
fn snowflake__create_sequence__basic__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE SEQUENCE s START WITH 1 INCREMENT BY 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (KeywordStartWith "START WITH")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (KeywordBy "BY")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// Snowflake CREATE OR REPLACE SEQUENCE IF NOT EXISTS s
#[test]
fn snowflake__create_sequence__or_replace_if_not_exists__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE OR REPLACE SEQUENCE IF NOT EXISTS s",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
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
  (Identifier "s"))"#
  );
}

/// Snowflake CREATE SEQUENCE seq START = 1 INCREMENT = 1
#[test]
fn snowflake__ddl__create_sequence__equals_syntax__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE SEQUENCE seq START = 1 INCREMENT = 1",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "seq")
  (Whitespace " ")
  (KeywordStart "START")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordIncrement "INCREMENT")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "1")))"#
  );
}

/// Snowflake CREATE SEQUENCE s ORDER
#[test]
fn snowflake__create_sequence__order__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "CREATE SEQUENCE s ORDER",
    r#"(CreateSequenceStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordSequence "SEQUENCE")
  (Whitespace " ")
  (Identifier "s")
  (Whitespace " ")
  (Identifier "ORDER"))"#
  );
}
