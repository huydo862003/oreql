use super::*;

#[test]
fn tsql__tokenizer__keywords__control_flow__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "TRY CATCH THROW RAISERROR WAITFOR PRINT RETURN",
    r#"(KeywordTry "TRY")
(Whitespace " ")
(KeywordCatch "CATCH")
(Whitespace " ")
(KeywordThrow "THROW")
(Whitespace " ")
(KeywordRaiserror "RAISERROR")
(Whitespace " ")
(KeywordWaitfor "WAITFOR")
(Whitespace " ")
(KeywordPrint "PRINT")
(Whitespace " ")
(KeywordReturn "RETURN")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__admin__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "DBCC BACKUP RESTORE BULK CHECKPOINT RECONFIGURE",
    r#"(KeywordDbcc "DBCC")
(Whitespace " ")
(KeywordBackup "BACKUP")
(Whitespace " ")
(KeywordRestore "RESTORE")
(Whitespace " ")
(KeywordBulk "BULK")
(Whitespace " ")
(KeywordCheckpoint "CHECKPOINT")
(Whitespace " ")
(KeywordReconfigure "RECONFIGURE")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__data_types__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "DATETIME2 SMALLDATETIME DATETIMEOFFSET SMALLMONEY UNIQUEIDENTIFIER HIERARCHYID NTEXT",
    r#"(KeywordDatetime2 "DATETIME2")
(Whitespace " ")
(KeywordSmalldatetime "SMALLDATETIME")
(Whitespace " ")
(KeywordDatetimeoffset "DATETIMEOFFSET")
(Whitespace " ")
(KeywordSmallmoney "SMALLMONEY")
(Whitespace " ")
(KeywordUniqueidentifier "UNIQUEIDENTIFIER")
(Whitespace " ")
(KeywordHierarchyid "HIERARCHYID")
(Whitespace " ")
(KeywordNtext "NTEXT")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__service_broker__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "SEND RECEIVE DIALOG CONVERSATION BROKER CONTRACT QUEUE ROUTE SERVICE",
    r#"(KeywordSend "SEND")
(Whitespace " ")
(KeywordReceive "RECEIVE")
(Whitespace " ")
(KeywordDialog "DIALOG")
(Whitespace " ")
(KeywordConversation "CONVERSATION")
(Whitespace " ")
(KeywordBroker "BROKER")
(Whitespace " ")
(KeywordContract "CONTRACT")
(Whitespace " ")
(KeywordQueue "QUEUE")
(Whitespace " ")
(KeywordRoute "ROUTE")
(Whitespace " ")
(KeywordService "SERVICE")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__security__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "LOGIN ROLE MASTER ASSEMBLY CERTIFICATE CREDENTIAL AUTHORIZATION DENY",
    r#"(KeywordLogin "LOGIN")
(Whitespace " ")
(KeywordRole "ROLE")
(Whitespace " ")
(KeywordMaster "MASTER")
(Whitespace " ")
(KeywordAssembly "ASSEMBLY")
(Whitespace " ")
(KeywordCertificate "CERTIFICATE")
(Whitespace " ")
(KeywordCredential "CREDENTIAL")
(Whitespace " ")
(KeywordAuthorization "AUTHORIZATION")
(Whitespace " ")
(KeywordDeny "DENY")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__index_table__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "CLUSTERED NONCLUSTERED COLUMNSTORE REBUILD PERSISTED ROWGUIDCOL FILESTREAM SPARSE MASKED",
    r#"(KeywordClustered "CLUSTERED")
(Whitespace " ")
(KeywordNonclustered "NONCLUSTERED")
(Whitespace " ")
(KeywordColumnstore "COLUMNSTORE")
(Whitespace " ")
(KeywordRebuild "REBUILD")
(Whitespace " ")
(KeywordPersisted "PERSISTED")
(Whitespace " ")
(KeywordRowguidcol "ROWGUIDCOL")
(Whitespace " ")
(KeywordFilestream "FILESTREAM")
(Whitespace " ")
(KeywordSparse "SPARSE")
(Whitespace " ")
(KeywordMasked "MASKED")
(Eof "")"#
  );
}

#[test]
fn tsql__tokenizer__keywords__exec__should_tokenize() {
  assert_token_stream!(
    TsqlDialect,
    "EXEC OPENROWSET PREDICT",
    r#"(KeywordExec "EXEC")
(Whitespace " ")
(KeywordOpenrowset "OPENROWSET")
(Whitespace " ")
(KeywordPredict "PREDICT")
(Eof "")"#
  );
}

/// T-SQL has OUTPUT clause (not RETURNING like Postgres/MySQL)
/// RETURNING tokenizes as KeywordReturning (via base dialect) but is not
/// a valid clause in T-SQL DML statements - T-SQL uses OUTPUT ... INTO instead
#[test]
fn tsql__tokenizer__keywords__returning__should_tokenize_as_keyword() {
  assert_token_stream!(
    TsqlDialect,
    "RETURNING",
    r#"(KeywordReturning "RETURNING")
(Eof "")"#
  );
}

/// T-SQL supports OUTPUT clause as the equivalent of RETURNING
#[test]
fn tsql__tokenizer__keywords__output__should_tokenize_as_keyword() {
  assert_token_stream!(
    TsqlDialect,
    "OUTPUT",
    r#"(KeywordOutput "OUTPUT")
(Eof "")"#
  );
}
