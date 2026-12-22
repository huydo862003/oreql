use super::*;

/// BigQuery MERGE INTO ... USING ... ON ... WHEN MATCHED THEN DELETE
#[test]
fn bigquery__merge__when_matched_delete__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN DELETE",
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
    (KeywordDelete "DELETE")))"#
  );
}

/// BigQuery MERGE WHEN NOT MATCHED BY SOURCE THEN DELETE: delete target-only rows
#[test]
fn bigquery__merge__when_not_matched_by_source_delete__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE t USING s ON t.id = s.id WHEN NOT MATCHED BY SOURCE THEN DELETE",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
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
    (KeywordDelete "DELETE")))"#
  );
}

/// BigQuery MERGE WHEN NOT MATCHED BY TARGET THEN INSERT: insert source-only rows into target
#[test]
fn bigquery__merge__when_not_matched_by_target_insert__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE t USING s ON t.id = s.id WHEN NOT MATCHED BY TARGET THEN INSERT VALUES (1)",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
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
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordBy "BY")
    (Whitespace " ")
    (KeywordTarget "TARGET")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (NumberLiteral
          (Number "1"))
        (RParen ")")))))"#
  );
}

/// BigQuery MERGE WHEN MATCHED THEN UPDATE SET and WHEN NOT MATCHED THEN INSERT ROW
#[test]
fn bigquery__merge__update_and_insert_row__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN UPDATE SET col = s.col WHEN NOT MATCHED THEN INSERT ROW",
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
        (Whitespace " ")
        (Identifier "col")
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Identifier "col")))))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (Whitespace " ")
    (KeywordRow "ROW")))"#
  );
}

/// BigQuery MERGE WHEN NOT MATCHED BY SOURCE THEN UPDATE
#[test]
fn bigquery__merge__not_matched_by_source_update__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN NOT MATCHED BY SOURCE THEN UPDATE SET a = 1",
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
    (KeywordUpdate "UPDATE")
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
          (Number "1"))))))"#
  );
}

/// BigQuery MERGE replace pattern: NOT MATCHED INSERT + NOT MATCHED BY SOURCE DELETE
#[test]
fn bigquery__merge__replace_pattern__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "MERGE INTO t USING s ON FALSE WHEN NOT MATCHED THEN INSERT (id) VALUES (s.id) WHEN NOT MATCHED BY SOURCE THEN DELETE",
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
    (BooleanLiteral
      (Whitespace " ")
      (KeywordFalse "FALSE")))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")")
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (DotExpression
          (Identifier "s")
          (Dot ".")
          (Identifier "id"))
        (RParen ")"))))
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
    (KeywordDelete "DELETE")))"#
  );
}
