use super::*;

/// T-SQL CREATE VIEW basic
#[test]
fn tsql__create_view__basic__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE VIEW v AS SELECT id FROM t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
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
        (Whitespace " ")
        (Identifier "t")))))"#
  );
}

/// T-SQL CREATE VIEW WITH SCHEMABINDING
#[test]
fn tsql__create_view__with_schemabinding__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE VIEW v WITH SCHEMABINDING AS SELECT id FROM dbo.t",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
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
        (DotExpression
          (Whitespace " ")
          (Identifier "dbo")
          (Dot ".")
          (Identifier "t"))))))"#
  );
}

/// T-SQL CREATE OR ALTER VIEW
#[test]
fn tsql__create_or_alter_view__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE OR ALTER VIEW v AS SELECT 1 AS col",
    r#"(CreateViewStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordView "VIEW")
  (Whitespace " ")
  (Identifier "v")
  (Whitespace " ")
  (KeywordAs "AS")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (AliasExpression
          (NumberLiteral
            (Whitespace " ")
            (Number "1"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "col"))))))"#
  );
}
