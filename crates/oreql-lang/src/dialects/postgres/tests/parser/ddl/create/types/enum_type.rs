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
  (Whitespace " ")
  (Identifier "mood")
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

#[test]
fn postgres__create_type__enum_many__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE mood AS ENUM ('happy', 'sad', 'neutral', 'excited')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "mood")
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
  (Comma ",")
  (Whitespace " ")
  (String "'excited'")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_type__enum_schema_qualified__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE myschema.status AS ENUM ('active', 'inactive')",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (DotExpression
    (Whitespace " ")
    (Identifier "myschema")
    (Dot ".")
    (Identifier "status"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordEnum "ENUM")
  (Whitespace " ")
  (LParen "(")
  (String "'active'")
  (Comma ",")
  (Whitespace " ")
  (String "'inactive'")
  (RParen ")"))"#
  );
}
