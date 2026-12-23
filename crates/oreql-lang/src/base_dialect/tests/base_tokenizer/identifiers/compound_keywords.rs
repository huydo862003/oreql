use super::*;

/// Compound keyword with single space
#[test]
fn base__keyword_compound_group_by__basic__should_parse() {
  assert_token_stream!(
    "GROUP BY",
    r#"(KeywordGroupBy "GROUP BY")
(Eof "")"#
  );
}

/// Compound keyword with extra whitespace between words
#[test]
fn base__keyword_compound_extra_spaces__basic__should_parse() {
  assert_token_stream!(
    "ORDER  BY",
    r#"(KeywordOrderBy "ORDER  BY")
(Eof "")"#
  );
}

/// Two-word compound keyword
#[test]
fn base__keyword_compound_primary_key__basic__should_parse() {
  assert_token_stream!(
    "PRIMARY KEY",
    r#"(KeywordPrimaryKey "PRIMARY KEY")
(Eof "")"#
  );
}

/// GROUP alone is not a keyword, only GROUP BY is
#[test]
fn base__compound_keyword_prefix_alone_is_identifier__basic__should_parse() {
  assert_token_stream!(
    "GROUP x",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Identifier "x")
(Eof "")"#
  );
}

/// Compound keyword with tab between words
#[test]
fn base__keyword_compound_with_tab__basic__should_parse() {
  assert_token_stream!(
    "GROUP\tBY",
    r#"(KeywordGroupBy "GROUP\tBY")
(Eof "")"#
  );
}

/// Compound keyword with mixed whitespace between words
#[test]
fn base__keyword_compound_with_mixed_whitespace__basic__should_parse() {
  assert_token_stream!(
    "ORDER \t BY",
    r#"(KeywordOrderBy "ORDER \t BY")
(Eof "")"#
  );
}

/// Compound keyword with newline between words still matches
#[test]
fn base__keyword_compound_split_by_newline__basic__should_parse() {
  assert_token_stream!(
    "GROUP\nBY",
    r#"(KeywordGroupBy "GROUP\nBY")
(Eof "")"#
  );
}

/// Compound keyword with block comment between words still matches
#[test]
fn base__keyword_compound_split_by_comment__basic__should_parse() {
  assert_token_stream!(
    "GROUP /* comment */ BY",
    r#"(KeywordGroupBy "GROUP /* comment */ BY")
(Eof "")"#
  );
}

/// Compound keyword with inline comment between words still matches
#[test]
fn base__keyword_compound_split_by_inline_comment__basic__should_parse() {
  assert_token_stream!(
    "GROUP -- comment\nBY",
    r#"(KeywordGroupBy "GROUP -- comment\nBY")
(Eof "")"#
  );
}

/// Compound keyword prefix at EOF produces identifier
#[test]
fn base__compound_keyword_prefix_at_eof__basic__should_parse() {
  assert_token_stream!(
    "GROUP",
    r#"(Identifier "GROUP")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by EOF after whitespace
#[test]
fn base__compound_keyword_prefix_whitespace_then_eof__basic__should_parse() {
  assert_token_stream!(
    "GROUP ",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by word starting with matching prefix
#[test]
fn base__compound_keyword_prefix_partial_match__basic__should_parse() {
  assert_token_stream!(
    "GROUP bys",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Identifier "bys")
(Eof "")"#
  );
}

/// Compound keyword with block comment directly adjacent (no spaces)
#[test]
fn base__compound_keyword_comment_no_spaces__basic__should_parse() {
  assert_token_stream!(
    "GROUP/* */BY",
    r#"(KeywordGroupBy "GROUP/* */BY")
(Eof "")"#
  );
}

/// Compound keyword prefix with comment then non-matching word
#[test]
fn base__compound_keyword_comment_then_partial_match__basic__should_parse() {
  assert_token_stream!(
    "GROUP /* comment */ BYs",
    r#"(Identifier "GROUP")
(Whitespace " ")
(BlockComment "/* comment */")
(Whitespace " ")
(Identifier "BYs")
(Eof "")"#
  );
}

/// Compound keyword followed immediately by punctuation
#[test]
fn base__compound_keyword_then_punctuation__basic__should_parse() {
  assert_token_stream!(
    "GROUP BY)",
    r#"(KeywordGroupBy "GROUP BY")
(RParen ")")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by bare CR
#[test]
fn base__compound_keyword_prefix_then_cr__basic__should_parse() {
  assert_token_stream!(
    "GROUP \r",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Newline "\r")
(Eof "")"#
  );
}
