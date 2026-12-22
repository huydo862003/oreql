use super::*;

/// Redshift MERGE INTO t USING s ON cond REMOVE DUPLICATES (Redshift-specific)
#[test]
fn redshift__merge__remove_duplicates__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "MERGE INTO t USING s ON t.id = s.id REMOVE DUPLICATES",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (Whitespace " ")
    (Identifier "s"))
  (JoinOnClause
    (Whitespace " ")
    (KeywordOn "ON")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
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
  (Whitespace " ")
  (KeywordRemove "REMOVE")
  (Whitespace " ")
  (KeywordDuplicates "DUPLICATES"))"#
  );
}
