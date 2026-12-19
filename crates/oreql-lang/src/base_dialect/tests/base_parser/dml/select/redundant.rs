use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__select__redundant_trailing_tokens__should_emit_error() {
  assert_tree!(
    "SELECT a FROM t FOO BAR",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))
        (Whitespace " ")
        (Identifier "FOO"))))
  (ErrorNode
    (Whitespace " ")
    (Identifier "BAR")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}

#[test]
fn base__select__redundant_between_clauses__should_emit_error() {
  assert_tree!(
    "SELECT a FROM t AS u FOO WHERE a = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (TableReference
          (Whitespace " ")
          (Identifier "t"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "u"))))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO")
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (Whitespace " ")
    (Identifier "a")
    (Whitespace " ")
    (Eq "=")
    (Whitespace " ")
    (Number "1")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
