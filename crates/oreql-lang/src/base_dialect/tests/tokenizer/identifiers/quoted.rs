use super::*;
use crate::types::DelimiterPair;
use std::sync::LazyLock;

/// Double-quoted identifier
#[test]
fn base__quoted_double__basic__should_parse() {
  assert_token_stream!(
    r#""my col""#,
    r#"(Identifier "\"my col\"")
(Eof "")"#
  );
}

/// Empty double-quoted identifier
#[test]
fn base__quoted_empty__basic__should_parse() {
  assert_token_stream!(
    r#""""#,
    r#"(Identifier "\"\"")
(Eof "")"#
  );
}

/// Double-quoted identifier containing spaces
#[test]
fn base__quoted_with_spaces__basic__should_parse() {
  assert_token_stream!(
    r#""my column""#,
    r#"(Identifier "\"my column\"")
(Eof "")"#
  );
}

/// Bracket-quoted identifier with a dialect that supports `[name]`
#[test]
fn base__bracket_quoted_identifier__basic__should_parse() {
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
