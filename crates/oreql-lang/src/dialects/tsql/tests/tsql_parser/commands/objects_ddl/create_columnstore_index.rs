use super::*;

#[test]
fn tsql__commands__create_clustered_columnstore_index__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CLUSTERED COLUMNSTORE INDEX cci_t ON dbo.t",
    r#"(CreateIndexStatement
  (KeywordCreate "CREATE")
  (IndexTypeModifier
    (Whitespace " ")
    (KeywordClustered "CLUSTERED")
    (Whitespace " ")
    (KeywordColumnstore "COLUMNSTORE"))
  (Whitespace " ")
  (KeywordIndex "INDEX")
  (Whitespace " ")
  (Identifier "cci_t")
  (Whitespace " ")
  (KeywordOn "ON")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "t")))"#
  );
}
