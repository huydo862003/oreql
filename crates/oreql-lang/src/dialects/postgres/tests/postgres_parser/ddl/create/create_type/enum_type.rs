use super::*;

/// CREATE TYPE AS ENUM
#[test]
fn postgres__create_type__enum__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE mood AS ENUM ('happy', 'sad', 'neutral')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (TypeReference
    (Whitespace " ")
    (Identifier "mood"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'happy'")
  (Comma ",")
  (Whitespace " ")
  (String "'sad'")
  (Comma ",")
  (Whitespace " ")
  (String "'neutral'")
  (RParen ")"))"#
  );
}
