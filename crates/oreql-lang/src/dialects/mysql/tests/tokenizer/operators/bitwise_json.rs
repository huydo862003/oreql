use super::*;

/// MySQL -> JSON column path operator
#[test]
fn mysql__tokenizer__operators__json_arrow__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
}

/// MySQL ->> JSON unquoted path operator
#[test]
fn mysql__tokenizer__operators__json_darrow__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}

/// MySQL & bitwise AND operator
#[test]
fn mysql__tokenizer__operators__bitwise_and__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "&",
    r#"(Amp "&")
(Eof "")"#
  );
}

/// MySQL ^ bitwise XOR operator
#[test]
fn mysql__tokenizer__operators__bitwise_xor__should_tokenize() {
  assert_token_stream!(
    MysqlDialect,
    "^",
    r#"(Caret "^")
(Eof "")"#
  );
}
