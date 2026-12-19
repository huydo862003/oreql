use super::*;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::{OreqlDiagnosticKind, OreqlStringPool};

#[test]
fn postgres__copy__with_parenthesized_options__should_parse() {
  let sql = "COPY users FROM STDIN WITH (FORMAT csv, HEADER true)";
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
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "STDIN")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "csv")
  (Comma ",")
  (Whitespace " ")
  (Identifier "HEADER")
  (Whitespace " ")
  (KeywordTrue "true")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__copy__parenthesized_options_nested_parens__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users TO STDOUT (FORMAT csv, FORCE_QUOTE (id, name))",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "STDOUT")
  (Whitespace " ")
  (LParen "(")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "csv")
  (Comma ",")
  (Whitespace " ")
  (Identifier "FORCE_QUOTE")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")")
  (RParen ")"))"#
  );
}

#[test]
fn postgres__copy__with_options_and_where__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WITH (FORMAT csv) WHERE id > 0",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "STDIN")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (LParen "(")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "csv")
  (RParen ")")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "id")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

#[test]
fn postgres__copy__where_clause__should_parse() {
  assert_tree!(
    PostgresDialect,
    "COPY users FROM STDIN WHERE active = true",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "STDIN")
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "active")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (BooleanLiteral
        (Whitespace " ")
        (KeywordTrue "true")))))"#
  );
}

#[test]
fn postgres__copy__unclosed_options_emits_diagnostic() {
  let pool = OreqlStringPool::new("COPY users FROM STDIN WITH (FORMAT csv");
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
