use super::*;

/// CREATE TYPE AS ENUM with values
#[test]
fn postgres__create_type__basic__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE mytype AS ENUM ('a', 'b')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (TypeReference
    (Whitespace " ")
    (Identifier "mytype"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'a'")
  (Comma ",")
  (Whitespace " ")
  (String "'b'")
  (RParen ")"))"#
  );
}
