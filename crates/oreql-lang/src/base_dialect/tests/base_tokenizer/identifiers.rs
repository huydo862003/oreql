use super::*;
use crate::types::DelimiterPair;
use std::sync::LazyLock;

/// Plain identifier
#[test]
fn base__simple() {
  assert_token_stream!(
    "my_col",
    r#"(Identifier "my_col")
(Eof "")"#
  );
}

/// Identifier starting with underscore
#[test]
fn base__starts_with_underscore() {
  assert_token_stream!(
    "_private",
    r#"(Identifier "_private")
(Eof "")"#
  );
}

/// Single underscore is a valid identifier
#[test]
fn base__single_underscore() {
  assert_token_stream!(
    "_",
    r#"(Identifier "_")
(Eof "")"#
  );
}

/// Double underscore identifier
#[test]
fn base__double_underscore() {
  assert_token_stream!(
    "__",
    r#"(Identifier "__")
(Eof "")"#
  );
}

/// Underscore followed by digit
#[test]
fn base__underscore_digit() {
  assert_token_stream!(
    "_1",
    r#"(Identifier "_1")
(Eof "")"#
  );
}

/// Identifier containing digits
#[test]
fn base__with_digits() {
  assert_token_stream!(
    "col1",
    r#"(Identifier "col1")
(Eof "")"#
  );
}

/// Keywords are case-insensitive
#[test]
fn base__keyword_case_insensitive() {
  assert_token_stream!(
    "SELECT",
    r#"(KeywordSelect "SELECT")
(Eof "")"#
  );
  assert_token_stream!(
    "select",
    r#"(KeywordSelect "select")
(Eof "")"#
  );
}

/// Mixed case keyword still matches
#[test]
fn base__keyword_mixed_case() {
  assert_token_stream!(
    "SeLeCt",
    r#"(KeywordSelect "SeLeCt")
(Eof "")"#
  );
}

/// Compound keyword with single space
#[test]
fn base__keyword_compound_group_by() {
  assert_token_stream!(
    "GROUP BY",
    r#"(KeywordGroupBy "GROUP BY")
(Eof "")"#
  );
}

/// Compound keyword with extra whitespace between words
#[test]
fn base__keyword_compound_extra_spaces() {
  assert_token_stream!(
    "ORDER  BY",
    r#"(KeywordOrderBy "ORDER  BY")
(Eof "")"#
  );
}

/// Two-word compound keyword
#[test]
fn base__keyword_compound_primary_key() {
  assert_token_stream!(
    "PRIMARY KEY",
    r#"(KeywordPrimaryKey "PRIMARY KEY")
(Eof "")"#
  );
}

/// GROUP alone is not a keyword, only GROUP BY is
#[test]
fn base__compound_keyword_prefix_alone_is_identifier() {
  assert_token_stream!(
    "GROUP x",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Identifier "x")
(Eof "")"#
  );
}

/// Double-quoted identifier
#[test]
fn base__quoted_double() {
  assert_token_stream!(
    r#""my col""#,
    r#"(Identifier "\"my col\"")
(Eof "")"#
  );
}

/// Empty double-quoted identifier
#[test]
fn base__quoted_empty() {
  assert_token_stream!(
    r#""""#,
    r#"(Identifier "\"\"")
(Eof "")"#
  );
}

/// Double-quoted identifier containing spaces
#[test]
fn base__quoted_with_spaces() {
  assert_token_stream!(
    r#""my column""#,
    r#"(Identifier "\"my column\"")
(Eof "")"#
  );
}

/// Dot-qualified identifier
#[test]
fn base__dot_qualified() {
  assert_token_stream!(
    "a.b",
    r#"(Identifier "a")
(Dot ".")
(Identifier "b")
(Eof "")"#
  );
}

/// Star after dot for SELECT a.*
#[test]
fn base__star_qualified() {
  assert_token_stream!(
    "a.*",
    r#"(Identifier "a")
(Dot ".")
(Star "*")
(Eof "")"#
  );
}

/// Identifier immediately followed by string quote
#[test]
fn base__then_string_no_delimiter() {
  assert_token_stream!(
    "col'value'",
    r#"(Identifier "col")
(String "'value'")
(Eof "")"#
  );
}

/// Keyword immediately followed by string without space
#[test]
fn base__keyword_then_string_no_space() {
  assert_token_stream!(
    "SELECT'hello'",
    r#"(KeywordSelect "SELECT")
(String "'hello'")
(Eof "")"#
  );
}

/// Keyword immediately followed by quoted identifier
#[test]
fn base__keyword_then_quoted_identifier() {
  assert_token_stream!(
    r#"SELECT"col""#,
    r#"(KeywordSelect "SELECT")
(Identifier "\"col\"")
(Eof "")"#
  );
}

/// Keyword followed by alphanumeric char becomes identifier
#[test]
fn base__keyword_suffixed_with_char_is_identifier() {
  assert_token_stream!(
    "SELECTx",
    r#"(Identifier "SELECTx")
(Eof "")"#
  );
}

/// Keyword followed by underscore becomes identifier
#[test]
fn base__keyword_suffixed_with_underscore_is_identifier() {
  assert_token_stream!(
    "SELECT_all",
    r#"(Identifier "SELECT_all")
(Eof "")"#
  );
}

/// Keyword followed by digit becomes identifier
#[test]
fn base__keyword_suffixed_with_digit_is_identifier() {
  assert_token_stream!(
    "FROM1",
    r#"(Identifier "FROM1")
(Eof "")"#
  );
}

/// Compound keyword with tab between words
#[test]
fn base__keyword_compound_with_tab() {
  assert_token_stream!(
    "GROUP\tBY",
    r#"(KeywordGroupBy "GROUP\tBY")
(Eof "")"#
  );
}

/// Compound keyword with mixed whitespace between words
#[test]
fn base__keyword_compound_with_mixed_whitespace() {
  assert_token_stream!(
    "ORDER \t BY",
    r#"(KeywordOrderBy "ORDER \t BY")
(Eof "")"#
  );
}

/// Compound keyword with newline between words still matches
#[test]
fn base__keyword_compound_split_by_newline() {
  assert_token_stream!(
    "GROUP\nBY",
    r#"(KeywordGroupBy "GROUP\nBY")
(Eof "")"#
  );
}

/// Compound keyword with block comment between words still matches
#[test]
fn base__keyword_compound_split_by_comment() {
  assert_token_stream!(
    "GROUP /* comment */ BY",
    r#"(KeywordGroupBy "GROUP /* comment */ BY")
(Eof "")"#
  );
}

/// Compound keyword with inline comment between words still matches
#[test]
fn base__keyword_compound_split_by_inline_comment() {
  assert_token_stream!(
    "GROUP -- comment\nBY",
    r#"(KeywordGroupBy "GROUP -- comment\nBY")
(Eof "")"#
  );
}

/// Identifier longer than 128 bytes skips keyword lookup
#[test]
fn base__very_long_identifier() {
  let long = "a".repeat(200);
  let output = tokenize_snapshot::<TestDialect>(&long);
  assert_eq!(
    output,
    format!(
      r#"(Identifier "{long}")
(Eof "")"#
    )
  );
}

/// Compound keyword prefix at EOF produces identifier
#[test]
fn base__compound_keyword_prefix_at_eof() {
  assert_token_stream!(
    "GROUP",
    r#"(Identifier "GROUP")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by EOF after whitespace
#[test]
fn base__compound_keyword_prefix_whitespace_then_eof() {
  assert_token_stream!(
    "GROUP ",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by word starting with matching prefix
#[test]
fn base__compound_keyword_prefix_partial_match() {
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
fn base__compound_keyword_comment_no_spaces() {
  assert_token_stream!(
    "GROUP/* */BY",
    r#"(KeywordGroupBy "GROUP/* */BY")
(Eof "")"#
  );
}

/// Compound keyword prefix with comment then non-matching word
#[test]
fn base__compound_keyword_comment_then_partial_match() {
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
fn base__compound_keyword_then_punctuation() {
  assert_token_stream!(
    "GROUP BY)",
    r#"(KeywordGroupBy "GROUP BY")
(RParen ")")
(Eof "")"#
  );
}

/// Compound keyword prefix followed by bare CR
#[test]
fn base__compound_keyword_prefix_then_cr() {
  assert_token_stream!(
    "GROUP \r",
    r#"(Identifier "GROUP")
(Whitespace " ")
(Newline "\r")
(Eof "")"#
  );
}

/// Bracket-quoted identifier with a dialect that supports `[name]`
#[test]
fn base__bracket_quoted_identifier() {
  struct BracketDialect;
  impl DialectParser for BracketDialect {
    fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
      static QUOTES: &[DelimiterPair] = &[("\"", "\""), ("[", "]")];
      static CONFIG: LazyLock<DialectTokenizerConfig<BracketDialect>> = LazyLock::new(|| {
        let mut config = DialectTokenizerConfig::default();
        config.identifier_quotes = QUOTES;
        config
      });
      &CONFIG
    }
    fn parser_config() -> &'static DialectParserConfig<Self> {
      static CONFIG: LazyLock<DialectParserConfig<BracketDialect>> =
        LazyLock::new(DialectParserConfig::default);
      &CONFIG
    }
  }

  let output = tokenize_snapshot::<BracketDialect>("[my col]");
  assert_eq!(
    output,
    r#"(Identifier "[my col]")
(Eof "")"#,
    "\ninput: \"[my col]\""
  );
}
