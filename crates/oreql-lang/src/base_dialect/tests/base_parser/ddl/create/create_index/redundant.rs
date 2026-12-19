use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__create_index__redundant_before_on__should_recover_on() {
  assert_tree!(
    "CREATE INDEX idx FOO ON t (a)",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "idx")
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (OrderedExpression
    (Identifier "a"))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
