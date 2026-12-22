use super::*;

/// SIMILAR is not a registered keyword in Trino: only the full "SIMILAR TO" sequence
/// is a keyword: the word SIMILAR alone tokenizes as a plain Identifier
#[test]
fn trino__tokenizer__similar__is_identifier() {
  assert_token_stream!(
    TrinoDialect,
    "SIMILAR",
    "(Identifier \"SIMILAR\")\n(Eof \"\")"
  );
}
