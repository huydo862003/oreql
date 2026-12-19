use super::*;

#[test]
fn tsql__commands__create_partition_scheme__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PARTITION SCHEME ps_range AS PARTITION pf_range ALL TO ([PRIMARY])",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (Identifier "SCHEME")
  (Whitespace " ")
  (Identifier "ps_range")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (Identifier "pf_range")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (LParen "(")
  (Identifier "[PRIMARY]")
  (RParen ")"))"#
  );
}
