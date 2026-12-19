use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__update__redundant_before_set__should_recover_set() {
  assert_tree!(
    "UPDATE t AS u FOO SET a = 1",
    r#"(UpdateStatement
  (KeywordUpdate "UPDATE")
  (TableExpression
    (TableAliasExpression
      (TableReference
        (Whitespace " ")
        (Identifier "t"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (Identifier "u")))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
  (SetClause
    (Whitespace " ")
    (KeywordSet "SET")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
