use super::*;

/// Comparison operators
#[test]
fn base__comparison_operators__basic__should_parse() {
  assert_token_stream!(
    ">=",
    r#"(Gte ">=")
(Eof "")"#
  );
  assert_token_stream!(
    "<=",
    r#"(Lte "<=")
(Eof "")"#
  );
  assert_token_stream!(
    "<>",
    r#"(LtGt "<>")
(Eof "")"#
  );
  assert_token_stream!(
    "!=",
    r#"(Neq "!=")
(Eof "")"#
  );
}

/// Arrow operators
#[test]
fn base__arrow_operators__basic__should_parse() {
  assert_token_stream!(
    "->",
    r#"(Arrow "->")
(Eof "")"#
  );
  assert_token_stream!(
    "->>",
    r#"(DArrow "->>")
(Eof "")"#
  );
  assert_token_stream!(
    "=>",
    r#"(FatArrow "=>")
(Eof "")"#
  );
}

/// Double pipe concatenation
#[test]
fn base__pipe_operators__basic__should_parse() {
  assert_token_stream!(
    "||",
    r#"(DPipe "||")
(Eof "")"#
  );
}

/// Trie picks >= over >, verifying longest-match trie behaviour
#[test]
fn base__longest_match_operator__basic__should_parse() {
  assert_token_stream!(
    ">= 1",
    r#"(Gte ">=")
(Whitespace " ")
(Number "1")
(Eof "")"#
  );
}

/// Two operators back to back without space
#[test]
fn base__consecutive_operators__basic__should_parse() {
  assert_token_stream!(
    ">=<=",
    r#"(Gte ">=")
(Lte "<=")
(Eof "")"#
  );
}

/// Plus operator before number
#[test]
fn base__plus_before_number__basic__should_parse() {
  assert_token_stream!(
    "+42",
    r#"(Plus "+")
(Number "42")
(Eof "")"#
  );
}

/// Double equals comparison operator
#[test]
fn base__double_eq_operator__basic__should_tokenize() {
  assert_token_stream!(
    "==",
    r#"(DEq "==")
(Eof "")"#
  );
}

/// Jinja block and expression delimiters
#[test]
fn base__jinja_delimiters__basic__should_tokenize() {
  assert_token_stream!(
    "{% {%+ {%- %} +%} -%} {{+ {{- +}} -}}",
    r#"(JinjaBlockStart "{%")
(Whitespace " ")
(JinjaBlockStart "{%+")
(Whitespace " ")
(JinjaBlockStart "{%-")
(Whitespace " ")
(JinjaBlockEnd "%}")
(Whitespace " ")
(JinjaBlockEnd "+%}")
(Whitespace " ")
(JinjaBlockEnd "-%}")
(Whitespace " ")
(JinjaExprStart "{{+")
(Whitespace " ")
(JinjaExprStart "{{-")
(Whitespace " ")
(JinjaExprEnd "+}}")
(Whitespace " ")
(JinjaExprEnd "-}}")
(Eof "")"#
  );
}
