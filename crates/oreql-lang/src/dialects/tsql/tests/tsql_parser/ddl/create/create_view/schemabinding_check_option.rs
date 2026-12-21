use super::*;

#[test]
fn tsql__create_view__schemabinding_and_check_option__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE VIEW dbo.v_t WITH SCHEMABINDING AS SELECT id FROM dbo.t WITH CHECK OPTION",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "v_t"))
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "SCHEMABINDING")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "id")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (TableWithExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "dbo")
            (Dot ".")
            (Identifier "t"))
          (WithProperty
            (Whitespace " ")
            (KeywordWith "WITH")
            (Whitespace " ")
            (KeywordCheck "CHECK")
            (DataType
              (Whitespace " ")
              (KeywordOption "OPTION"))))))))"#
  );
}
