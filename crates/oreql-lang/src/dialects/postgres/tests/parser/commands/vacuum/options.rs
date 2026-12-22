use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn postgres__vacuum__parenthesized_options_with_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM (FULL, VERBOSE, ANALYZE) t",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (LParen "(")
  (KeywordFull "FULL")
  (Comma ",")
  (Whitespace " ")
  (KeywordVerbose "VERBOSE")
  (Comma ",")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (RParen ")")
  (Whitespace " ")
  (Identifier "t"))"#,
    vec![]
  );
}

#[test]
fn postgres__vacuum__parenthesized_options_no_table__should_parse() {
  assert_tree!(
    PostgresDialect,
    "VACUUM (VERBOSE)",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (LParen "(")
  (KeywordVerbose "VERBOSE")
  (RParen ")"))"#,
    vec![]
  );
}

/// Unclosed parenthesized options emit ExpectedToken ")" and recover inside VacuumStatement
#[test]
fn postgres__vacuum__unclosed_options__should_emit_diagnostic() {
  assert_tree!(
    PostgresDialect,
    "VACUUM (FULL",
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (LParen "(")
  (KeywordFull "FULL"))"#,
    vec![OreqlDiagnosticKind::ExpectedToken { expected: ")" }]
  );
}
