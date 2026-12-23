use super::*;

#[test]
fn redshift__analyze__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__analyze__bare__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE"))"#
  );
}

#[test]
fn redshift__analyze__compression__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE COMPRESSION t",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordCompression "COMPRESSION")
  (Whitespace " ")
  (Identifier "t"))"#
  );
}

#[test]
fn redshift__analyze__predicate_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t PREDICATE COLUMNS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordPredicate "PREDICATE")
  (Whitespace " ")
  (KeywordColumns "COLUMNS"))"#
  );
}

#[test]
fn redshift__analyze__all_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t ALL COLUMNS",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordColumns "COLUMNS"))"#
  );
}

#[test]
fn redshift__analyze__specific_column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t (id, name)",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__analyze__multiple_columns__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE t (col1, col2, col3)",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "col1")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col2")
  (Comma ",")
  (Whitespace " ")
  (Identifier "col3")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__analyze__compression_specific_column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ANALYZE COMPRESSION t (id, name)",
    r#"(AnalyzeStatement
  (KeywordAnalyze "ANALYZE")
  (Whitespace " ")
  (KeywordCompression "COMPRESSION")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Comma ",")
  (Whitespace " ")
  (Identifier "name")
  (RParen ")"))"#
  );
}
