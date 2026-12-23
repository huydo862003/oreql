use super::*;

#[test]
fn redshift__stddev__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STDDEV(salary)",
    r#"(CallExpression
  (Identifier "STDDEV")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__variance__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "VARIANCE(salary)",
    r#"(CallExpression
  (Identifier "VARIANCE")
  (LParen "(")
  (Identifier "salary")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__corr__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CORR(x, y)",
    r#"(CallExpression
  (Identifier "CORR")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__covar_pop__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COVAR_POP(x, y)",
    r#"(CallExpression
  (Identifier "COVAR_POP")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__covar_samp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "COVAR_SAMP(x, y)",
    r#"(CallExpression
  (Identifier "COVAR_SAMP")
  (LParen "(")
  (Identifier "x")
  (Comma ",")
  (Whitespace " ")
  (Identifier "y")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__stddev_pop__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STDDEV_POP(col)",
    r#"(CallExpression
  (Identifier "STDDEV_POP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__stddev_samp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "STDDEV_SAMP(col)",
    r#"(CallExpression
  (Identifier "STDDEV_SAMP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__var_pop__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "VAR_POP(col)",
    r#"(CallExpression
  (Identifier "VAR_POP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__var_samp__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "VAR_SAMP(col)",
    r#"(CallExpression
  (Identifier "VAR_SAMP")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_slope__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_SLOPE(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SLOPE")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_intercept__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_INTERCEPT(y, x)",
    r#"(CallExpression
  (Identifier "REGR_INTERCEPT")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_count__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_COUNT(y, x)",
    r#"(CallExpression
  (Identifier "REGR_COUNT")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_r2__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_R2(y, x)",
    r#"(CallExpression
  (Identifier "REGR_R2")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_sxx__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_SXX(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SXX")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_sxy__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_SXY(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SXY")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__regr_syy__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "REGR_SYY(y, x)",
    r#"(CallExpression
  (Identifier "REGR_SYY")
  (LParen "(")
  (Identifier "y")
  (Comma ",")
  (Whitespace " ")
  (Identifier "x")
  (RParen ")"))"#
  );
}
