use super::*;

#[test]
fn tsql__commands__alter_partition_function_split__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER PARTITION FUNCTION pf_range() SPLIT RANGE (150)",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "pf_range")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (Identifier "SPLIT")
  (Whitespace " ")
  (KeywordRange "RANGE")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "150"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__commands__alter_partition_function_merge__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER PARTITION FUNCTION pf_range() MERGE RANGE (100)",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (KeywordFunction "FUNCTION")
  (Whitespace " ")
  (Identifier "pf_range")
  (LParen "(")
  (RParen ")")
  (Whitespace " ")
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordRange "RANGE")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "100"))
  (RParen ")"))"#
  );
}
