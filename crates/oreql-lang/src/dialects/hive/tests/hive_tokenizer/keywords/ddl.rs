use super::*;

#[test]
fn hive__tokenizer__keyword_partitioned_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"PARTITIONED BY"#,
    r#"(KeywordPartitionedBy "PARTITIONED BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_partition_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"PARTITION BY"#,
    r#"(KeywordPartitionBy "PARTITION BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_clustered_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"CLUSTERED BY"#,
    r#"(KeywordClusteredBy "CLUSTERED BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_sorted_by__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SORTED BY"#,
    r#"(KeywordSortedBy "SORTED BY")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_row_format__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"ROW FORMAT"#,
    r#"(KeywordRowFormat "ROW FORMAT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_stored__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"STORED"#,
    r#"(KeywordStored "STORED")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_serde__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SERDE"#,
    r#"(KeywordSerde "SERDE")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_serdeproperties__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SERDEPROPERTIES"#,
    r#"(KeywordSerdeproperties "SERDEPROPERTIES")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_tblproperties__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"TBLPROPERTIES"#,
    r#"(KeywordTblproperties "TBLPROPERTIES")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_skewed__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"SKEWED"#,
    r#"(KeywordSkewed "SKEWED")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_inputformat__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"INPUTFORMAT"#,
    r#"(KeywordInputformat "INPUTFORMAT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_outputformat__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"OUTPUTFORMAT"#,
    r#"(KeywordOutputformat "OUTPUTFORMAT")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_buckets__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"BUCKETS"#,
    r#"(KeywordBuckets "BUCKETS")
(Eof "")"#
  );
}

#[test]
fn hive__tokenizer__keyword_location__should_tokenize() {
  assert_token_stream!(
    HiveDialect,
    r#"LOCATION"#,
    r#"(KeywordLocation "LOCATION")
(Eof "")"#
  );
}
