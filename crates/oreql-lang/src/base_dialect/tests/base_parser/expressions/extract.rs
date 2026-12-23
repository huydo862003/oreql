use super::*;

/// EXTRACT function
#[test]
fn base__extract__extract_expression__should_parse() {
  assert_expression!(
    "EXTRACT(YEAR FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

/// EXTRACT MONTH
#[test]
fn base__extract__month__should_parse() {
  assert_expression!(
    "EXTRACT(MONTH FROM hire_date)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "MONTH")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "hire_date"))
  (RParen ")"))"#
  );
}

/// EXTRACT DAY
#[test]
fn base__extract__day__should_parse() {
  assert_expression!(
    "EXTRACT(DAY FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "DAY")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

/// EXTRACT HOUR - ISO SQL F051
#[test]
fn base__extract__hour__should_parse() {
  assert_expression!(
    "EXTRACT(HOUR FROM ts)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "HOUR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "ts"))
  (RParen ")"))"#
  );
}

/// EXTRACT MINUTE - ISO SQL F051
#[test]
fn base__extract__minute__should_parse() {
  assert_expression!(
    "EXTRACT(MINUTE FROM ts)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "MINUTE")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "ts"))
  (RParen ")"))"#
  );
}

/// EXTRACT SECOND - ISO SQL F051
#[test]
fn base__extract__second__should_parse() {
  assert_expression!(
    "EXTRACT(SECOND FROM ts)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "SECOND")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "ts"))
  (RParen ")"))"#
  );
}

/// EXTRACT QUARTER
#[test]
fn base__extract__quarter__should_parse() {
  assert_expression!(
    "EXTRACT(QUARTER FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "QUARTER")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}

/// EXTRACT WEEK
#[test]
fn base__extract__week__should_parse() {
  assert_expression!(
    "EXTRACT(WEEK FROM d)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "WEEK")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "d"))
  (RParen ")"))"#
  );
}
