use super::*;

/* typecast */

/// Tests that the typecast operator :: is tokenized as DColon
#[test]
fn postgres__tokenizer__typecast__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "::",
    r#"(DColon "::")
(Eof "")"#
  );
}

/* containment */

/// Tests that the contains operator @> is tokenized as AtGt
#[test]
fn postgres__tokenizer__contains__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "@>",
    r#"(AtGt "@>")
(Eof "")"#
  );
}

/// Tests that the contained-by operator <@ is tokenized as LtAt
#[test]
fn postgres__tokenizer__contained_by__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "<@",
    r#"(LtAt "<@")
(Eof "")"#
  );
}

/* json */

/// Tests that the JSON arrow operator ->> is tokenized as DArrow
#[test]
fn postgres__tokenizer__json_darrow__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
}

/// Tests that the JSON path operator #> is tokenized as HashArrow
#[test]
fn postgres__tokenizer__json_hash_arrow__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "#>",
    r##"(HashArrow "#>")
(Eof "")"##
  );
}

/// Tests that the JSON path text operator #>> is tokenized as DHashArrow
#[test]
fn postgres__tokenizer__json_dhash_arrow__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "#>>",
    r##"(DHashArrow "#>>")
(Eof "")"##
  );
}

/* math */

/// Tests that the cube root operator ||/ is tokenized as DPipeSlash
#[test]
fn postgres__tokenizer__cube_root__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "||/",
    r#"(DPipeSlash "||/")
(Eof "")"#
  );
}

/// Tests that the square root operator |/ is tokenized as PipeSlash
#[test]
fn postgres__tokenizer__square_root__should_tokenize() {
  assert_token_stream!(
    PostgresDialect,
    "|/",
    r#"(PipeSlash "|/")
(Eof "")"#
  );
}
