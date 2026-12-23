use super::*;

#[test]
fn redshift__create_library__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE LIBRARY my_lib LANGUAGE plpythonu FROM 's3://bucket/my_lib.zip' CREDENTIALS 'aws_iam_role=arn:aws:iam::123:role/myrole' REGION 'us-east-1'",
    r#"(CreateLibraryStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordLibrary "LIBRARY")
  (Whitespace " ")
  (Identifier "my_lib")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpythonu")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/my_lib.zip'")
  (Whitespace " ")
  (Identifier "CREDENTIALS")
  (Whitespace " ")
  (String "'aws_iam_role=arn:aws:iam::123:role/myrole'")
  (Whitespace " ")
  (Identifier "REGION")
  (Whitespace " ")
  (String "'us-east-1'"))"#
  );
}

#[test]
fn redshift__create_library__if_not_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE LIBRARY IF NOT EXISTS my_lib LANGUAGE plpythonu FROM 's3://bucket/my_lib.zip' IAM_ROLE 'arn'",
    r#"(CreateLibraryStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordLibrary "LIBRARY")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (Whitespace " ")
  (Identifier "my_lib")
  (Whitespace " ")
  (KeywordLanguage "LANGUAGE")
  (Whitespace " ")
  (Identifier "plpythonu")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'s3://bucket/my_lib.zip'")
  (Whitespace " ")
  (Identifier "IAM_ROLE")
  (Whitespace " ")
  (String "'arn'"))"#
  );
}
