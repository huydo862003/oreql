use super::*;

/// NOW function call with no arguments
#[test]
fn mysql__with_now__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "NOW()",
    r#"(CallExpression
  (Identifier "NOW")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* VERSION */

/// DATE function call with one argument
#[test]
fn mysql__with_date__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "DATE('2024-01-01')",
    r#"(CallExpression
  (KeywordDate "DATE")
  (LParen "(")
  (StringLiteral
    (String "'2024-01-01'"))
  (RParen ")"))"#
  );
}

/* LAST_INSERT_ID */

/// CURDATE function with no arguments
#[test]
fn mysql__curdate__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CURDATE()",
    r#"(CallExpression
  (Identifier "CURDATE")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* UNIX_TIMESTAMP */

/// UNIX_TIMESTAMP function with no arguments
#[test]
fn mysql__unix_timestamp__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "UNIX_TIMESTAMP()",
    r#"(CallExpression
  (Identifier "UNIX_TIMESTAMP")
  (LParen "(")
  (RParen ")"))"#
  );
}

/* UUID */

#[test]
fn mysql__date_add__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "DATE_ADD(d, INTERVAL 1 DAY)",
    r#"(CallExpression
  (Identifier "DATE_ADD")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (IntervalLiteral
    (Whitespace " ")
    (KeywordInterval "INTERVAL")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (Identifier "DAY"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__date_sub__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "DATE_SUB(d, INTERVAL 1 MONTH)",
    r#"(CallExpression
  (Identifier "DATE_SUB")
  (LParen "(")
  (Identifier "d")
  (Comma ",")
  (IntervalLiteral
    (Whitespace " ")
    (KeywordInterval "INTERVAL")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (Identifier "MONTH"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__datediff__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__format__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "FORMAT(salary, 2)",
    r#"(CallExpression
  (KeywordFormat "FORMAT")
  (LParen "(")
  (Identifier "salary")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__to_char__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "TO_CHAR(sysdate, 'YYYY-MM-DD')",
    r#"(CallExpression
  (Identifier "TO_CHAR")
  (LParen "(")
  (Identifier "sysdate")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'YYYY-MM-DD'"))
  (RParen ")"))"#
  );
}
#[test]
fn mysql__convert_to_int__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONVERT('123', INT)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (StringLiteral
      (String "'123'"))
    (Comma ",")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__convert_using__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CONVERT('text' USING utf8)",
    r#"(CallExpression
  (KeywordConvert "CONVERT")
  (LParen "(")
  (ConvertArgumentSpecialForm
    (StringLiteral
      (String "'text'"))
    (Whitespace " ")
    (KeywordUsing "USING")
    (Whitespace " ")
    (Identifier "utf8"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__timestampadd__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__timestampdiff__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__str_to_date__basic__should_parse() {
  assert_expression!(
    MysqlDialect,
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
