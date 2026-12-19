use super::*;

#[test]
fn tsql__commands__alter_partition_scheme_next_used__should_parse() {
  assert_tree!(
    TsqlDialect,
    "ALTER PARTITION SCHEME ps_range NEXT USED [PRIMARY]",
    r#"(AlterObjectStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordPartition "PARTITION")
  (Whitespace " ")
  (Identifier "SCHEME")
  (Whitespace " ")
  (Identifier "ps_range")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (Identifier "USED")
  (Whitespace " ")
  (Identifier "[PRIMARY]"))"#
  );
}
