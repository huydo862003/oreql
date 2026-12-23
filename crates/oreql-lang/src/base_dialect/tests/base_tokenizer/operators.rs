use super::*;

/// Comparison operators
#[test]
fn base__comparison_operators__basic__should_parse() {
  assert_token_stream!(
    ">=",
    r#"(Gte ">=")
(Eof "")"#
  );
  assert_token_stream!(
    "<=",
    r#"(Lte "<=")
(Eof "")"#
  );
  assert_token_stream!(
    "<>",
    r#"(Neq "<>")
(Eof "")"#
  );
  assert_token_stream!(
    "!=",
    r#"(Neq "!=")
(Eof "")"#
  );
}

/// Arrow operators
#[test]
fn base__arrow_operators__basic__should_parse() {
  assert_token_stream!(
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
  assert_token_stream!(
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
  assert_token_stream!(
    "=>",
    r#"(FatArrow "=>")
(Eof "")"#
  );
}

/// Double pipe concatenation
#[test]
fn base__pipe_operators__basic__should_parse() {
  assert_token_stream!(
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}

/// Trie picks the longest matching operator
#[test]
fn base__longest_match_operator__basic__should_parse() {
  assert_token_stream!(
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}

/// Two operators back to back without space
#[test]
fn base__consecutive_operators__basic__should_parse() {
  assert_token_stream!(
    ">=<=",
    r#"(Gte ">=")
(Lte "<=")
(Eof "")"#
  );
}

/// Plus operator before number
#[test]
fn base__plus_before_number__basic__should_parse() {
  assert_token_stream!(
    "+42",
    r#"(Plus "+")
(Number "42")
(Eof "")"#
  );
}
