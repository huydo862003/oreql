use super::*;

#[test]
fn hive__tokenizer__keyword_array__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"ARRAY"#,
    r#"(KeywordArray "ARRAY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_map__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"MAP"#,
    r#"(KeywordMap "MAP")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_struct__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"STRUCT"#,
    r#"(KeywordStruct "STRUCT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_string__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"STRING"#,
    r#"(KeywordString "STRING")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_tinyint__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"TINYINT"#,
    r#"(KeywordTinyint "TINYINT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_smallint__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SMALLINT"#,
    r#"(KeywordSmallint "SMALLINT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_bigint__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"BIGINT"#,
    r#"(KeywordBigint "BIGINT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_double__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"DOUBLE"#,
    r#"(KeywordDouble "DOUBLE")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_binary__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"BINARY"#,
    r#"(KeywordBinary "BINARY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_boolean__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"BOOLEAN"#,
    r#"(KeywordBoolean "BOOLEAN")
(Eof "")"#
  );
}
