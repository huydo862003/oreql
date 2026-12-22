use super::*;

#[test]
fn tsql__select__openrowset_bulk__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENROWSET(BULK '/tmp/data.csv', SINGLE_CLOB) AS d",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableAliasExpression
        (CallExpression
          (Whitespace " ")
          (KeywordOpenrowset "OPENROWSET")
          (LParen "(")
          (KeywordBulk "BULK")
          (StringLiteral
            (Whitespace " ")
            (String "'/tmp/data.csv'"))
          (Comma ",")
          (Whitespace " ")
          (Identifier "SINGLE_CLOB")
          (RParen ")"))
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "d")))))"#
  );
}

/// T-SQL `OPENDATASOURCE('provider', 'connect_string').db.schema.t` 4-part name
#[test]
fn tsql__select__opendatasource() {
  assert_tree!(
    TsqlDialect,
    "SELECT * FROM OPENDATASOURCE('SQLOLEDB', 'Data Source=srv').Northwind.dbo.Orders",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
        (DotExpression
          (DotExpression
            (CallExpression
              (Whitespace " ")
              (Identifier "OPENDATASOURCE")
              (LParen "(")
              (StringLiteral
                (String "'SQLOLEDB'"))
              (Comma ",")
              (StringLiteral
                (Whitespace " ")
                (String "'Data Source=srv'"))
              (RParen ")"))
            (Dot ".")
            (Identifier "Northwind"))
          (Dot ".")
          (Identifier "dbo"))
        (Dot ".")
        (Identifier "Orders")))))"#
  );
}
