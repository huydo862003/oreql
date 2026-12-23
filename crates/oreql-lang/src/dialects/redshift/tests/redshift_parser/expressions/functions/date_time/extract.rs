use super::*;

#[test]
fn redshift__extract__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXTRACT(YEAR FROM dt)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "dt"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__extract_month__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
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

#[test]
fn redshift__extract_year__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXTRACT(YEAR FROM hire_date)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "YEAR")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "hire_date"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__extract_epoch__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXTRACT(epoch FROM dt)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "epoch")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "dt"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__extract_dow__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXTRACT(dow FROM dt)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "dow")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "dt"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__extract_doy__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "EXTRACT(doy FROM dt)",
    r#"(CallExpression
  (KeywordExtract "EXTRACT")
  (LParen "(")
  (ExtractArgumentSpecialForm
    (Identifier "doy")
    (Whitespace " ")
    (KeywordFrom "FROM")
    (Whitespace " ")
    (Identifier "dt"))
  (RParen ")"))"#
  );
}
