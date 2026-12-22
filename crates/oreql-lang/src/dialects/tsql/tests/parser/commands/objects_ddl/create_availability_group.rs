use super::*;

#[test]
fn tsql__commands__create_availability_group__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE AVAILABILITY GROUP ag1 FOR DATABASE db1 REPLICA ON 'N1' WITH (ENDPOINT_URL = 'TCP://N1:5022', AVAILABILITY_MODE = SYNCHRONOUS_COMMIT)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAvailability "AVAILABILITY")
  (Whitespace " ")
  (Identifier "GROUP")
  (Whitespace " ")
  (Identifier "ag1")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordDatabase "DATABASE")
  (Whitespace " ")
  (Identifier "db1")
  (Whitespace " ")
  (Identifier "REPLICA")
  (Whitespace " ")
  (KeywordOn "ON")
  (StringLiteral
    (Whitespace " ")
    (String "'N1'"))
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "ENDPOINT_URL")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'TCP://N1:5022'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "AVAILABILITY_MODE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "SYNCHRONOUS_COMMIT"))
    (RParen ")")))"#
  );
}
