use super::*;

/// Tests that RLIKE is tokenized as KeywordRlike
#[test]
fn mysql__keyword_rlike__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "RLIKE",
    r#"(KeywordRlike "RLIKE")
(Eof "")"#
  );
}

/// Tests that REGEXP is tokenized as KeywordRlike
#[test]
fn mysql__keyword_regexp__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "REGEXP",
    r#"(KeywordRegexp "REGEXP")
(Eof "")"#
  );
}

/// Tests that XOR is tokenized as KeywordXor
#[test]
fn mysql__keyword_xor__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "XOR",
    r#"(KeywordXor "XOR")
(Eof "")"#
  );
}

/// Tests that DIV is tokenized as KeywordDiv
#[test]
fn mysql__keyword_div__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "DIV",
    r#"(KeywordDiv "DIV")
(Eof "")"#
  );
}

/* joins */

/// Tests that STRAIGHT_JOIN is tokenized as KeywordStraightJoin
#[test]
fn mysql__keyword_straight_join__basic__should_parse() {
  assert_token_stream!(
    MysqlDialect,
    "STRAIGHT_JOIN",
    r#"(KeywordStraightJoin "STRAIGHT_JOIN")
(Eof "")"#
  );
}

/* visibility */
