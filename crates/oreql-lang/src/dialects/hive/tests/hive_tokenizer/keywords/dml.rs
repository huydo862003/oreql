use super::*;

#[test]
fn hive__tokenizer__keyword_distribute_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"DISTRIBUTE BY"#,
    r#"(KeywordDistributeBy "DISTRIBUTE BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_sort_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SORT BY"#,
    r#"(KeywordSortBy "SORT BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_cluster_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"CLUSTER BY"#,
    r#"(KeywordClusterBy "CLUSTER BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_lateral_view__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"LATERAL VIEW"#,
    r#"(KeywordLateralView "LATERAL VIEW")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_rlike__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"RLIKE"#,
    r#"(KeywordRlike "RLIKE")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_regexp_alias__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"REGEXP"#,
    r#"(KeywordRegexp "REGEXP")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_overwrite__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"OVERWRITE"#,
    r#"(KeywordOverwrite "OVERWRITE")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_inpath__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"INPATH"#,
    r#"(KeywordInpath "INPATH")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_msck__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"MSCK"#,
    r#"(KeywordMsck "MSCK")
(Eof "")"#
  );
}
