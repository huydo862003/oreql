use super::*;

/// Dollar-quoted string literal $$...$$
#[test]
fn postgres__dollar_quoted__basic__should_parse() {
  assert_expression!(
    PostgresDialect,
    "$$dollar quoted$$",
    r#"(StringLiteral
  (HeredocString "$$dollar quoted$$"))"#
  );
}

/// Tagged dollar-quoted string literal $tag$...$tag$
#[test]
fn postgres__dollar_quoted__tagged__should_parse() {
  assert_expression!(
    PostgresDialect,
    "$body$function body$body$",
    r#"(StringLiteral
  (HeredocString "$body$function body$body$"))"#
  );
}

/// Tagged dollar-quoted with single letter tag
#[test]
fn postgres__dollar_quoted__single_letter_tag__should_parse() {
  assert_expression!(
    PostgresDialect,
    "$a$hello$a$",
    r#"(StringLiteral
  (HeredocString "$a$hello$a$"))"#
  );
}
