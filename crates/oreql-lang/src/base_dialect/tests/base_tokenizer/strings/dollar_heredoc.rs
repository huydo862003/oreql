use super::*;

#[test]
fn base__dollar_quoted_empty_tag__basic__should_parse() {
  assert_prefixed!(
    "$$hello world$$",
    r#"(HeredocString "$$hello world$$")
(Eof "")"#
  );
}

/// Tagged dollar-quoted string `$fn$body$fn$`
#[test]
fn base__dollar_quoted_with_tag__basic__should_parse() {
  assert_prefixed!(
    "$fn$SELECT 1$fn$",
    r#"(HeredocString "$fn$SELECT 1$fn$")
(Eof "")"#
  );
}

/// Empty body dollar-quoted string `$$$$`
#[test]
fn base__dollar_quoted_empty_body__basic__should_parse() {
  assert_prefixed!(
    "$$$$",
    r#"(HeredocString "$$$$")
(Eof "")"#
  );
}

/// Dollar-quoted string followed by other tokens
#[test]
fn base__dollar_quoted_followed_by_tokens__basic__should_parse() {
  assert_prefixed!(
    "$$body$$ + 1",
    r#"(HeredocString "$$body$$")
(Whitespace " ")
(Plus "+")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Bare `$` without a valid tag falls back to Variable
#[test]
fn base__dollar_bare_fallback__basic__should_parse() {
  assert_prefixed!(
    "$ + 1",
    r#"(Variable "$")
(Whitespace " ")
(Plus "+")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Tagged dollar-quoted with underscore in tag
#[test]
fn base__dollar_quoted_underscore_tag__basic__should_parse() {
  assert_prefixed!(
    "$my_tag$content$my_tag$",
    r#"(HeredocString "$my_tag$content$my_tag$")
(Eof "")"#
  );
}

/* Heredoc with identifier tag validation */

struct HeredocIdentDialect;
impl DialectParser for HeredocIdentDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static HEREDOC: &[DelimiterPair] = &[("$", "$")];

    static CONFIG: LazyLock<DialectTokenizerConfig<HeredocIdentDialect>> = LazyLock::new(|| {
      let mut config = DialectTokenizerConfig::default();
      config.heredoc_delimiters = HEREDOC;
      config.heredoc_tag_is_identifier = true;
      config
    });
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<HeredocIdentDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

macro_rules! assert_heredoc_ident {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output = tokenize_snapshot::<HeredocIdentDialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
}

/// Valid identifier tag with tag_is_identifier enabled
#[test]
fn base__heredoc_ident_valid_tag__basic__should_parse() {
  assert_heredoc_ident!(
    "$abc$body$abc$",
    r#"(HeredocString "$abc$body$abc$")
(Eof "")"#
  );
}

/// Empty tag is valid even with tag_is_identifier
#[test]
fn base__heredoc_ident_empty_tag__basic__should_parse() {
  assert_heredoc_ident!(
    "$$body$$",
    r#"(HeredocString "$$body$$")
(Eof "")"#
  );
}
