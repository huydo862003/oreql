use super::*;
use crate::OreqlDiagnosticKind;

#[test]
fn base__merge__redundant_before_using__should_recover_using() {
  assert_tree!(
    "MERGE INTO t AS dst FOO USING s ON dst.id = s.id WHEN MATCHED THEN DELETE",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableAliasExpression
    (TableReference
      (Whitespace " ")
      (Identifier "t"))
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "dst"))
  (ErrorNode
    (Whitespace " ")
    (Identifier "FOO"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (TableReference
      (Whitespace " ")
      (Identifier "s")))
  (JoinOnClause
    (Whitespace " ")
    (KeywordOn "ON")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "dst")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "id"))))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordDelete "DELETE")))"#,
    vec![OreqlDiagnosticKind::UnexpectedToken]
  );
}
