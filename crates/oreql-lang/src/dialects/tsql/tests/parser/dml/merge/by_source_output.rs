use super::*;

#[test]
fn tsql__merge__by_source_output__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "MERGE INTO t USING s ON t.code = s.id WHEN NOT MATCHED BY SOURCE THEN DELETE OUTPUT DELETED.id",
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
        (Identifier "code"))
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
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (KeywordSource "SOURCE")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordDelete "DELETE"))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (DotExpression
      (Whitespace " ")
      (Identifier "DELETED")
      (Dot ".")
      (Identifier "id"))))"#
  );
}

/// T-SQL MERGE OUTPUT $action - `$action` special column reference in MERGE OUTPUT clause
#[test]
fn tsql__merge__output_action__should_parse() {
  assert_tree!(
    TsqlDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET t.val = s.val OUTPUT $action, inserted.id INTO log_t",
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
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "val"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Identifier "val")))))
  (OutputClause
    (Whitespace " ")
    (KeywordOutput "OUTPUT")
    (Whitespace " ")
    (Identifier "$action")
    (Comma ",")
    (DotExpression
      (Whitespace " ")
      (Identifier "inserted")
      (Dot ".")
      (Identifier "id"))
    (IntoClause
      (Whitespace " ")
      (KeywordInto "INTO")
      (TableExpression
        (Whitespace " ")
        (Identifier "log_t")))))"#
  );
}
