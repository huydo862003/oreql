use super::*;
use crate::types::OreqlDiagnosticKind;

/* RAISE(ABORT, ...) */

/// RAISE with ABORT and error message
#[test]
fn sqlite__raise__abort_with_message__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "RAISE(ABORT, 'error message')",
    r#"(CallExpression
  (Identifier "RAISE")
  (LParen "(")
  (KeywordAbort "ABORT")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'error message'"))
  (RParen ")"))"#
  );
}

/* RAISE(FAIL, ...) */

/// RAISE with FAIL and error message
#[test]
fn sqlite__raise__fail_with_message__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "RAISE(FAIL, 'message')",
    r#"(CallExpression
  (Identifier "RAISE")
  (LParen "(")
  (KeywordFail "FAIL")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'message'"))
  (RParen ")"))"#
  );
}

/* RAISE(IGNORE) */

/// RAISE with IGNORE - IGNORE is a keyword so the parser cannot parse it as a function argument
#[test]
fn sqlite__raise__ignore__produces_incomplete_call__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "RAISE(IGNORE)",
    r#"(CallExpression
  (Identifier "RAISE")
  (LParen "("))"#,
    vec![
      OreqlDiagnosticKind::UnexpectedToken,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    ]
  );
}

/* RAISE(ROLLBACK, ...) */

/// RAISE with ROLLBACK - ROLLBACK is a keyword so the parser cannot parse it as a function argument
#[test]
fn sqlite__raise__rollback__produces_incomplete_call__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "RAISE(ROLLBACK, 'message')",
    r#"(CallExpression
  (Identifier "RAISE")
  (LParen "("))"#,
    vec![
      OreqlDiagnosticKind::UnexpectedToken,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    ]
  );
}
