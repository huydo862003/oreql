use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__alter_table__redundant_trailing_tokens__should_emit_error() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN a INT FOO",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "a")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))
    (ErrorNode
      (Whitespace " ")
      (Identifier "FOO"))))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
