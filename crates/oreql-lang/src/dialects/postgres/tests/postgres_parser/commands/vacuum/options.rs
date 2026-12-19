use super::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::{OreqlDiagnosticKind, OreqlStringPool};

#[test]
fn postgres__vacuum__parenthesized_options_with_table__should_parse() {
  let sql = "VACUUM (FULL, VERBOSE, ANALYZE) t";
  let pool = OreqlStringPool::new(sql);
  let mut context = ParserContext::new(&pool);
  PostgresDialect::parse_statement(&mut context);
  assert!(
    context.diagnostics.is_empty(),
    "unexpected diagnostics: {:?}",
    context.diagnostics
  );
  assert_tree!(
    PostgresDialect,
    sql,
    r#"(VacuumStatement
  (KeywordVacuum "VACUUM")
  (Whitespace " ")
  (LParen "(")
  (KeywordFull "FULL")
  (Comma ",")
  (Whitespace " ")
  (Identifier "VERBOSE")
  (Comma ",")
  (Whitespace " ")
  (KeywordAnalyze "ANALYZE")
  (RParen ")")
  (TableReference
    (Whitespace " ")
    (Identifier "t")))"#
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
  (Identifier "VERBOSE")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__vacuum__unclosed_options_emits_diagnostic() {
  let pool = OreqlStringPool::new("VACUUM (FULL");
  let mut context = ParserContext::new(&pool);
  PostgresDialect::parse_statement(&mut context);
  assert_eq!(
    context
      .diagnostics
      .iter()
      .map(|diag| &diag.kind)
      .collect::<Vec<_>>(),
    vec![&OreqlDiagnosticKind::ExpectedToken { expected: ")" }]
  );
}
