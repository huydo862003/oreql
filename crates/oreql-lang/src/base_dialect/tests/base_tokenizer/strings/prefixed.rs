use super::*;

#[test]
fn base__prefixed_bit_string__basic__should_parse() {
  assert_prefixed!(
    "b'0101'",
    r#"(BitString "b'0101'")
(Eof "")"#
  );
  assert_prefixed!(
    "B'1100'",
    r#"(BitString "B'1100'")
(Eof "")"#
  );
}

/// x'...' and X'...' produce HexString
#[test]
fn base__prefixed_hex_string__basic__should_parse() {
  assert_prefixed!(
    "x'FF'",
    r#"(HexString "x'FF'")
(Eof "")"#
  );
  assert_prefixed!(
    "X'00AB'",
    r#"(HexString "X'00AB'")
(Eof "")"#
  );
}

/// N'...' and n'...' produce NationalString
#[test]
fn base__prefixed_national_string__basic__should_parse() {
  assert_prefixed!(
    "N'hello'",
    r#"(NationalString "N'hello'")
(Eof "")"#
  );
  assert_prefixed!(
    "n'world'",
    r#"(NationalString "n'world'")
(Eof "")"#
  );
}

/// U&'...' produces UnicodeString
#[test]
fn base__prefixed_unicode_string__basic__should_parse() {
  assert_prefixed!(
    "U&'text'",
    r#"(UnicodeString "U&'text'")
(Eof "")"#
  );
}

/// r'...' and R'...' produce RawString with escapes disabled
#[test]
fn base__prefixed_raw_string__basic__should_parse() {
  assert_prefixed!(
    "r'no\\escape'",
    r#"(RawString "r'no\\escape'")
(Eof "")"#
  );
  assert_prefixed!(
    "R'path'",
    r#"(RawString "R'path'")
(Eof "")"#
  );
}

/// Empty prefixed bit string
#[test]
fn base__prefixed_empty_bit_string__basic__should_parse() {
  assert_prefixed!(
    "b''",
    r#"(BitString "b''")
(Eof "")"#
  );
}

/// No matching prefix falls through to identifier
#[test]
fn base__prefixed_no_match_falls_through_to_identifier__basic__should_parse() {
  assert_prefixed!(
    "count",
    r#"(Identifier "count")
(Eof "")"#
  );
}

/* Dollar-quoted / heredoc strings */
