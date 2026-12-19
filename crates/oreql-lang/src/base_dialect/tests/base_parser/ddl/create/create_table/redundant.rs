use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__create_table__redundant_before_body__should_recover_schema() {
  assert_tree!(
    "CREATE TABLE t FOO (a INT)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "a")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT")))
  (RParen ")"))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
