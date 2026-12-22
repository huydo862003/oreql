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
  (Whitespace " ")
  (Identifier "mytype")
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

#[test]
fn postgres__create_type__range__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE myrange AS RANGE (SUBTYPE = integer)",
    r#"(CreateTypeStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (Identifier "myrange")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordRange "RANGE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "SUBTYPE")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordInteger "integer")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__create_type__base__should_parse() {
  assert_tree!(
    PostgresDialect,
    "CREATE TYPE mytype (INPUT = myinput, OUTPUT = myoutput)",
    r#"(ErrorNode
  (KeywordInput "INPUT")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "myinput")
  (Comma ",")
  (Whitespace " ")
  (KeywordOutput "OUTPUT")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "myoutput")
  (RParen ")"))"#
  );
}
