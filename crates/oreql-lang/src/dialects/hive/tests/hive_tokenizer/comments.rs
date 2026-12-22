use super::*;

#[test]
fn hive__tokenizer__line_comment__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "-- line comment
42",
    r#"(LineComment "-- line comment")
(Newline "\n")
(Number "42")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__block_comment__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "/* block */ 42",
    r#"(BlockComment "/* block */")
(Whitespace " ")
(Number "42")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__inline_comment__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    "SELECT -- select cols
1",
    r#"(KeywordSelect "SELECT")
(Whitespace " ")
(LineComment "-- select cols")
(Newline "\n")
(Number "1")
(Eof "")"#
  );
}
