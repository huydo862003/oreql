use super::*;

/// Keywords are case-insensitive
#[test]
fn base__keyword_case_insensitive__basic__should_parse() {
  assert_token_stream!(
    "SELECT",
    r#"(KeywordSelect "SELECT")
(Eof "")"#
  );
  assert_token_stream!(
    "select",
    r#"(KeywordSelect "select")
(Eof "")"#
  );
}

/// Mixed case keyword still matches
#[test]
fn base__keyword_mixed_case__basic__should_parse() {
  assert_token_stream!(
    "SeLeCt",
    r#"(KeywordSelect "SeLeCt")
(Eof "")"#
  );
}

/// Keyword immediately followed by string without space
#[test]
fn base__keyword_then_string_no_space__basic__should_parse() {
  assert_token_stream!(
    "SELECT'hello'",
    r#"(KeywordSelect "SELECT")
(String "'hello'")
(Eof "")"#
  );
}

/// Keyword immediately followed by quoted identifier
#[test]
fn base__keyword_then_quoted_identifier__basic__should_parse() {
  assert_token_stream!(
    r#"SELECT"col""#,
    r#"(KeywordSelect "SELECT")
(Identifier "\"col\"")
(Eof "")"#
  );
}

/// Keyword followed by alphanumeric char becomes identifier
#[test]
fn base__keyword_suffixed_with_char_is_identifier__basic__should_parse() {
  assert_token_stream!(
    "SELECTx",
    r#"(Identifier "SELECTx")
(Eof "")"#
  );
}

/// Keyword followed by underscore becomes identifier
#[test]
fn base__keyword_suffixed_with_underscore_is_identifier__basic__should_parse() {
  assert_token_stream!(
    "SELECT_all",
    r#"(Identifier "SELECT_all")
(Eof "")"#
  );
}

/// Keyword followed by digit becomes identifier
#[test]
fn base__keyword_suffixed_with_digit_is_identifier__basic__should_parse() {
  assert_token_stream!(
    "FROM1",
    r#"(Identifier "FROM1")
(Eof "")"#
  );
}
