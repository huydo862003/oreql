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
  (DotExpression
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

#[test]
fn tsql__commands__bulk_insert__schema_qualified__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BULK INSERT dbo.orders FROM '/data/orders.csv' WITH (FIELDTERMINATOR = '|')",
    r#"(BulkInsertStatement
  (KeywordBulk "BULK")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "orders"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/data/orders.csv'"))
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
        (String "'|'")))
    (RParen ")")))"#
  );
}
#[test]
fn tsql__commands__bulk_insert__schema_qualified__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "BULK INSERT dbo.emp FROM '/data/emp.txt' WITH (FIRSTROW = 2)",
    r#"(BulkInsertStatement
  (KeywordBulk "BULK")
  (Whitespace " ")
  (KeywordInsert "INSERT")
  (DotExpression
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "emp"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (StringLiteral
    (Whitespace " ")
    (String "'/data/emp.txt'"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FIRSTROW")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))
    (RParen ")")))"#
  );
}
