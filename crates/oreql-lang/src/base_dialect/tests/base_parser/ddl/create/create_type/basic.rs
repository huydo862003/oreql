use super::*;

#[test]
fn base__create_type__with_enum_values__should_parse() {
  assert_tree!(
    "CREATE TYPE mood AS ENUM ('sad', 'happy')",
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
  (String "'sad'")
  (Comma ",")
  (Whitespace " ")
  (String "'happy'")
  (RParen ")"))"#
  );
}
