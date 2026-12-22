use super::*;

#[test]
fn oracle__merge__when_not_matched_and_condition__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO t USING u ON t.id = u.id WHEN NOT MATCHED AND u.active = 1 THEN INSERT (id) VALUES (u.id)",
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
    (Identifier "u"))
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
        (Identifier "u")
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
    (KeywordAnd "AND")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "u")
        (Dot ".")
        (Identifier "active"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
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
          (Identifier "u")
          (Dot ".")
          (Identifier "id"))
        (RParen ")")))))"#
  );
}

#[test]
fn oracle__merge__when_matched_and_condition__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO t USING u ON t.id = u.id WHEN MATCHED AND u.del = 1 THEN DELETE",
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
    (Identifier "u"))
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
        (Identifier "u")
        (Dot ".")
        (Identifier "id"))))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordAnd "AND")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "u")
        (Dot ".")
        (Identifier "del"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordDelete "DELETE")))"#
  );
}

/// Oracle MERGE combined update+delete in WHEN MATCHED clause
#[test]
fn oracle__merge__combined_update_delete__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO t USING s ON (t.id = s.id) WHEN MATCHED THEN UPDATE SET t.val = s.val DELETE WHERE t.val IS NULL WHEN NOT MATCHED THEN INSERT (id, val) VALUES (s.id, s.val)",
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
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (DotExpression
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
          (Identifier "id")))
      (RParen ")")))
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
          (Identifier "val"))))
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (IsExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "val"))
        (Whitespace " ")
        (KeywordIs "IS")
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL")))))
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
    (Comma ",")
    (Whitespace " ")
    (Identifier "val")
    (RParen ")")
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (TupleExpression
        (Whitespace " ")
        (LParen "(")
        (DotExpression
          (Identifier "s")
          (Dot ".")
          (Identifier "id"))
        (Comma ",")
        (DotExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Identifier "val"))
        (RParen ")")))))"#
  );
}
