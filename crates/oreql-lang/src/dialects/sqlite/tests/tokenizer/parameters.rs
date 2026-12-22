use super::*;

/// Tests that a question mark parameter is tokenized as Question
#[test]
fn sqlite__question_mark__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "?",
    r#"(Question "?")
(Eof "")"#
  );
}

/// Tests that a numbered parameter produces Question followed by Number
#[test]
fn sqlite__numbered_parameter__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "?1",
    r#"(Question "?")
(Number "1")
(Eof "")"#
  );
}

/// Tests that a colon named parameter produces Colon followed by Identifier
#[test]
fn sqlite__colon_named_parameter__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    ":name",
    r#"(Colon ":")
(Identifier "name")
(Eof "")"#
  );
}

/// Tests that an at named parameter produces At followed by Identifier
#[test]
fn sqlite__at_named_parameter__basic__should_parse() {
  assert_token_stream!(
    SqliteDialect,
    "@name",
    r#"(At "@")
(Identifier "name")
(Eof "")"#
  );
}
