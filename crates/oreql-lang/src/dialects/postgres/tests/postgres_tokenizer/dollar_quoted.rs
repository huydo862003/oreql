use super::*;

/// Tests that a bare dollar-quoted string $$...$$ is tokenized as HeredocString
#[test]
fn postgres__tokenizer__dollar_quoted_bare__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$$hello$$",
    r#"(HeredocString "$$hello$$")
(Eof "")"#
  );
}

/// Tests that a tagged dollar-quoted string $tag$...$tag$ is tokenized as HeredocString
#[test]
fn postgres__tokenizer__dollar_quoted_tagged__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$tag$hello$tag$",
    r#"(HeredocString "$tag$hello$tag$")
(Eof "")"#
  );
}

/// Tests that a dollar-quoted string with an empty body is tokenized as HeredocString
#[test]
fn postgres__tokenizer__dollar_quoted_empty_body__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$$$$",
    r#"(HeredocString "$$$$")
(Eof "")"#
  );
}

/// Tests that a dollar-quoted string with multiline content is tokenized as HeredocString
#[test]
fn postgres__tokenizer__dollar_quoted_multiline__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "$$SELECT\n1$$",
    r#"(HeredocString "$$SELECT\n1$$")
(Eof "")"#
  );
}
