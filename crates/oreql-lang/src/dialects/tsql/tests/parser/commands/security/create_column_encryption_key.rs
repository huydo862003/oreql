use super::*;

#[test]
fn tsql__commands__create_column_encryption_key__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE COLUMN ENCRYPTION KEY cek1 WITH VALUES (COLUMN_MASTER_KEY = cmk1, ALGORITHM = 'RSA_OAEP', ENCRYPTED_VALUE = 0x01)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (Identifier "ENCRYPTION")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "cek1")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordValues "VALUES")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "COLUMN_MASTER_KEY")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "cmk1"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ALGORITHM")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'RSA_OAEP'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ENCRYPTED_VALUE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (HexString "0x01"))
    (RParen ")")))"#
  );
}
