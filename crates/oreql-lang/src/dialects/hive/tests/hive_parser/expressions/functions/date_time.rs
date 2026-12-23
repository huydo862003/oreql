use super::*;

#[test]
fn hive__extract__basic__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__current_date__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "CURRENT_DATE",
    r#"(CallExpression
  (KeywordCurrentDate "CURRENT_DATE"))"#
  );
}

#[test]
fn hive__unix_timestamp__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "UNIX_TIMESTAMP()",
    r#"(CallExpression
  (Identifier "UNIX_TIMESTAMP")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn hive__date_format__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATE_FORMAT(d, '%Y-%m')",
    r#"(CallExpression
  (Identifier "DATE_FORMAT")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m'"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__date_add__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATE_ADD(d, 7)",
    r#"(CallExpression
  (Identifier "DATE_ADD")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "7"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__datediff__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "DATEDIFF(d1, d2)",
    r#"(CallExpression
  (Identifier "DATEDIFF")
  (LParen "(")
  (Identifier "d1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "d2")
  (RParen ")"))"#
  );
}

#[test]
fn hive__timestampadd__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "TIMESTAMPADD(MONTH, 1, NOW())",
    r#"(CallExpression
  (Identifier "TIMESTAMPADD")
  (LParen "(")
  (Identifier "MONTH")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Comma ",")
  (CallExpression
    (Whitespace " ")
    (Identifier "NOW")
    (LParen "(")
    (RParen ")"))
  (RParen ")"))"#
  );
}

#[test]
fn hive__timestampdiff__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "TIMESTAMPDIFF(DAY, start_date, end_date)",
    r#"(CallExpression
  (Identifier "TIMESTAMPDIFF")
  (LParen "(")
  (Identifier "DAY")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_date")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_date")
  (RParen ")"))"#
  );
}

#[test]
fn hive__str_to_date__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "STR_TO_DATE('2024-01-01', '%Y-%m-%d')",
    r#"(CallExpression
  (Identifier "STR_TO_DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'%Y-%m-%d'"))
  (RParen ")"))"#
  );
}
