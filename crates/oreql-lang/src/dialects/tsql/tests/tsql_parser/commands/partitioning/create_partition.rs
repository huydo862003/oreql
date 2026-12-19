use super::*;

#[test]
fn tsql__commands__create_partition_function__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PARTITION FUNCTION pf_range (INT) AS RANGE RIGHT FOR VALUES (100, 200)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "pf_range")
  (Whitespace " ")
  (LParen "(")
  (DataType
    (KeywordInt "INT"))
  (RParen ")")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordRange "RANGE")
  (Whitespace " ")
  (KeywordRight "RIGHT")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (KeywordValues "VALUES")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "100"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "200"))
  (RParen ")"))"#
  );
}
