use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__insert__redundant_between_hooks__should_recover_into() {
  assert_tree!(
    "INSERT FOO INTO t (a) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (ErrorNode
      (Whitespace " ")
      (Identifier "FOO"))
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "a"))
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn base__insert__redundant_trailing_tokens__should_emit_error() {
  assert_tree!(
    "INSERT INTO t VALUES (1) FOO BAR",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (TableReference
      (Whitespace " ")
      (Identifier "t")))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")")))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO")
    (Whitespace " ")
    (Identifier "BAR")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
