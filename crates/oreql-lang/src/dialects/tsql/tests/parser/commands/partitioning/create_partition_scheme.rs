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

#[test]
fn tsql__commands__partitioning__create_partition_scheme__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE PARTITION SCHEME ps_month AS PARTITION pf_month TO (fg_01, fg_02, fg_03, [PRIMARY])",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (Identifier "SCHEME")
  (Whitespace " ")
  (Identifier "ps_month")
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (Identifier "pf_month")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (LParen "(")
  (Identifier "fg_01")
  (Comma ",")
  (Whitespace " ")
  (Identifier "fg_02")
  (Comma ",")
  (Whitespace " ")
  (Identifier "fg_03")
  (Comma ",")
  (Whitespace " ")
  (Identifier "[PRIMARY]")
  (RParen ")"))"#
  );
}
