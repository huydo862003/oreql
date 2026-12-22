use super::*;

/// Plain identifier
#[test]
fn base__simple__basic__should_parse() {
  assert_token_stream!(
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Identifier starting with underscore
#[test]
fn base__starts_with_underscore__basic__should_parse() {
  assert_token_stream!(
    "_private",
    r#"(Identifier "_private")
(Eof "")"#
  );
}

/// Single underscore is a valid identifier
#[test]
fn base__single_underscore__basic__should_parse() {
  assert_token_stream!(
    "_",
    r#"(Identifier "_")
(Eof "")"#
  );
}

/// Double underscore identifier
#[test]
fn base__double_underscore__basic__should_parse() {
  assert_token_stream!(
    "__",
    r#"(Identifier "__")
(Eof "")"#
  );
}

/// Underscore followed by digit
#[test]
fn base__underscore_digit__basic__should_parse() {
  assert_token_stream!(
    "_1",
    r#"(Identifier "_1")
(Eof "")"#
  );
}

/// Identifier containing digits
#[test]
fn base__with_digits__basic__should_parse() {
  assert_token_stream!(
    "col1",
    r#"(Identifier "col1")
(Eof "")"#
  );
}

/// Dot-qualified identifier
#[test]
fn base__dot_qualified__basic__should_parse() {
  assert_token_stream!(
    "a.b",
    r#"(Identifier "a")
(Dot ".")
(Identifier "b")
(Eof "")"#
  );
}

/// Star after dot for SELECT a.*
#[test]
fn base__star_qualified__basic__should_parse() {
  assert_token_stream!(
    "a.*",
    r#"(Identifier "a")
(Dot ".")
(Star "*")
(Eof "")"#
  );
}

/// Identifier immediately followed by string quote
#[test]
fn base__then_string_no_delimiter__basic__should_parse() {
  assert_token_stream!(
    "col'value'",
    r#"(Identifier "col")
(String "'value'")
(Eof "")"#
  );
}

/// Identifier longer than 128 bytes skips keyword lookup
#[test]
fn base__very_long_identifier__basic__should_parse() {
  let long = "a".repeat(200);
  let output = tokenize_snapshot::<TestDialect>(&long);
  assert_eq!(
    output,
    format!(
      r#"(Identifier "{long}")
(Eof "")"#
    )
  );
}
