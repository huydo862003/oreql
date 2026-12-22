use super::*;

/// LPAD - SQL:2023 string padding (left)
#[test]
fn base__string_functions__lpad__should_parse() {
  assert_expression!(
    "LPAD(s, 10, '0')",
    r#"(CallExpression
  (Identifier "LPAD")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'0'"))
  (RParen ")"))"#
  );
}

/// RPAD - SQL:2023 string padding (right)
#[test]
fn base__string_functions__rpad__should_parse() {
  assert_expression!(
    "RPAD(s, 10, ' ')",
    r#"(CallExpression
  (Identifier "RPAD")
  (LParen "(")
  (Identifier "s")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "10"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "' '"))
  (RParen ")"))"#
  );
}

/// CHARACTER_LENGTH - ISO SQL E021-04
#[test]
fn base__string_functions__character_length__should_parse() {
  assert_expression!(
    "CHARACTER_LENGTH(s)",
    r#"(CallExpression
  (Identifier "CHARACTER_LENGTH")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// OCTET_LENGTH - ISO SQL E021-05
#[test]
fn base__string_functions__octet_length__should_parse() {
  assert_expression!(
    "OCTET_LENGTH(s)",
    r#"(CallExpression
  (Identifier "OCTET_LENGTH")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// CONCAT - ISO SQL E021-07 character value functions
#[test]
fn base__string_functions__concat__should_parse() {
  assert_expression!(
    "CONCAT(a, b, c)",
    r#"(CallExpression
  (Identifier "CONCAT")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (Whitespace " ")
  (Identifier "b")
  (Comma ",")
  (Whitespace " ")
  (Identifier "c")
  (RParen ")"))"#
  );
}

/// UPPER / LOWER - ISO SQL E021-11 character value functions
#[test]
fn base__string_functions__upper_lower__should_parse() {
  assert_expression!(
    "UPPER(s)",
    r#"(CallExpression
  (Identifier "UPPER")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
  assert_expression!(
    "LOWER(s)",
    r#"(CallExpression
  (Identifier "LOWER")
  (LParen "(")
  (Identifier "s")
  (RParen ")"))"#
  );
}

/// TRANSLATE function (comma-separated form) - ISO SQL E021-11 / common extension
#[test]
fn base__string_functions__translate__should_parse() {
  assert_expression!(
    "TRANSLATE('abc', 'ab', '12')",
    r#"(CallExpression
  (Identifier "TRANSLATE")
  (LParen "(")
  (StringLiteral
    (String "'abc'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'ab'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'12'"))
  (RParen ")"))"#
  );
}
