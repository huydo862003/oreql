use super::*;

#[test]
fn base__alter_view__rename__should_parse() {
  assert_tree!(
    "ALTER VIEW myview RENAME TO newview",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "myview")
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "newview")))"#
  );
}

#[test]
fn base__alter_view__rename_schema_qualified__should_parse() {
  assert_tree!(
    "ALTER VIEW reports.v_sales RENAME TO reports.v_revenue",
    r#"(AlterViewStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "reports")
    (Dot ".")
    (Identifier "v_sales"))
  (AlterTableRenameClause
    (Whitespace " ")
    (KeywordRename "RENAME")
    (Whitespace " ")
    (KeywordTo "TO")
    (DotExpression
      (Whitespace " ")
      (Identifier "reports")
      (Dot ".")
      (Identifier "v_revenue"))))"#
  );
}
