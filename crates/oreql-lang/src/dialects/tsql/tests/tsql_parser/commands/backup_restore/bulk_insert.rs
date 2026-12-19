use super::*;

#[test]
fn tsql__commands__bulk_insert__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BULK INSERT dbo.t FROM '/tmp/data.csv' WITH (FIELDTERMINATOR = ',', ROWTERMINATOR = '\n')",
    r#"(BulkInsertStatement
  (KeywordBulk "BULK")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/tmp/data.csv'"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FIELDTERMINATOR")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "','")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ROWTERMINATOR")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'\n'")))
    (RParen ")")))"#
  );
}
