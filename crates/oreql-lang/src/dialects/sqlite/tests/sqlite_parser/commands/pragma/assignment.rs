use super::*;

/// PRAGMA assignment with keyword ON accepts a boolean-like value
#[test]
fn sqlite__pragma_statement__with_assignment_form_and_keyword_on_value__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA foreign_keys = ON",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "foreign_keys")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

/// PRAGMA assignment with identifier off accepts a boolean-like value
#[test]
fn sqlite__pragma_statement__with_assignment_form_and_keyword_off_value__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA full_column_names = off",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "full_column_names")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (Identifier "off"))"#
  );
}

/// PRAGMA assignment with positive integer sets a numeric value
#[test]
fn sqlite__pragma_statement__with_assignment_form_and_integer_value__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA cache_size = 2000",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "cache_size")
  (Whitespace " ")
  (Eq "=")
  (NumberLiteral
    (Whitespace " ")
    (Number "2000")))"#
  );
}

/// PRAGMA assignment with negative integer sets a numeric value
#[test]
fn sqlite__pragma_statement__with_assignment_form_and_negative_integer_value__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA foo = -2000",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "foo")
  (Whitespace " ")
  (Eq "=")
  (UnaryExpression
    (Operator
      (Whitespace " ")
      (Minus "-"))
    (NumberLiteral
      (Number "2000"))))"#
  );
}

/// PRAGMA assignment with string sets a text value
#[test]
fn sqlite__pragma_statement__with_assignment_form_and_string_value__should_parse() {
  assert_tree!(
    SqliteDialect,
    "PRAGMA encoding = 'UTF-16'",
    r#"(PragmaStatement
  (KeywordPragma "PRAGMA")
  (Whitespace " ")
  (Identifier "encoding")
  (Whitespace " ")
  (Eq "=")
  (StringLiteral
    (Whitespace " ")
    (String "'UTF-16'")))"#
  );
}
