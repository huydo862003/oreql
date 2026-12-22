use super::*;
use crate::base_dialect::tokenizer_config::DelimiterPair;
use crate::base_dialect::{DialectParser, DialectParserConfig, DialectTokenizerConfig};
use oreql_utils::ByteSet;
use std::sync::LazyLock;

/* Prefixed strings */

struct PrefixedStringDialect;
impl DialectParser for PrefixedStringDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static BIT: &[DelimiterPair] = &[("b'", "'"), ("B'", "'")];
    static HEX: &[DelimiterPair] = &[("x'", "'"), ("X'", "'")];
    static BYTE: &[DelimiterPair] = &[("b'", "'")];
    static RAW: &[DelimiterPair] = &[("r'", "'"), ("R'", "'")];
    static NATIONAL: &[DelimiterPair] = &[("N'", "'"), ("n'", "'")];
    static UNICODE: &[DelimiterPair] = &[("U&'", "'")];
    static HEREDOC: &[DelimiterPair] = &[("$", "$")];

    static CONFIG: LazyLock<DialectTokenizerConfig<PrefixedStringDialect>> = LazyLock::new(|| {
      let mut config = DialectTokenizerConfig::default();
      config.bit_string_delimiters = BIT;
      config.hex_string_delimiters = HEX;
      config.byte_string_delimiters = BYTE;
      config.raw_string_delimiters = RAW;
      config.national_string_delimiters = NATIONAL;
      config.unicode_string_delimiters = UNICODE;
      config.heredoc_delimiters = HEREDOC;
      config.are_escapes_allowed_in_raw_strings = false;
      config
    });
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<PrefixedStringDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

macro_rules! assert_prefixed {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output = tokenize_snapshot::<PrefixedStringDialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
}

mod dollar_heredoc;
mod prefixed;
mod quote_styles;
