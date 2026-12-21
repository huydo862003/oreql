use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__create_view__redundant_before_as__should_recover_as() {
  assert_tree!(
    "CREATE VIEW v FOO AS SELECT 1",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1"))))))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
