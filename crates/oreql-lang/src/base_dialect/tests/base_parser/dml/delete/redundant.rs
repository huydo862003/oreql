use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__delete__redundant_trailing_tokens__should_emit_error() {
  assert_tree!(
    "DELETE FROM t WHERE a = 1 FOO",
    r#"(DeleteStatement
  (KeywordDelete "DELETE")
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
