use super::*;

/// Tests that AUTO_INCREMENT is tokenized as KeywordAutoIncrement
#[test]
fn mysql__keyword_auto_increment() {
  assert_token_stream!(
    MysqlDialect,
    "AUTO_INCREMENT",
    r#"(KeywordAutoIncrement "AUTO_INCREMENT")
(Eof "")"#
  );
}

/// Tests that ENGINE is tokenized as KeywordEngine
#[test]
fn mysql__keyword_engine() {
  assert_token_stream!(
    MysqlDialect,
    "ENGINE",
    r#"(KeywordEngine "ENGINE")
(Eof "")"#
  );
}

/// Tests that CHARSET is tokenized as KeywordCharset
#[test]
fn mysql__keyword_charset() {
  assert_token_stream!(
    MysqlDialect,
    "CHARSET",
    r#"(KeywordCharset "CHARSET")
(Eof "")"#
  );
}

/// Tests that COLLATE is tokenized as KeywordCollate
#[test]
fn mysql__keyword_collate() {
  assert_token_stream!(
    MysqlDialect,
    "COLLATE",
    r#"(KeywordCollate "COLLATE")
(Eof "")"#
  );
}

/// Tests that ROW_FORMAT is tokenized as KeywordRowFormat
#[test]
fn mysql__keyword_row_format() {
  assert_token_stream!(
    MysqlDialect,
    "ROW_FORMAT",
    r#"(KeywordRowFormat "ROW_FORMAT")
(Eof "")"#
  );
}

/* expressions */

/// Tests that VISIBLE is tokenized as KeywordVisible
#[test]
fn mysql__keyword_visible() {
  assert_token_stream!(
    MysqlDialect,
    "VISIBLE",
    r#"(KeywordVisible "VISIBLE")
(Eof "")"#
  );
}

/// Tests that INVISIBLE is tokenized as KeywordInvisible
#[test]
fn mysql__keyword_invisible() {
  assert_token_stream!(
    MysqlDialect,
    "INVISIBLE",
    r#"(KeywordInvisible "INVISIBLE")
(Eof "")"#
  );
}

/* stored routines */
