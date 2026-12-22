use crate::{OreqlSyntaxNode, OreqlSyntaxTree};

/// Trait for typed AST node wrappers
pub trait AstNode<'a>: Sized + Copy {
  /// Try to cast a syntax node to this typed node
  fn cast(node: OreqlSyntaxNode<'a>) -> Option<Self>;

  /// Underlying syntax node
  fn syntax(&self) -> OreqlSyntaxNode<'a>;

  /// The syntax tree this node belongs to
  #[inline]
  fn tree(&self) -> &'a OreqlSyntaxTree {
    self.syntax().tree
  }
}

// WARNING: variant fields are order-sensitive
oreql_macros::define_syntax_variant! {
#[derive(Debug, PartialOrd, Ord, Hash, enumset::EnumSetType)]
#[repr(u16)]
pub enum OreqlSyntaxKind {
group TokenGroup {
  // Whitespace, newlines, comments
  // ' ', '\t'
  #[group(TriviaGroup)]
  Whitespace,
  // '\n', '\r\n'
  #[group(TriviaGroup, MaybeStatementDelimiterGroup)]
  Newline,
  // -- line comment
  #[group(TriviaGroup)]
  LineComment,
  // /* block comment */
  #[group(TriviaGroup)]
  BlockComment,
  // DELIMITER //, SET SQLTERMINATOR !, --#SET TERMINATOR @
  #[group(TriviaGroup)]
  DelimiterLine,

  // Delimiters and separators
  group PunctuationGroup {
    // (
    LParen,
    // )
    RParen,
    // [
    LBracket,
    // ]
    RBracket,
    // {
    LBrace,
    // }
    RBrace,
    // ,
    Comma,
    // .
    Dot,
    // ;
    #[group(MaybeStatementDelimiterGroup)]
    Semicolon,
    // Dynamic statement delimiter (e.g. `//` after `DELIMITER //`)
    #[group(MaybeStatementDelimiterGroup)]
    CustomStatementDelimiter,
    // Batch delimiter (e.g. `GO` in T-SQL)
    #[group(MaybeStatementDelimiterGroup)]
    CustomBatchDelimiter,
    // :
    Colon,
    // ::
    DColon,
    // ?
    Question,
  }

  // Arithmetic, comparison, logical, bitwise operators
  group SingleOperatorGroup {
    // +
    Plus,
    // -
    Minus,
    // *
    Star,
    // /
    Slash,
    // \
    Backslash,
    // %
    Percent,
    // **
    DStar,
    // //
    DSlash,
    // =
    #[group(ComparatorSingleOperatorGroup)]
    Eq,
    // != or <>
    #[group(ComparatorSingleOperatorGroup)]
    Neq,
    // <
    #[group(ComparatorSingleOperatorGroup)]
    Lt,
    // <=
    #[group(ComparatorSingleOperatorGroup)]
    Lte,
    // >
    #[group(ComparatorSingleOperatorGroup)]
    Gt,
    // >=
    #[group(ComparatorSingleOperatorGroup)]
    Gte,
    // <=>
    #[group(ComparatorSingleOperatorGroup)]
    NullSafeEq,
    // :=
    ColonEq,
    // &
    Amp,
    // &&
    DAmp,
    // |
    Pipe,
    // ||
    DPipe,
    // |>
    PipeGt,
    // ^
    Caret,
    // ~
    Tilde,
    // ->
    Arrow,
    // ->>
    DArrow,
    // =>
    FatArrow,
    // #>
    HashArrow,
    // #>>
    DHashArrow,
    // <->
    LRArrow,
    // @
    At,
    // @@
    DAt,
    // #
    Hash,
    // $
    Dollar,
    // !
    Exclamation,
    // &<
    AmpLt,
    // &>
    AmpGt,
    // ??
    DQuestion,
    // ?::
    QuestionDColon,
    // ?&
    QuestionAmp,
    // ?|
    QuestionPipe,
    // ~*
    TildeStar,
    // |/
    PipeSlash,
    // ||/
    DPipeSlash,
    // ^@
    CaretAt,
    // .:
    DotColon,
    // .^
    DotCaret,
    // ::$
    DColonDollar,
    // ::%
    DColonPercent,
    // ::?
    DColonQuestion,
    // :>
    ColonGt,
    // !:>
    ExclamationColonGt,
    // #-
    HashDash,
    // -|-
    Adjacent,
    // @>
    AtGt,
    // <@
    LtAt,
    // !~
    ExclamationTilde,
    // !~*
    ExclamationTildeStar,
    // <<
    DLt,
    // >>
    DGt,
  }

  // Literal value tokens
  group LiteralGroup {
    // 42, 3.14, 1e10
    Number,
    // 'hello', "world"
    String,
    // b'0101'
    BitString,
    // x'FF'
    HexString,
    // b'bytes'
    ByteString,
    // N'unicode'
    NationalString,
    // r'raw\nstring'
    RawString,
    // $$heredoc$$
    HeredocString,
    // U&'unicode'
    UnicodeString,
  }

  // Names and references
  group IdentifierGroup {
    // my_table, "quoted_name", `backtick`
    #[group(CanBeIdentifierGroup, GeneratedEventBoundaryKeywordGroup, NameReferenceGroup)]
    Identifier,
    // @param
    Parameter,
    // @@global_var
    SessionParameter,
    // _utf8, _latin1 (charset introducer, dialect-specific)
    Introducer,
    // unresolved name
    #[group(CanBeIdentifierGroup)]
    Variable,
  }

  // SQL type name keywords
  group TypeKeywordGroup, CanBeIdentifierGroup {
    // BIT
    KeywordBit,
    // BOOLEAN, BOOL
    KeywordBoolean,
    // TINYINT, INT1
    KeywordTinyint,
    // SMALLINT, INT2
    KeywordSmallint,
    // MEDIUMINT
    KeywordMediumint,
    // INT, INTEGER
    KeywordInt,
    // BIGINT, INT8
    KeywordBigint,
    // INT128
    KeywordInt128,
    // INT256
    KeywordInt256,
    // UINT
    KeywordUint,
    // UINT128
    KeywordUint128,
    // UINT256
    KeywordUint256,
    // FLOAT, REAL
    KeywordFloat,
    // DOUBLE, DOUBLE PRECISION
    KeywordDouble,
    // DECIMAL, NUMERIC, NUMBER
    KeywordDecimal,
    // BIGDECIMAL, BIGNUMERIC
    KeywordBigdecimal,
    // CHAR, CHARACTER
    KeywordChar,
    // NCHAR
    KeywordNchar,
    // VARCHAR
    KeywordVarchar,
    // NVARCHAR
    KeywordNvarchar,
    // TEXT, STRING, CLOB
    KeywordText,
    // BINARY
    KeywordBinary,
    // VARBINARY, BYTEA, BLOB
    KeywordVarbinary,
    // JSON
    #[group(CanBeIdentifierGroup)]
    KeywordJson,
    // JSONB
    KeywordJsonb,
    // DATE
    #[group(CanBeIdentifierGroup)]
    KeywordDate,
    // TIME
    KeywordTime,
    // TIMETZ
    KeywordTimetz,
    // TIMESTAMP
    KeywordTimestamp,
    // TIMESTAMPTZ
    KeywordTimestamptz,
    // TIMESTAMPLTZ
    KeywordTimestampltz,
    // TIMESTAMPNTZ
    KeywordTimestampntz,
    // DATETIME
    KeywordDatetime,
    // INTERVAL
    KeywordInterval,
    // UUID
    KeywordUuid,
    // XML
    #[group(IndexTypeModifierKeywordGroup)]
    KeywordXml,
    // SERIAL
    KeywordSerial,
    // BIGSERIAL
    KeywordBigserial,
    // MONEY
    KeywordMoney,
    // GEOMETRY
    KeywordGeometry,
    // GEOGRAPHY
    KeywordGeography,
    // HSTORE
    KeywordHstore,
    // INET
    KeywordInet,
    // DYNAMIC
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordDynamic,
    // ENUM
    #[group(CanBeIdentifierGroup)]
    KeywordEnum,
    // ENUM8
    KeywordEnum8,
    // ENUM16
    KeywordEnum16,
    // AggregateFunction
    KeywordAggregateFunction,
    // SimpleAggregateFunction
    KeywordSimpleAggregateFunction,
    // UTINYINT
    KeywordUtinyint,
    // USMALLINT
    KeywordUsmallint,
    // UBIGINT
    KeywordUbigint,
    // BIGNUM
    KeywordBignum,
    // UMEDIUMINT
    KeywordUmediumint,
    // FIXEDSTRING
    KeywordFixedstring,
    // UDOUBLE
    KeywordUdouble,
    // BPCHAR
    KeywordBpchar,
    // MEDIUMTEXT
    KeywordMediumtext,
    // LONGTEXT
    KeywordLongtext,
    // BLOB
    KeywordBlob,
    // MEDIUMBLOB
    KeywordMediumblob,
    // LONGBLOB
    KeywordLongblob,
    // TINYBLOB
    KeywordTinyblob,
    // TINYTEXT
    KeywordTinytext,
    // TIME_NS
    KeywordTimeNs,
    // TIMESTAMP_S
    KeywordTimestampS,
    // TIMESTAMP_MS
    KeywordTimestampMs,
    // TIMESTAMP_NS
    KeywordTimestampNs,
    // DATETIME2
    KeywordDatetime2,
    // DATETIME64
    KeywordDatetime64,
    // SMALLDATETIME
    KeywordSmalldatetime,
    // DATE32
    KeywordDate32,
    // INT4RANGE
    KeywordInt4range,
    // INT4MULTIRANGE
    KeywordInt4multirange,
    // INT8RANGE
    KeywordInt8range,
    // INT8MULTIRANGE
    KeywordInt8multirange,
    // NUMRANGE
    KeywordNumrange,
    // NUMMULTIRANGE
    KeywordNummultirange,
    // TSRANGE
    KeywordTsrange,
    // TSMULTIRANGE
    KeywordTsmultirange,
    // TSTZRANGE
    KeywordTstzrange,
    // TSTZMULTIRANGE
    KeywordTstzmultirange,
    // DATERANGE
    KeywordDaterange,
    // DATEMULTIRANGE
    KeywordDatemultirange,
    // DECIMAL32
    KeywordDecimal32,
    // DECIMAL64
    KeywordDecimal64,
    // DECIMAL128
    KeywordDecimal128,
    // DECIMAL256
    KeywordDecimal256,
    // DECFLOAT
    KeywordDecfloat,
    // UDECIMAL
    KeywordUdecimal,
    // GEOGRAPHYPOINT
    KeywordGeographypoint,
    // POINT
    KeywordPoint,
    // RING
    KeywordRing,
    // LINESTRING
    KeywordLinestring,
    // MULTILINESTRING
    KeywordMultilinestring,
    // POLYGON
    KeywordPolygon,
    // MULTIPOLYGON
    KeywordMultipolygon,
    // HLLSKETCH
    KeywordHllsketch,
    // PSEUDO_TYPE
    KeywordPseudoType,
    // SMALLSERIAL
    KeywordSmallserial,
    // YEAR
    KeywordYear,
    // USERDEFINED
    KeywordUserdefined,
    // SMALLMONEY
    KeywordSmallmoney,
    // ROWVERSION
    KeywordRowversion,
    // IMAGE
    KeywordImage,
    // OBJECT_IDENTIFIER
    KeywordObjectIdentifier,
    // IPADDRESS
    KeywordIpaddress,
    // IPPREFIX
    KeywordIpprefix,
    // IPV4
    KeywordIpv4,
    // IPV6
    KeywordIpv6,
    // NOTHING
    #[group(CanBeIdentifierGroup, MergeActionKeywordGroup, OnConflictActionKeywordGroup)]
    KeywordNothing,
    // NAME
    KeywordName,
    // TDIGEST
    KeywordTdigest,
    // LIST
    KeywordList,
    // LOWCARDINALITY
    KeywordLowcardinality,
    // NESTED
    #[group(CanBeIdentifierGroup)]
    KeywordNested,
    // VARIANT
    KeywordVariant,
    // OBJECT
    KeywordObject,
    // ARRAY
    KeywordArray,
    // MAP
    KeywordMap,
    // STRUCT
    KeywordStruct,
    // NULLABLE
    #[group(CanBeIdentifierGroup)]
    KeywordNullable,
    // VECTOR
    KeywordVector,
    // SUPER
    KeywordSuper,
    // VOID
    KeywordVoid,
    // UNKNOWN
    #[group(CanBeIdentifierGroup)]
    KeywordUnknown,
  }

  // SQL language keywords
  //
  // WARNING: multi-word keywords (e.g. KeywordGroupBy, KeywordOrderBy) have a text span that includes the whitespace between words, so the token may contain trivia (spaces, tabs)
  group KeywordGroup {
    // A
    #[group(CanBeIdentifierGroup)]
    KeywordA,
    // ABORT
    #[group(CanBeIdentifierGroup, InsertOrConflictActionGroup)]
    KeywordAbort,
    // ABSOLUTE
    #[group(CanBeIdentifierGroup)]
    KeywordAbsolute,
    // ACCESS
    #[group(CanBeIdentifierGroup)]
    KeywordAccess,
    // ADD
    #[group(CanBeIdentifierGroup)]
    KeywordAdd,
    // AGAINST
    #[group(CanBeIdentifierGroup)]
    KeywordAgainst,
    // ALL
    #[group(QuantifierKeywordGroup, SetQuantifierKeywordGroup, CanBeIdentifierGroup, TableCopyTargetKeywordGroup, PrivilegeKeywordGroup)]
    KeywordAll,
    // ALTER
    #[group(DdlKeywordGroup, CreateAlternativeActionModifierGroup)]
    KeywordAlter,
    // AND
    KeywordAnd,
    // ALWAYS
    #[group(CanBeIdentifierGroup, GeneratedModeKeywordGroup)]
    KeywordAlways,
    // AFTER
    #[group(CanBeIdentifierGroup, TriggerTimingKeywordGroup)]
    KeywordAfter,
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordAnti,
    // ANY
    #[group(QuantifierKeywordGroup)]
    KeywordAny,
    // APPLY
    #[group(CanBeIdentifierGroup)]
    KeywordApply,
    // AS
    KeywordAs,
    // AT TIME ZONE
    #[group(SingleOperatorGroup)]
    KeywordAtTimeZone,
    // ASC
    #[group(OrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordAsc,
    // ASOF
    #[group(CanBeIdentifierGroup, JoinMethodGroup)]
    KeywordAsof,
    // AUTO_INCREMENT
    #[group(CanBeIdentifierGroup)]
    KeywordAutoIncrement,
    // AUTHORIZATION
    #[group(CanBeIdentifierGroup)]
    KeywordAuthorization,
    // BACKWARD
    #[group(CanBeIdentifierGroup)]
    KeywordBackward,
    // BEGIN
    #[group(TclKeywordGroup, CanBeIdentifierGroup)]
    KeywordBegin,
    // BETWEEN
    KeywordBernoulli,
    KeywordBetween,
    // BOTH
    #[group(TrimPositionKeywordGroup)]
    KeywordBoth,
    // BY
    #[group(CanBeIdentifierGroup)]
    KeywordBy,
    // CACHE
    #[group(BooleanOptionKeywordGroup, CanBeIdentifierGroup)]
    KeywordCache,
    // CASE
    #[group(CanBeIdentifierGroup)]
    KeywordCase,
    // CASCADE
    #[group(ConflictActionKeywordGroup, DropBehaviorKeywordGroup)]
    KeywordCascade,
    // NO ACTION
    #[group(ConflictActionKeywordGroup)]
    KeywordNoAction,
    // RESTRICT
    #[group(ConflictActionKeywordGroup, DropBehaviorKeywordGroup)]
    KeywordRestrict,
    // SET DEFAULT
    #[group(ConflictActionKeywordGroup)]
    KeywordSetDefault,
    // SET NULL
    #[group(ConflictActionKeywordGroup)]
    KeywordSetNull,
    // CAST
    KeywordCast,
    // CHARACTER SET
    KeywordCharacterSet,
    // CHECK
    KeywordCheck,
    // CLUSTER BY
    KeywordClusterBy,
    // COLLECTION
    #[group(CanBeIdentifierGroup)]
    KeywordCollection,
    // COLLATE
    #[group(CanBeIdentifierGroup, SingleOperatorGroup)]
    KeywordCollate,
    // COLUMN
    KeywordColumn,
    // COMMENT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordComment,
    // COMMIT
    #[group(TclKeywordGroup, CanBeIdentifierGroup)]
    KeywordCommit,
    // CONCURRENTLY
    #[group(CanBeIdentifierGroup)]
    KeywordConcurrently,
    // CONFLICT
    #[group(CanBeIdentifierGroup)]
    KeywordConflict,
    // CONNECT
    #[group(CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordConnect,
    // CONNECT BY
    KeywordConnectBy,
    // COMPUTE
    #[group(CanBeIdentifierGroup)]
    KeywordCompute,
    // CONVERT
    #[group(CanBeIdentifierGroup)]
    KeywordConvert,
    // CONSTRAINT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordConstraint,
    // COPY
    #[group(CanBeIdentifierGroup)]
    KeywordCopy,
    // CREATE
    #[group(DdlKeywordGroup, PrivilegeKeywordGroup)]
    KeywordCreate,
    // CROSS
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordCross,
    // CUBE
    #[group(CanBeIdentifierGroup)]
    KeywordCube,
    // CURRENT_DATE
    KeywordCurrentDate,
    // CURRENT_TIME
    KeywordCurrentTime,
    // CURRENT_TIMESTAMP
    KeywordCurrentTimestamp,
    // CURRENT_USER
    KeywordCurrentUser,
    // CURSOR
    #[group(CanBeIdentifierGroup)]
    KeywordCursor,
    // DATA
    KeywordData,
    // DATABASE
    #[group(CanBeIdentifierGroup)]
    KeywordDatabase,
    // DECLARE
    KeywordDeclare,
    // DEEP
    KeywordDeep,
    // DEFAULT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup, PartitionBoundKindKeywordGroup, GeneratedModeKeywordGroup)]
    KeywordDefault,
    // DELETE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup, OnCommitActionKeywordGroup, MergeActionKeywordGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
    KeywordDelete,
    // DESC
    #[group(OrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordDesc,
    // DESCRIBE
    #[group(CanBeIdentifierGroup)]
    KeywordDescribe,
    // DELIMITED
    #[group(CanBeIdentifierGroup)]
    KeywordDelimited,
    // DISTINCT
    #[group(SetQuantifierKeywordGroup)]
    KeywordDistinct,
    // DISTRIBUTED BY
    KeywordDistributedBy,
    // DISTRIBUTE BY
    KeywordDistributeBy,
    // DIRECTORIES
    #[group(CanBeIdentifierGroup)]
    KeywordDirectories,
    // DIV
    #[group(CanBeIdentifierGroup)]
    KeywordDiv,
    // DROP
    #[group(DdlKeywordGroup, OnCommitActionKeywordGroup)]
    KeywordDrop,
    // DUPLICATE KEY
    KeywordDuplicateKey,
    // EACH
    #[group(CanBeIdentifierGroup)]
    KeywordEach,
    // ELSE
    KeywordElse,
    // ENCODING
    #[group(CanBeIdentifierGroup)]
    KeywordEncoding,
    // END
    #[group(CanBeIdentifierGroup, GeneratedEventBoundaryKeywordGroup)]
    KeywordEnd,
    // ENGINE
    #[group(CanBeIdentifierGroup)]
    KeywordEngine,
    // ESCAPE
    #[group(CanBeIdentifierGroup)]
    KeywordEscape,
    // EXCEPT
    KeywordExcept,
    // EXCLUDE
    KeywordExclude,
    // EXCLUSIVE
    #[group(CanBeIdentifierGroup)]
    KeywordExclusive,
    // EXECUTE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordExecute,
    // EXEC
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordExec,
    // SYSTEM_TIME
    #[group(CanBeIdentifierGroup)]
    KeywordSystemTime,
    // CHANGETABLE
    #[group(CanBeIdentifierGroup)]
    KeywordChangetable,
    // OPENROWSET
    #[group(CanBeIdentifierGroup)]
    KeywordOpenrowset,
    // PREDICT
    #[group(CanBeIdentifierGroup)]
    KeywordPredict,
    // GO
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordGo,
    // TRY
    #[group(CanBeIdentifierGroup)]
    KeywordTry,
    // CATCH
    #[group(CanBeIdentifierGroup)]
    KeywordCatch,
    // THROW
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordThrow,
    // RAISERROR
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordRaiserror,
    // WAITFOR
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordWaitfor,
    // PRINT
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordPrint,
    // DBCC
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordDbcc,
    // RECONFIGURE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordReconfigure,
    // BACKUP
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordBackup,
    // RESTORE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordRestore,
    // BULK
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordBulk,
    // CHECKPOINT
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordCheckpoint,
    // SAVE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordSample,
    KeywordSave,
    // RECEIVE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordReceive,
    // SEND
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordSend,
    // DIALOG
    #[group(CanBeIdentifierGroup)]
    KeywordDialog,
    // CONVERSATION
    #[group(CanBeIdentifierGroup)]
    KeywordConversation,
    // DATEFIRST
    #[group(CanBeIdentifierGroup)]
    KeywordDatefirst,
    // LOCK_TIMEOUT
    #[group(CanBeIdentifierGroup)]
    KeywordLockTimeout,
    // NOCOUNT
    #[group(CanBeIdentifierGroup)]
    KeywordNocount,
    // ANSI_NULLS
    #[group(CanBeIdentifierGroup)]
    KeywordAnsiNulls,
    // XACT_ABORT
    #[group(CanBeIdentifierGroup)]
    KeywordXactAbort,
    // QUOTED_IDENTIFIER
    #[group(CanBeIdentifierGroup)]
    KeywordQuotedIdentifier,
    // IDENTITY_INSERT
    #[group(CanBeIdentifierGroup)]
    KeywordIdentityInsert,
    // ASSEMBLY
    #[group(CanBeIdentifierGroup)]
    KeywordAssembly,
    // AGGREGATE
    #[group(CanBeIdentifierGroup)]
    KeywordAggregate,
    // AVAILABILITY
    #[group(CanBeIdentifierGroup)]
    KeywordAvailability,
    // ENDPOINT
    #[group(CanBeIdentifierGroup)]
    KeywordEndpoint,
    // RESOURCE
    #[group(CanBeIdentifierGroup)]
    KeywordResource,
    // WORKLOAD
    #[group(CanBeIdentifierGroup)]
    KeywordWorkload,
    // APPLICATION
    #[group(CanBeIdentifierGroup)]
    KeywordApplication,
    // CERTIFICATE
    #[group(CanBeIdentifierGroup)]
    KeywordCertificate,
    // ASYMMETRIC
    #[group(CanBeIdentifierGroup)]
    KeywordAsymmetric,
    // CRYPTOGRAPHIC
    #[group(CanBeIdentifierGroup)]
    KeywordCryptographic,
    // CREDENTIAL
    #[group(CanBeIdentifierGroup)]
    KeywordCredential,
    // LOGIN
    #[group(CanBeIdentifierGroup)]
    KeywordLogin,
    // MASTER
    #[group(CanBeIdentifierGroup)]
    KeywordMaster,
    // ROLE
    #[group(CanBeIdentifierGroup)]
    KeywordRole,
    // SERVER
    #[group(CanBeIdentifierGroup)]
    KeywordServer,
    // BROKER
    #[group(CanBeIdentifierGroup)]
    KeywordBroker,
    // CONTRACT
    #[group(CanBeIdentifierGroup)]
    KeywordContract,
    // MESSAGE
    #[group(CanBeIdentifierGroup)]
    KeywordMessage,
    // QUEUE
    #[group(CanBeIdentifierGroup)]
    KeywordQueue,
    // ROUTE
    #[group(CanBeIdentifierGroup)]
    KeywordRoute,
    // SERVICE
    #[group(CanBeIdentifierGroup)]
    KeywordService,
    // SCOPED
    #[group(CanBeIdentifierGroup)]
    KeywordScoped,
    // AUDIT
    #[group(CanBeIdentifierGroup)]
    KeywordAudit,
    // OPEN
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordOpen,
    // DENY
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordDeny,
    // PERIOD
    #[group(CanBeIdentifierGroup)]
    KeywordPeriod,
    // REPLICATION
    #[group(CanBeIdentifierGroup)]
    KeywordReplication,
    // NOCHECK
    #[group(CanBeIdentifierGroup)]
    KeywordNocheck,
    // SWITCH
    #[group(CanBeIdentifierGroup)]
    KeywordSwitch,
    // REBUILD
    #[group(CanBeIdentifierGroup)]
    KeywordRebuild,
    // PERSISTED
    #[group(CanBeIdentifierGroup)]
    KeywordPersisted,
    // ROWGUIDCOL
    #[group(CanBeIdentifierGroup)]
    KeywordRowguidcol,
    // FILESTREAM
    #[group(CanBeIdentifierGroup)]
    KeywordFilestream,
    // SPARSE
    #[group(CanBeIdentifierGroup)]
    KeywordSparse,
    // MASKED
    #[group(CanBeIdentifierGroup)]
    KeywordMasked,
    // TEXTIMAGE_ON
    #[group(CanBeIdentifierGroup)]
    KeywordTextimageOn,
    // COLUMNSTORE
    #[group(CanBeIdentifierGroup)]
    KeywordColumnstore,
    // TRANSFER
    #[group(CanBeIdentifierGroup)]
    KeywordTransfer,
    // RESTART
    #[group(CanBeIdentifierGroup)]
    KeywordRestart,
    // RETURN
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordReturn,
    // EXISTS
    KeywordExists,
    // EXTRACT
    #[group(CanBeIdentifierGroup)]
    KeywordExtract,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordExternal,
    // EXTENDED
    #[group(CanBeIdentifierGroup)]
    KeywordExtended,
    // EXPLAIN
    KeywordExplain,
    // FAIL
    #[group(CanBeIdentifierGroup, InsertOrConflictActionGroup)]
    KeywordFail,
    // FALSE
    #[group(CanBeIdentifierGroup)]
    KeywordFalse,
    // FETCH
    #[group(CommandKeywordGroup)]
    KeywordFetch,
    // FILE
    #[group(CanBeIdentifierGroup)]
    KeywordFile,
    // FILTER
    #[group(CanBeIdentifierGroup)]
    KeywordFilter,
    // FIRST
    #[group(NullsOrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordFirst,
    // (+)
    OuterJoinPlus,
    // FLASHBACK
    #[group(CanBeIdentifierGroup)]
    KeywordFlashback,
    // PACKAGE
    #[group(CanBeIdentifierGroup)]
    KeywordPackage,
    // ENABLE
    #[group(CanBeIdentifierGroup)]
    KeywordEnable,
    // DISABLE
    #[group(CanBeIdentifierGroup)]
    KeywordDisable,
    // CONSTRAINTS
    #[group(CanBeIdentifierGroup)]
    KeywordConstraints,
    // PURGE
    #[group(CanBeIdentifierGroup)]
    KeywordPurge,
    // NOCACHE
    #[group(CanBeIdentifierGroup)]
    KeywordNocache,
    // NOCYCLE
    #[group(CanBeIdentifierGroup)]
    KeywordNocycle,
    // CONNECT_BY_ROOT
    #[group(CanBeIdentifierGroup)]
    KeywordConnectByRoot,
    // JSON_TABLE
    #[group(CanBeIdentifierGroup)]
    KeywordJsonTable,
    // FOR
    KeywordFor,
    // FORWARD
    #[group(CanBeIdentifierGroup)]
    KeywordForward,
    // FORCE
    #[group(BooleanOptionKeywordGroup, ForceKeywordGroup)]
    KeywordForce,
    // FOREIGN KEY
    KeywordForeignKey,
    // FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordFormat,
    // FORMATTED
    #[group(CanBeIdentifierGroup)]
    KeywordFormatted,
    // FROM
    #[group(DmlKeywordGroup, PartitionBoundKindKeywordGroup)]
    KeywordFrom,
    // FULL
    #[group(CanBeIdentifierGroup, JoinSideGroup)]
    KeywordFull,
    // FUNCTION
    KeywordFunction,
    // GLOB
    KeywordGlob,
    // GLOBAL
    #[group(TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup, CanBeIdentifierGroup)]
    KeywordGlobal,
    // GRANT
    #[group(DclKeywordGroup)]
    KeywordGrant,
    // GENERATED
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordGenerated,
    // STORED
    #[group(GeneratedStorageKeywordGroup, CanBeIdentifierGroup)]
    KeywordStored,
    // VIRTUAL
    #[group(GeneratedStorageKeywordGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup, CanBeIdentifierGroup)]
    KeywordVirtual,
    // GROUP BY
    KeywordGroupBy,
    // GROUPS
    #[group(CanBeIdentifierGroup)]
    KeywordGroups,
    // GROUPING SETS
    KeywordGroupingSets,
    // HAVING
    KeywordHaving,
    // IDENTITY
    #[group(TableCopyTargetKeywordGroup)]
    KeywordIdentity,
    // IF
    KeywordIf,
    // IGNORE
    #[group(InsertOrConflictActionGroup)]
    KeywordIgnore,
    // ILIKE
    KeywordIlike,
    // IN
    #[group(PartitionBoundKindKeywordGroup)]
    KeywordIn,
    // INDEX
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordIndex,
    // INDEXED BY
    KeywordIndexedBy,
    // INNER
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordInner,
    // INSERT
    #[group(DmlKeywordGroup, MergeActionKeywordGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
    KeywordInsert,
    // INTERSECT
    KeywordIntersect,
    // INSTEAD
    #[group(CanBeIdentifierGroup, TriggerTimingKeywordGroup)]
    KeywordInstead,
    // INTO
    KeywordInto,
    // INPATH
    #[group(CanBeIdentifierGroup)]
    KeywordInpath,
    KeywordInstall,
    // INPUTFORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordInputformat,
    // INVISIBLE
    #[group(VisibilityKeywordGroup, CanBeIdentifierGroup)]
    KeywordInvisible,
    // IS
    KeywordIs,
    // ITEMS
    #[group(CanBeIdentifierGroup)]
    KeywordItems,
    // JOIN
    KeywordJoin,
    // KEEP
    #[group(CanBeIdentifierGroup)]
    KeywordKeep,
    // LAST
    #[group(NullsOrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordLast,
    // KEY
    #[group(CanBeIdentifierGroup)]
    KeywordKey,
    // KEYS
    #[group(CanBeIdentifierGroup)]
    KeywordKeys,
    // KILL
    #[group(CanBeIdentifierGroup)]
    KeywordKill,
    // LANGUAGE
    KeywordLanguage,
    // LATERAL
    KeywordLateral,
    // LATERAL VIEW
    KeywordLateralView,
    // LEADING
    #[group(TrimPositionKeywordGroup)]
    KeywordLeading,
    // LEFT
    #[group(CanBeIdentifierGroup, JoinSideGroup)]
    KeywordLeft,
    // LIKE
    KeywordLike,
    // LIMIT
    #[group(CanBeIdentifierGroup)]
    KeywordLimit,
    // LOAD
    #[group(CanBeIdentifierGroup)]
    KeywordLoad,
    // LOCAL
    #[group(TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup, CanBeIdentifierGroup)]
    KeywordLocal,
    // LISTEN
    #[group(CanBeIdentifierGroup)]
    KeywordListen,
    // LOCATION
    #[group(CanBeIdentifierGroup)]
    KeywordLocation,
    // LOCK
    #[group(CanBeIdentifierGroup)]
    KeywordLock,
    // MATCH
    #[group(CanBeIdentifierGroup)]
    KeywordMacro,
    KeywordMatch,
    // MATCHED
    KeywordMatched,
    // MATERIALIZED
    KeywordMaterialized,
    // MERGE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup)]
    KeywordMerge,
    // MODE
    #[group(CanBeIdentifierGroup)]
    KeywordMode,
    // MOD
    KeywordMod,
    // MSCK
    #[group(CanBeIdentifierGroup)]
    KeywordMsck,
    // NAMES
    #[group(CanBeIdentifierGroup)]
    KeywordNames,
    // NATURAL
    #[group(CanBeIdentifierGroup, JoinMethodGroup)]
    KeywordNatural,
    // NEXT
    #[group(CanBeIdentifierGroup)]
    KeywordNext,
    // NOTIFY
    #[group(CanBeIdentifierGroup)]
    KeywordNotify,
    // NO
    #[group(CanBeIdentifierGroup)]
    KeywordNo,
    #[group(BooleanOptionKeywordGroup, ForceKeywordGroup)]
    KeywordNoForce,
    // NOT
    KeywordNot,
    // NOWAIT
    #[group(CanBeIdentifierGroup)]
    KeywordNowait,
    // NOTNULL
    KeywordNotnull,
    // NULL
    KeywordNull,
    // NULLS
    #[group(CanBeIdentifierGroup)]
    KeywordNulls,
    // OF
    #[group(CanBeIdentifierGroup)]
    KeywordOf,
    // OFFSET
    #[group(CanBeIdentifierGroup)]
    KeywordOffset,
    // ON
    #[group(CanBeIdentifierGroup)]
    KeywordOn,
    // ONLY
    #[group(CanBeIdentifierGroup)]
    KeywordOnly,
    // OPERATOR
    #[group(CanBeIdentifierGroup)]
    KeywordOperator,
    // OPTION
    #[group(CanBeIdentifierGroup)]
    KeywordOption,
    // OR
    KeywordOr,
    // ORDER BY
    KeywordOrderBy,
    // ORDINALITY
    #[group(CanBeIdentifierGroup)]
    KeywordOrdinality,
    // OTHERS
    #[group(CanBeIdentifierGroup)]
    KeywordOthers,
    // OUT
    KeywordOut,
    // OUTER
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordOuter,
    // OVER
    #[group(CanBeIdentifierGroup)]
    KeywordOver,
    // OVERLAPS
    #[group(CanBeIdentifierGroup)]
    KeywordOverlaps,
    // OVERLAY
    #[group(CanBeIdentifierGroup)]
    KeywordOverlay,
    // OVERWRITE
    #[group(CanBeIdentifierGroup)]
    KeywordOverwrite,
    // OUTPUTFORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordOutputformat,
    // PARTITION
    #[group(CanBeIdentifierGroup)]
    KeywordPartition,
    // PARTITION BY
    KeywordPartitionBy,
    // PERCENT
    #[group(CanBeIdentifierGroup, TableSampleUnitKeywordGroup)]
    KeywordPercent,
    // PIVOT
    #[group(CanBeIdentifierGroup)]
    KeywordPivot,
    // PLACING
    #[group(CanBeIdentifierGroup)]
    KeywordPlacing,
    // PLAN
    #[group(CanBeIdentifierGroup)]
    KeywordPlan,
    // POSITION
    #[group(CanBeIdentifierGroup)]
    KeywordPosition,
    // PRAGMA
    #[group(CanBeIdentifierGroup)]
    KeywordPragma,
    // PRIMARY KEY
    KeywordPrimaryKey,
    // PRIOR
    #[group(CanBeIdentifierGroup)]
    KeywordPrior,
    // PROCEDURE
    #[group(CanBeIdentifierGroup)]
    KeywordProcedure,
    // PROGRAM
    #[group(CanBeIdentifierGroup)]
    KeywordProgram,
    // QUALIFY
    KeywordQualify,
    // QUERY
    #[group(CanBeIdentifierGroup)]
    KeywordQuery,
    // RANGE
    #[group(CanBeIdentifierGroup)]
    KeywordRange,
    // RECURSIVE
    #[group(CanBeIdentifierGroup)]
    KeywordRecursive,
    // REFERENCES
    #[group(CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordReferences,
    // REINDEX
    #[group(CanBeIdentifierGroup)]
    KeywordReindex,
    // RELATIVE
    #[group(CanBeIdentifierGroup)]
    KeywordRelative,
    // REPAIR
    #[group(CanBeIdentifierGroup)]
    KeywordRepair,
    // RENAME
    #[group(DdlKeywordGroup, CanBeIdentifierGroup)]
    KeywordRename,
    KeywordReset,
    KeywordReservoir,
    // REPLACE
    #[group(CreateAlternativeActionModifierGroup, CanBeIdentifierGroup, InsertOrConflictActionGroup)]
    KeywordReplace,
    // RESPECT
    #[group(CanBeIdentifierGroup)]
    KeywordRespect,
    // RETURNING
    KeywordReturning,
    // RETURNS
    #[group(CanBeIdentifierGroup)]
    KeywordReturns,
    // REVOKE
    #[group(DclKeywordGroup)]
    KeywordRevoke,
    // RIGHT
    #[group(CanBeIdentifierGroup, JoinSideGroup)]
    KeywordRight,
    // RLIKE
    KeywordRlike,
    // ROLLBACK
    #[group(TclKeywordGroup, InsertOrConflictActionGroup)]
    KeywordRollback,
    // ROLLUP
    #[group(CanBeIdentifierGroup)]
    KeywordRollup,
    // ROW
    #[group(CanBeIdentifierGroup, TableSampleUnitKeywordGroup, TriggerForEachKeywordGroup)]
    KeywordRow,
    // ROWS
    #[group(CanBeIdentifierGroup, TableSampleUnitKeywordGroup)]
    KeywordRows,
    // ROW_FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordRowFormat,
    // SCHEMA
    #[group(CanBeIdentifierGroup)]
    KeywordSchema,
    // SELECT
    #[group(DmlKeywordGroup, PrivilegeKeywordGroup)]
    KeywordSelect,
    // SEMI
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordSemi,
    KeywordSimilar,
    // SEPARATOR
    #[group(CanBeIdentifierGroup)]
    KeywordSeparator,
    // SEQUENCE
    KeywordSequence,
    // SESSION
    #[group(CanBeIdentifierGroup)]
    KeywordSession,
    // SESSION_USER
    KeywordSessionUser,
    // SERDE
    #[group(CanBeIdentifierGroup)]
    KeywordSerde,
    // SERDEPROPERTIES
    #[group(CanBeIdentifierGroup)]
    KeywordSerdeproperties,
    // SKEWED
    #[group(CanBeIdentifierGroup)]
    KeywordSkewed,
    // SET
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TableSetActionModifierKeywordGroup)]
    KeywordSet,
    // MULTISET
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TableSetActionModifierKeywordGroup)]
    KeywordMultiset,
    // PRIVATE
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup)]
    KeywordPrivate,
    // ICEBERG
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordIceberg,
    // STREAMING
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordStreaming,
    // INCLUDING
    #[group(CanBeIdentifierGroup)]
    KeywordIncluding,
    // EXCLUDING
    #[group(CanBeIdentifierGroup)]
    KeywordExcluding,
    // SHOW
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordShow,
    // SIMILAR TO
    KeywordSimilarTo,
    // SQL_CALC_FOUND_ROWS
    #[group(CanBeIdentifierGroup)]
    KeywordSqlCalcFoundRows,
    // CHANGE
    #[group(CanBeIdentifierGroup)]
    KeywordChange,
    // DEFINER
    #[group(CanBeIdentifierGroup)]
    KeywordDefiner,
    // CASCADED
    #[group(CanBeIdentifierGroup)]
    KeywordCascaded,
    // EVERY
    #[group(CanBeIdentifierGroup)]
    KeywordEvery,
    // DAY
    #[group(CanBeIdentifierGroup)]
    KeywordDay,
    // ALGORITHM
    #[group(CanBeIdentifierGroup)]
    KeywordAlgorithm,
    // MEMBER
    #[group(CanBeIdentifierGroup)]
    KeywordMember,
    // LINK
    #[group(CanBeIdentifierGroup)]
    KeywordLink,
    // REVERSE
    #[group(CanBeIdentifierGroup)]
    KeywordReverse,
    // ONLINE
    #[group(CanBeIdentifierGroup)]
    KeywordOnline,
    // PARALLEL
    #[group(CanBeIdentifierGroup)]
    KeywordParallel,
    // SYNONYM
    #[group(CanBeIdentifierGroup)]
    KeywordSynonym,
    // PUBLIC
    #[group(CanBeIdentifierGroup)]
    KeywordPublic,
    // IDENTIFIED
    #[group(CanBeIdentifierGroup)]
    KeywordIdentified,
    // LOG
    #[group(CanBeIdentifierGroup)]
    KeywordLog,
    // MATCH_RECOGNIZE
    #[group(CanBeIdentifierGroup)]
    KeywordMatchRecognize,
    // DENSE_RANK
    #[group(CanBeIdentifierGroup)]
    KeywordDenseRank,
    // VERSIONS
    #[group(CanBeIdentifierGroup)]
    KeywordVersions,
    // COLUMNS
    #[group(CanBeIdentifierGroup)]
    KeywordColumns,
    // PATH
    #[group(CanBeIdentifierGroup)]
    KeywordPath,
    // BODY
    #[group(CanBeIdentifierGroup)]
    KeywordBody,
    // ZONE
    #[group(CanBeIdentifierGroup)]
    KeywordZone,
    // PARSE
    #[group(CanBeIdentifierGroup)]
    KeywordParse,
    // TRY_PARSE
    #[group(CanBeIdentifierGroup)]
    KeywordTryParse,
    // JSON_ARRAY
    #[group(CanBeIdentifierGroup)]
    KeywordJsonArray,
    // JSON_OBJECT
    #[group(CanBeIdentifierGroup)]
    KeywordJsonObject,
    // SOME
    #[group(QuantifierKeywordGroup)]
    KeywordSome,
    // SORT BY
    KeywordSortBy,
    // START
    #[group(CanBeIdentifierGroup, GeneratedEventBoundaryKeywordGroup)]
    KeywordStart,
    // START WITH
    KeywordStartWith,
    // STATEMENT
    #[group(CanBeIdentifierGroup, TriggerForEachKeywordGroup)]
    KeywordStatement,
    // STORED AS
    KeywordStoredAs,
    // STRAIGHT_JOIN
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordStraightJoin,
    // TABLE
    KeywordTable,
    KeywordTablesample,
    // TABLESAMPLE
    KeywordTableSample,
    // TABLESPACE
    #[group(CanBeIdentifierGroup)]
    KeywordTablespace,
    // TBLPROPERTIES
    #[group(CanBeIdentifierGroup)]
    KeywordTblproperties,
    // TEMPORARY, TEMP
    #[group(CanBeIdentifierGroup)]
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordTemp,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup, PrivilegeKeywordGroup)]
    KeywordTemporary,
    // THEN
    KeywordThen,
    // TOP
    #[group(CanBeIdentifierGroup)]
    KeywordTop,
    // TRAILING
    #[group(TrimPositionKeywordGroup)]
    KeywordTrailing,
    // TRANSACTION
    #[group(CanBeIdentifierGroup)]
    KeywordTransaction,
    // TRIGGER
    #[group(PrivilegeKeywordGroup)]
    KeywordTrigger,
    // TRY_CAST
    #[group(CanBeIdentifierGroup)]
    KeywordTryCast,
    // SAFE_CAST
    #[group(CanBeIdentifierGroup)]
    KeywordSafeCast,
    // TRIM
    #[group(CanBeIdentifierGroup)]
    KeywordTrim,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordTransient,
    // TRUE
    #[group(CanBeIdentifierGroup)]
    KeywordTrue,
    // TRUNCATE
    #[group(DdlKeywordGroup, CanBeIdentifierGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
    KeywordTruncate,
    // TYPE
    #[group(CanBeIdentifierGroup)]
    KeywordType,
    // UNCACHE
    KeywordUncache,
    // GROUP
    #[group(WindowExcludeKeywordGroup)]
    KeywordWindowGroup,
    // NO OTHERS
    #[group(WindowExcludeKeywordGroup)]
    KeywordNoOthers,
    // TIES
    #[group(WindowExcludeKeywordGroup)]
    KeywordTies,
    // CURRENT ROW
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordCurrentRow,
    // FOLLOWING
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordFollowing,
    // PRECEDING
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordPreceding,
    // UNBOUNDED
    KeywordUnbounded,
    // UNION
    KeywordUnion,
    // UNIQUE
    #[group(CanBeIdentifierGroup)]
    KeywordUnique,
    // UNNEST
    #[group(CanBeIdentifierGroup)]
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordUnlogged,
    KeywordUnnest,
    // UNPIVOT
    #[group(CanBeIdentifierGroup)]
    KeywordUnpivot,
    // UPDATE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup, MergeActionKeywordGroup, OnConflictActionKeywordGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
    KeywordUpdate,
    // USE
    #[group(CanBeIdentifierGroup)]
    KeywordUse,
    // USAGE
    #[group(CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordUsage,
    // USING
    KeywordUsing,
    // VALUES
    #[group(DmlKeywordGroup)]
    KeywordValues,
    // VIEW
    KeywordView,
    // VISIBLE
    #[group(VisibilityKeywordGroup, CanBeIdentifierGroup)]
    KeywordVisible,
    // VOLATILE
    #[group(CanBeIdentifierGroup)]
    KeywordVolatile,
    // WAIT
    #[group(CanBeIdentifierGroup)]
    KeywordWait,
    // WHEN
    KeywordWhen,
    // WHERE
    KeywordWhere,
    // DICTIONARY
    #[group(CanBeIdentifierGroup)]
    KeywordDictionary,
    // FILE FORMAT
    KeywordFileFormat,
    // MODEL
    #[group(CanBeIdentifierGroup)]
    KeywordModel,
    // NAMESPACE
    KeywordNamespace,
    // SEMANTIC VIEW
    KeywordSemanticView,
    // SINK
    KeywordSink,
    // SOURCE
    #[group(CanBeIdentifierGroup, MergeMatchTargetKeywordGroup)]
    KeywordSource,
    // STAGE
    KeywordStage,
    // STORAGE INTEGRATION
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordCompression,
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordStatistics,
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordStorage,
    KeywordStorageIntegration,
    // STREAMLIT
    KeywordStreamlit,
    // SUBSTRING
    #[group(CanBeIdentifierGroup)]
    KeywordSubstring,
    // TAG
    KeywordTag,
    // WAREHOUSE
    KeywordWarehouse,
    // ATTACH
    #[group(CanBeIdentifierGroup)]
    KeywordAttach,
    // COMMAND
    #[group(CanBeIdentifierGroup, CommandKeywordGroup)]
    KeywordCommand,
    // DETACH
    #[group(CanBeIdentifierGroup)]
    KeywordDetach,
    // EXPORT
    #[group(CanBeIdentifierGroup)]
    KeywordExport,
    // FINAL
    #[group(CanBeIdentifierGroup)]
    KeywordFinal,
    // GET
    #[group(CanBeIdentifierGroup)]
    KeywordGet,
    // INOUT
    #[group(CanBeIdentifierGroup)]
    KeywordInout,
    // PUT
    #[group(CanBeIdentifierGroup)]
    KeywordPut,
    // STREAM
    #[group(CanBeIdentifierGroup)]
    KeywordStream,
    // VAR
    #[group(CanBeIdentifierGroup)]
    KeywordVar,
    // WINDOW
    #[group(CanBeIdentifierGroup)]
    KeywordWindow,
    // WORK
    #[group(CanBeIdentifierGroup)]
    KeywordWork,
    // WITHIN GROUP
    #[group(CanBeIdentifierGroup)]
    KeywordWithinGroup,
    // WITH
    #[group(DmlKeywordGroup, PartitionBoundKindKeywordGroup)]
    KeywordWith,
    // XOR
    KeywordXor,
    // ANALYZE
    #[group(CanBeIdentifierGroup)]
    KeywordAnalyze,
    // ISNULL
    #[group(CanBeIdentifierGroup)]
    KeywordIsnull,
    // SETTINGS
    #[group(CanBeIdentifierGroup)]
    KeywordSettings,
    // SHARE
    #[group(CanBeIdentifierGroup)]
    KeywordShare,
    // SQL SECURITY
    KeywordSqlSecurity,
    // LOCALTIME
    KeywordLocaltime,
    // LOCALTIMESTAMP
    KeywordLocaltimestamp,
    // CURRENT_SCHEMA
    #[group(CanBeIdentifierGroup)]
    KeywordCurrentSchema,
    // CURRENT_CATALOG
    KeywordCurrentCatalog,
    // CURRENT_ROLE
    KeywordCurrentRole,
    // CURRENT_DATETIME
    KeywordCurrentDatetime,
    // UTC_DATE
    KeywordUtcDate,
    // UTC_TIME
    KeywordUtcTime,
    // UTC_TIMESTAMP
    KeywordUtcTimestamp,
    // REFRESH
    #[group(CanBeIdentifierGroup)]
    KeywordRefresh,
    // VACUUM
    #[group(CanBeIdentifierGroup)]
    KeywordVacuum,
    // CALL
    #[group(CanBeIdentifierGroup)]
    KeywordCall,
    // SHALLOW
    #[group(CanBeIdentifierGroup)]
    KeywordShallow,
    // CLONE
    #[group(CanBeIdentifierGroup)]
    KeywordClone,
    // CHARSET
    #[group(CanBeIdentifierGroup)]
    KeywordCharset,
    // OPTIONS
    #[group(CanBeIdentifierGroup)]
    KeywordOptions,
    // INHERITS
    #[group(CanBeIdentifierGroup)]
    KeywordInherits,
    // WITHOUT
    #[group(CanBeIdentifierGroup)]
    KeywordWithout,
    // ROWID
    #[group(CanBeIdentifierGroup)]
    KeywordRowid,
    // STRICT
    #[group(CanBeIdentifierGroup)]
    KeywordStrict,
    // PRESERVE
    #[group(CanBeIdentifierGroup, OnCommitActionKeywordGroup)]
    KeywordPreserve,
    // DEFERRABLE
    #[group(CanBeIdentifierGroup)]
    KeywordDeferrable,
    // INITIALLY
    #[group(CanBeIdentifierGroup)]
    KeywordInitially,
    // DEFERRED
    #[group(CanBeIdentifierGroup)]
    KeywordDeferred,
    // IMMEDIATE
    #[group(CanBeIdentifierGroup)]
    KeywordImmediate,
    // ENFORCED
    #[group(CanBeIdentifierGroup)]
    KeywordEnforced,
    // INHERIT
    #[group(CanBeIdentifierGroup)]
    KeywordInherit,
    // INCLUDE
    #[group(CanBeIdentifierGroup)]
    KeywordInclude,
    // FULLTEXT
    #[group(CanBeIdentifierGroup, IndexTypeModifierKeywordGroup)]
    KeywordFulltext,
    // SPATIAL
    #[group(CanBeIdentifierGroup, IndexTypeModifierKeywordGroup)]
    KeywordSpatial,
    // BITMAP
    #[group(CanBeIdentifierGroup, IndexTypeModifierKeywordGroup)]
    KeywordBitmap,
    // BUCKETS
    #[group(CanBeIdentifierGroup)]
    KeywordBuckets,
    // CLUSTERED
    #[group(CanBeIdentifierGroup, IndexTypeModifierKeywordGroup)]
    KeywordClustered,
    // CLUSTERED BY
    #[group(CanBeIdentifierGroup)]
    KeywordClusteredBy,
    // NONCLUSTERED
    #[group(CanBeIdentifierGroup, IndexTypeModifierKeywordGroup)]
    KeywordNonclustered,
    // PRIMARY
    #[group(CanBeIdentifierGroup)]
    KeywordPositional,
    KeywordPrimary,
    // FOREIGN
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordForeign,
    // HYBRID
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordHybrid,
    // EVENT
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordEvent,
    // SHARED
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup)]
    KeywordShared,
    // AT
    #[group(CanBeIdentifierGroup)]
    KeywordAt,
    // BEFORE
    #[group(CanBeIdentifierGroup, TriggerTimingKeywordGroup)]
    KeywordBefore,
    // TO
    #[group(CanBeIdentifierGroup)]
    KeywordTo,
    // DO
    #[group(CanBeIdentifierGroup)]
    KeywordDo,
    // DUPLICATE
    #[group(CanBeIdentifierGroup)]
    KeywordDuplicate,
    // TARGET
    #[group(CanBeIdentifierGroup, MergeMatchTargetKeywordGroup)]
    KeywordTarget,
    // OUTPUT
    #[group(CanBeIdentifierGroup)]
    KeywordOutput,
    // OVERRIDING
    #[group(CanBeIdentifierGroup)]
    KeywordOverriding,
    // SYSTEM
    #[group(CanBeIdentifierGroup)]
    KeywordSystem,
    // USER
    #[group(CanBeIdentifierGroup)]
    KeywordUser,
    // VALUE
    #[group(CanBeIdentifierGroup)]
    KeywordValue,
    // INCREMENT
    #[group(CanBeIdentifierGroup)]
    KeywordIncrement,
    // MINVALUE
    #[group(CanBeIdentifierGroup)]
    KeywordMinvalue,
    // MAXVALUE
    #[group(CanBeIdentifierGroup)]
    KeywordMaxvalue,
    // CYCLE
    #[group(CanBeIdentifierGroup)]
    KeywordCycle,
    // OWNED
    #[group(CanBeIdentifierGroup)]
    KeywordOwned,
    // SAVEPOINT
    #[group(CanBeIdentifierGroup)]
    KeywordSavepoint,
    // RELEASE
    #[group(CanBeIdentifierGroup)]
    KeywordRelease,
    // MODIFY
    #[group(CanBeIdentifierGroup)]
    KeywordModify,
    // SEARCH
    #[group(CanBeIdentifierGroup)]
    KeywordSearch,
    // DEPTH
    #[group(CanBeIdentifierGroup)]
    KeywordDepth,
    // BREADTH
    #[group(CanBeIdentifierGroup)]
    KeywordBreadth,
    // VALIDATE
    #[group(CanBeIdentifierGroup)]
    KeywordValidate,
    // POLICY
    #[group(CanBeIdentifierGroup)]
    KeywordPolicy,
    // RULE
    #[group(CanBeIdentifierGroup)]
    KeywordRule,
    // SECURITY
    #[group(CanBeIdentifierGroup)]
    KeywordSecurity,
    // LEVEL
    #[group(CanBeIdentifierGroup)]
    KeywordLevel,
    // PRIVILEGES
    #[group(CanBeIdentifierGroup)]
    KeywordPrivileges,
    // TABLES
    #[group(CanBeIdentifierGroup)]
    KeywordTables,
    // REPEATABLE
    #[group(CanBeIdentifierGroup)]
    KeywordRepeatable,
    // LINEAR
    #[group(CanBeIdentifierGroup)]
    KeywordLinear,
    // HASH
    #[group(CanBeIdentifierGroup)]
    KeywordHash,
    // PARTITIONS
    #[group(CanBeIdentifierGroup)]
    KeywordPartitions,
    // SCHEDULE
    #[group(CanBeIdentifierGroup)]
    KeywordSchedule,
    // INFILE
    #[group(CanBeIdentifierGroup)]
    KeywordInfile,
    // FIELDS
    #[group(CanBeIdentifierGroup)]
    KeywordFields,
    // OPTIONALLY
    #[group(CanBeIdentifierGroup)]
    KeywordOptionally,
    // TERMINATED
    #[group(CanBeIdentifierGroup)]
    KeywordTerminated,
    // ENCLOSED
    #[group(CanBeIdentifierGroup)]
    KeywordEnclosed,
    // ESCAPED
    #[group(CanBeIdentifierGroup)]
    KeywordEscaped,
    // STARTING
    #[group(CanBeIdentifierGroup)]
    KeywordStarting,
    // CONSISTENT
    #[group(CanBeIdentifierGroup)]
    KeywordConsistent,
    // SNAPSHOT
    #[group(CanBeIdentifierGroup)]
    KeywordSnapshot,
    // LOW_PRIORITY
    #[group(CanBeIdentifierGroup)]
    KeywordLowPriority,
    // CONCURRENT
    #[group(CanBeIdentifierGroup)]
    KeywordConcurrent,
    // LINES
    #[group(CanBeIdentifierGroup)]
    KeywordLines,
    // FILEFORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordFileformat,
    // TOUCH
    #[group(CanBeIdentifierGroup)]
    KeywordTouch,
    // ARCHIVE
    #[group(CanBeIdentifierGroup)]
    KeywordArchive,
    // UNARCHIVE
    #[group(CanBeIdentifierGroup)]
    KeywordUnarchive,
    // COMPACT
    #[group(CanBeIdentifierGroup)]
    KeywordCompact,
    // DEPENDENCY
    #[group(CanBeIdentifierGroup)]
    KeywordDependency,
    // DIRECTORY
    #[group(CanBeIdentifierGroup)]
    KeywordDirectory,
    // IMPORT
    #[group(CanBeIdentifierGroup)]
    KeywordImport,
    // EXCHANGE
    #[group(CanBeIdentifierGroup)]
    KeywordExchange,
    // TRANSFORM
    #[group(CanBeIdentifierGroup)]
    KeywordTransform,
    // VERBOSE
    #[group(CanBeIdentifierGroup)]
    KeywordVerbose,
    // DOMAIN
    #[group(CanBeIdentifierGroup)]
    KeywordDomain,
  }

  // Jinja template tokens
  // {%  {%+  {%-
  JinjaBlockStart,
  // %}  +%}  -%}
  JinjaBlockEnd,

  // end of file
  Eof,
  // error token
  Error,
}

group NodeGroup {
  // top-level program
  Program {
    statements: Vec<StatementGroup>,
  },

  // Data manipulation: SELECT, INSERT, UPDATE, DELETE, MERGE
  group StatementGroup, DmlStatementGroup {
    // SELECT ...
    #[group(QueryGroup)]
    SelectStatement {
      with_clause: Option<WithClause>,
      select_clause: Option<SelectClause>,
      into_clause: Option<IntoClause>,
      values_clause: Option<ValuesClause>,
      from_clause: Option<FromClause>,
      where_clause: Option<WhereClause>,
      group_by_clause: Option<GroupByClause>,
      having_clause: Option<HavingClause>,
      window_clause: Option<WindowClause>,
      qualify_clause: Option<QualifyClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      offset_clause: Option<OffsetClause>,
      fetch_clause: Option<FetchClause>,
      for_update_clause: Option<ForUpdateClause>,
      settings_clause: Option<SettingsClause>,
      connect_by_clause: Option<ConnectByClause>,
      start_with_clause: Option<StartWithClause>,
    },
    // INSERT INTO ... VALUES ...
    InsertStatement {
      with_clause: Option<WithClause>,
      or_action: Option<InsertOrConflictActionGroup>,
      into_clause: Option<IntoClause>,
      output_clause: Option<OutputClause>,
      query: Option<QueryGroup>,
      values_clause: Option<ValuesClause>,
      set_clause: Option<SetClause>,
      returning_clause: Option<ReturningClause>,
      on_conflict_clause: Option<OnConflictClause>,
      on_duplicate_key_clause: Option<OnDuplicateKeyClause>,
      settings_clause: Option<SettingsClause>,
    },
    // UPDATE ... SET ...
    UpdateStatement {
      with_clause: Option<WithClause>,
      or_action: Option<InsertOrConflictActionGroup>,
      table: Option<TableExpressionGroup>,
      set_clause: Option<SetClause>,
      output_clause: Option<OutputClause>,
      from_clause: Option<FromClause>,
      where_clause: Option<WhereClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      returning_clause: Option<ReturningClause>,
    },
    // DELETE FROM ...
    DeleteStatement {
      with_clause: Option<WithClause>,
      tables: Vec<NameReferenceGroup>,
      from_clause: Option<FromClause>,
      output_clause: Option<OutputClause>,
      using_clause: Option<UsingClause>,
      where_clause: Option<WhereClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      returning_clause: Option<ReturningClause>,
    },
    // MERGE INTO ...
    MergeStatement {
      with_clause: Option<WithClause>,
      target: Option<TableExpressionGroup>,
      source: Option<TableExpressionGroup>,
      on_clause: Option<JoinOnClause>,
      when_clauses: Vec<MergeWhenClause>,
      output_clause: Option<OutputClause>,
      returning_clause: Option<ReturningClause>,
    },
  }

  // CREATE TABLE/VIEW/INDEX ...
  group StatementGroup, DdlStatementGroup, CreateStatementGroup {
    /// CREATE [1] TABLE [2] name [3] { schema | AS | LIKE | CLONE } [4]
    CreateTableStatement {
      // Prefix modifiers (before TABLE)
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      multiplicity: Option<TableSetActionModifierKeywordGroup>,
      scope: Option<TableScopeActionModifierKeywordGroup>,
      persistence: Option<TablePersistenceActionModifierKeywordGroup>,
      // Postfix modifiers (after TABLE)
      if_not_exists: Option<IfNotExistsClause>,
      table: Option<NameReferenceGroup>,
      // Schema path
      columns: Vec<ColumnDefinition>,
      constraints: Vec<ColumnConstraintGroup>,
      // CTAS path
      as_query: Option<QueryGroup>,
      as_table: Option<NameReferenceGroup>,
      // LIKE/CLONE/COPY path
      table_copy: Option<TableCopyClause>,
      // OF / PARTITION OF path
      table_of: Option<TableOfClause>,
      partition_of: Option<TablePartitionOfClause>,
      // Properties (flat, from post_name + post_schema + post_body positions)
      properties: Vec<TablePropertyGroup>,
      // Inline or trailing indexes
      indexes: Vec<TableIndexGroup>,
    },
    CreateViewStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<IfNotExistsClause>,
      with_clause: Option<WithClause>,
      view: Option<NameReferenceGroup>,
      columns: Vec<CanBeIdentifierGroup>,
      as_query: Option<QueryGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    #[group(TableIndexGroup)]
    CreateIndexStatement {
      unique: Option<KeywordUnique>,
      index_type: Option<IndexTypeModifier>,
      concurrently: Option<KeywordConcurrently>,
      if_not_exists: Option<IfNotExistsClause>,
      index: Option<CanBeIdentifierGroup>,
      table: Option<NameReferenceGroup>,
      columns: Vec<OrderedExpression>,
      where_clause: Option<WhereClause>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateSchemaStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      authorization: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateDatabaseStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateFunctionStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      parameters: Vec<ColumnDefinition>,
      return_type: Option<DataType>,
      language: Option<CanBeIdentifierGroup>,
      body: Option<StatementGroup>,
    },
    CreateProcedureStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      parameters: Vec<ColumnDefinition>,
      language: Option<CanBeIdentifierGroup>,
      body: Option<StatementGroup>,
    },
    CreateTriggerStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<CanBeIdentifierGroup>,
      timing: Option<TriggerTiming>,
      events: Vec<TriggerEvent>,
      table: Option<NameReferenceGroup>,
      granularity: Option<GranularityClause>,
      when_condition: Option<WhenClause>,
      execute_function: Option<NameReferenceGroup>,
      body: Option<TriggerBody>,
    },
    CreateSequenceStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE [OR REPLACE] MACRO name(params) AS [TABLE] expr
    CreateMacroStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      name: Option<NameReferenceGroup>,
    },
    CreateEventStatement {},
    CreateDatabaseLinkStatement {},
    CreateSynonymStatement {},
    CreateTypeStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE DICTIONARY ...
    CreateDictionaryStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE FILE FORMAT ...
    CreateFileFormatStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE MODEL ...
    CreateModelStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE NAMESPACE ...
    CreateNamespaceStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SEMANTIC VIEW ...
    CreateSemanticViewStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SINK ...
    CreateSinkStatement {
      name: Option<NameReferenceGroup>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE SOURCE ...
    CreateSourceStatement {
      name: Option<NameReferenceGroup>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE STAGE ...
    CreateStageStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STORAGE INTEGRATION ...
    CreateStorageIntegrationStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STREAMLIT ...
    CreateStreamlitStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE TAG ...
    CreateTagStatement {
      name: Option<NameReferenceGroup>,
    },
    // CREATE WAREHOUSE ...
    CreateWarehouseStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // ALTER TABLE/VIEW ...
  group StatementGroup, DdlStatementGroup, AlterStatementGroup {
    AlterTableStatement {
      with_clause: Option<WithClause>,
      table: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterViewStatement {
      with_clause: Option<WithClause>,
      view: Option<NameReferenceGroup>,
      as_query: Option<QueryGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterIndexStatement {
      index: Option<NameReferenceGroup>,
    },
    AlterSchemaStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterDatabaseStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFunctionStatement {
      name: Option<NameReferenceGroup>,
    },
    AlterProcedureStatement {
      name: Option<NameReferenceGroup>,
    },
    RenameTableStatement {},
    AlterSessionStatement {},
    AlterTriggerStatement {
      name: Option<NameReferenceGroup>,
    },
    AlterSequenceStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTypeStatement {
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
    },
    AlterDictionaryStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFileFormatStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterModelStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterNamespaceStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSemanticViewStatement {
      name: Option<NameReferenceGroup>,
    },
    AlterSinkStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSourceStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStageStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStorageIntegrationStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStreamlitStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTagStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterWarehouseStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // DROP TABLE/VIEW/INDEX ...
  group StatementGroup, DdlStatementGroup, DropStatementGroup {
    DropTableStatement {
      if_exists: Option<IfExistsClause>,
      tables: Vec<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropViewStatement {
      if_exists: Option<IfExistsClause>,
      views: Vec<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropIndexStatement {
      if_exists: Option<IfExistsClause>,
      index: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropSchemaStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropDatabaseStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropFunctionStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropProcedureStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropTriggerStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropSequenceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropTypeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropDictionaryStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropFileFormatStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropModelStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropNamespaceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropSemanticViewStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropSinkStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropSourceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropStageStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropStorageIntegrationStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropStreamlitStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropTagStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropWarehouseStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
  }
  // TRUNCATE [TABLE] [ONLY] ...
  #[group(StatementGroup, DdlStatementGroup)]
  TruncateTableStatement {
    tables: Vec<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },

  // Data control: GRANT, REVOKE
  group StatementGroup, DclStatementGroup {
    // GRANT ... TO ...
    GrantStatement {
      privileges: Option<PrivilegeList>,
      on_target: Option<NameReferenceGroup>,
      to_grantees: Option<GranteeList>,
    },
    // REVOKE ... FROM ...
    RevokeStatement {
      privileges: Option<PrivilegeList>,
      on_target: Option<NameReferenceGroup>,
      from_grantees: Option<GranteeList>,
      behavior: Option<DropBehaviorClause>,
    },
  }

  // Comma-separated privilege list in GRANT/REVOKE, e.g `SELECT (a, b), INSERT`
  #[group(NodeGroup)]
  PrivilegeList {
    privileges: Vec<Privilege>,
  },

  // Single privilege entry, e.g `SELECT` or `SELECT (a, b)` or `ALL PRIVILEGES`
  #[group(NodeGroup)]
  Privilege {
    kind: Option<PrivilegeKeywordGroup>,
    columns: Option<NodeGroup>,
  },

  // Comma-separated grantee list in GRANT/REVOKE, e.g `alice, bob`
  #[group(NodeGroup)]
  GranteeList {
    grantees: Vec<Grantee>,
  },

  // Single grantee, e.g `alice` or `'alice'@'localhost'`
  #[group(NodeGroup)]
  Grantee {
    name: Option<CanBeIdentifierGroup>,
  },

  // ON <object-kind> <reference> clause in GRANT/REVOKE
  #[group(NodeGroup)]
  GrantTargetClause {
    object_kind: Option<DdlKeywordGroup>,
    target: Option<NameReferenceGroup>,
  },

  // Drop behavior clause, e.g CASCADE, RESTRICT, RESTART IDENTITY, CONTINUE IDENTITY
  #[group(NodeGroup)]
  DropBehaviorClause {},

  // IF EXISTS modifier clause
  #[group(NodeGroup)]
  IfExistsClause {},

  // IF NOT EXISTS modifier clause
  #[group(NodeGroup)]
  IfNotExistsClause {},

  // Index type prefix modifier, e.g FULLTEXT, SPATIAL, BITMAP, CLUSTERED, PRIMARY XML
  #[group(NodeGroup)]
  IndexTypeModifier {
    primary: Option<KeywordPrimary>,
    kind: Option<IndexTypeModifierKeywordGroup>,
  },

  // BEGIN ... END
  #[group(StatementGroup, TclStatementGroup)]
  BeginStatement {},
  // COMMIT
  #[group(StatementGroup, TclStatementGroup)]
  CommitStatement {},
  // ROLLBACK
  #[group(StatementGroup, TclStatementGroup)]
  RollbackStatement {
    savepoint: Option<CanBeIdentifierGroup>,
  },

  // Other statements
  // CREATE [OR REPLACE] PACKAGE ...
  #[group(StatementGroup)]
  CreatePackageStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // FLASHBACK TABLE ... TO BEFORE DROP
  #[group(StatementGroup)]
  FlashbackStatement {
    table: Option<NameReferenceGroup>,
  },
  // EXPLAIN SELECT ...
  #[group(StatementGroup)]
  ExplainStatement {
    statement: Option<StatementGroup>,
  },
  // DECLARE @x INT
  #[group(StatementGroup)]
  DeclareStatement {
    name: Option<CanBeIdentifierGroup>,
    data_type: Option<DataType>,
    default_value: Option<ExpressionGroup>,
  },
  // SET @x = 1
  #[group(StatementGroup)]
  SetStatement {
    name: Option<CanBeIdentifierGroup>,
    value: Option<ExpressionGroup>,
  },
  // RESET setting_name
  #[group(StatementGroup)]
  ResetStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // SHOW TABLES
  #[group(StatementGroup)]
  ShowStatement {
    command_node: Option<CommandNode>,
    target: Option<NameReferenceGroup>,
    from_clause: Option<FromClause>,
    where_clause: Option<WhereClause>,
    limit_clause: Option<LimitClause>,
    offset_clause: Option<OffsetClause>,
  },
  // USE database
  #[group(StatementGroup)]
  UseStatement {
    database: Option<NameReferenceGroup>,
  },
  // EXECUTE/EXEC proc
  #[group(StatementGroup)]
  ExecuteStatement {
    name: Option<NameReferenceGroup>,
    arguments: Vec<ExpressionGroup>,
  },
  // CALL procedure(args)
  #[group(StatementGroup)]
  CallStatement {
    name: Option<NameReferenceGroup>,
    arguments: Vec<ExpressionGroup>,
  },
  // COPY ... INTO ...
  #[group(StatementGroup)]
  CopyStatement {
    table: Option<NameReferenceGroup>,
    query: Option<SubqueryExpression>,
    from_clause: Option<FromClause>,
    into_clause: Option<IntoClause>,
  },
  // Hive multi-insert: FROM src INSERT INTO t1 SELECT ... [INSERT INTO t2 SELECT ...]
  #[group(StatementGroup)]
  MultiInsertStatement {
    from_clause: Option<FromClause>,
  },
  // Hive INSERT OVERWRITE DIRECTORY '/path' SELECT ...
  #[group(StatementGroup)]
  InsertOverwriteDirectoryStatement {
    path: Option<LiteralNodeGroup>,
    query: Option<QueryGroup>,
  },
  // Hive ADD JAR|FILE|ARCHIVE 'path'
  #[group(StatementGroup)]
  AddResourceStatement {
    path: Option<LiteralNodeGroup>,
  },
  // DuckDB EXPORT DATABASE 'path' [WITH (options)]
  #[group(StatementGroup)]
  ExportDatabaseStatement {
    path: Option<LiteralNodeGroup>,
  },
  // DuckDB IMPORT DATABASE 'path'
  #[group(StatementGroup)]
  ImportDatabaseStatement {
    path: Option<LiteralNodeGroup>,
  },
  // Hive EXPORT TABLE t [PARTITION (...)] TO 'path'
  #[group(StatementGroup)]
  ExportTableStatement {
    table: Option<NameReferenceGroup>,
    path: Option<LiteralNodeGroup>,
  },
  // Hive IMPORT [TABLE t] FROM 'path' [LOCATION 'loc']
  #[group(StatementGroup)]
  ImportTableStatement {
    table: Option<NameReferenceGroup>,
    path: Option<LiteralNodeGroup>,
  },
  // LOAD DATA ...
  #[group(StatementGroup)]
  LoadStatement {
    table: Option<NameReferenceGroup>,
    into_clause: Option<IntoClause>,
  },
  // DESCRIBE/DESC table
  #[group(StatementGroup)]
  DescribeStatement {
    command_node: Option<CommandNode>,
    target: Option<NameReferenceGroup>,
  },
  // PRAGMA ...
  #[group(StatementGroup)]
  PragmaStatement {
    command_node: Option<CommandNode>,
  },
  // ANALYZE [TABLE] t
  #[group(StatementGroup)]
  AnalyzeStatement {
    tables: Vec<NameReferenceGroup>,
    partition_by_clause: Option<PartitionByClause>,
  },
  // MSCK REPAIR TABLE t [ADD PARTITIONS]
  #[group(StatementGroup)]
  MsckRepairStatement {
    table: Option<NameReferenceGroup>,
  },
  // LATERAL VIEW expr alias AS col [, col] (Hive)
  LateralViewClause {
    function: Option<CallExpressionGroup>,
    alias: Option<CanBeIdentifierGroup>,
    columns: Vec<NameReferenceGroup>,
  },
  // COMMENT ON TABLE/COLUMN/VIEW/... IS 'text'
  group StatementGroup, CommentStatementGroup {
    CommentTableStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentColumnStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentViewStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentIndexStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentSchemaStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentDatabaseStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentFunctionStatement {
      target: Option<NameReferenceGroup>,
      value: Option<ExpressionGroup>,
    },
  }
  // ATTACH [DATABASE] expr [AS alias]
  #[group(StatementGroup)]
  // INSTALL extension_name
  #[group(StatementGroup)]
  InstallStatement {
    name: Option<LiteralNodeGroup>,
  },
  AttachStatement {
    target: Option<LiteralNodeGroup>,
    alias: Option<CanBeIdentifierGroup>,
  },
  // DETACH [DATABASE] [IF EXISTS] name
  #[group(StatementGroup)]
  DetachStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<CanBeIdentifierGroup>,
  },
  // FETCH [NEXT|PRIOR|FIRST|LAST|ALL|count] [FROM|IN] cursor
  #[group(StatementGroup)]
  FetchStatement {
    cursor: Option<CanBeIdentifierGroup>,
  },
  // REFRESH MATERIALIZED VIEW
  #[group(StatementGroup)]
  RefreshStatement {
    view: Option<NameReferenceGroup>,
  },
  // LOCK TABLE t
  #[group(StatementGroup)]
  LockStatement {
    tables: Vec<NameReferenceGroup>,
    mode: Option<LockModeClause>,
  },

  // IN ... MODE clause for LOCK
  #[group(NodeGroup)]
  LockModeClause {},
  // VACUUM
  #[group(StatementGroup)]
  VacuumStatement {
    tables: Vec<NameReferenceGroup>,
  },
  // REINDEX [name] (SQLite)
  #[group(StatementGroup)]
  ReindexStatement {
    target: Option<NameReferenceGroup>,
  },
  // KILL query_id
  #[group(StatementGroup)]
  KillStatement {
    target: Option<ExpressionGroup>,
    where_clause: Option<WhereClause>,
  },
  // CACHE TABLE t
  #[group(StatementGroup)]
  CacheStatement {
    table: Option<NameReferenceGroup>,
    as_query: Option<QueryGroup>,
  },
  // UNCACHE TABLE t
  #[group(StatementGroup)]
  UncacheStatement {
    table: Option<NameReferenceGroup>,
  },
  // SAVEPOINT name
  #[group(StatementGroup)]
  SavepointStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // RELEASE [SAVEPOINT] name
  #[group(StatementGroup)]
  ReleaseSavepointStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // LISTEN channel (Postgres)
  #[group(StatementGroup)]
  ListenStatement {
    channel: Option<CanBeIdentifierGroup>,
  },
  // NOTIFY channel [, payload] (Postgres)
  #[group(StatementGroup)]
  NotifyStatement {
    channel: Option<CanBeIdentifierGroup>,
    payload: Option<LiteralNodeGroup>,
  },
  // DO [LANGUAGE lang] code (Postgres)
  #[group(StatementGroup)]
  DoStatement {
    language: Option<CanBeIdentifierGroup>,
  },
  // TABLE table_name [ORDER BY ...] [LIMIT ...] (Postgres/MySQL)
  #[group(StatementGroup)]
  TableStatement {
    table: Option<NameReferenceGroup>,
    order_by: Option<OrderByClause>,
    limit: Option<LimitClause>,
    offset: Option<OffsetClause>,
    fetch: Option<FetchClause>,
  },
  // CREATE [OR REPLACE] POLICY name ON table ... (Postgres)
  #[group(StatementGroup)]
  CreatePolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
  },
  // CREATE [OR REPLACE] RULE name AS ON event TO table DO ... (Postgres)
  #[group(StatementGroup)]
  CreateRuleStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
  },
  // ALTER DEFAULT PRIVILEGES ... (Postgres)
  #[group(StatementGroup)]
  AlterDefaultPrivilegesStatement {},

  // Clauses: structural parts of statements
  // Select list body: either regular expressions or Hive streaming
  group SelectListGroup {
    // Regular select item list: expr [AS alias] [, expr [AS alias] ...]
    SelectExpressionList {
      expressions: Vec<ExpressionGroup>,
    },
    // Hive TRANSFORM(cols) USING 'script' AS (output_cols)
    HiveStreamingSelectList {
      script: Option<LiteralNodeGroup>,
    },
  }

  group ClauseGroup {
    // SELECT [DISTINCT|ALL] [TOP n] <select_list>
    SelectClause {
      set_quantifier: Option<SetQuantifier>,
      top_clause: Option<TopClause>,
      select_list: Option<SelectListGroup>,
    },
    // TOP n [PERCENT] [WITH TIES]
    TopClause {
      count: Option<ExpressionGroup>,
      percent: Option<KeywordPercent>,
      with_ties: Option<KeywordTies>,
    },
    // FOR JSON <AUTO|PATH> ...
    ForJsonClause {
      mode: Option<Identifier>,
    },
    // FOR XML <RAW|AUTO|EXPLICIT|PATH> ...
    ForXmlClause {
      mode: Option<Identifier>,
    },
    // OPTION (hint, ...)
    OptionClause {
      expressions: Vec<ExpressionGroup>,
    },
    // EXEC[UTE] ...
    ExecStatement {
      expressions: Vec<ExpressionGroup>,
    },
    // IF ... [ELSE ...]
    IfStatement {
      condition: Option<ExpressionGroup>,
      statements: Vec<StatementGroup>,
    },
    // GO [count]
    BatchSeparator {},
    // THROW ...
    ThrowStatement {},
    // RAISERROR (...)
    RaiserrorStatement {},
    // WAITFOR ...
    WaitforStatement {},
    // PRINT expr
    PrintStatement {},
    // DBCC ...
    DbccStatement {},
    // RECONFIGURE ...
    ReconfigureStatement {},
    // UPDATE STATISTICS ...
    UpdateStatisticsStatement {},
    // BACKUP ...
    BackupStatement {},
    // RESTORE ...
    RestoreStatement {},
    // BULK INSERT ...
    BulkInsertStatement {},
    // CHECKPOINT ...
    CheckpointStatement {},
    // RECEIVE ...
    ReceiveStatement {},
    // SEND ...
    SendStatement {},
    // END CONVERSATION ...
    EndConversationStatement {},
    // T-SQL CREATE <object> ...
    CreateObjectStatement {},
    // T-SQL ALTER <object> ...
    AlterObjectStatement {},
    // ENABLE ...
    EnableStatement {},
    // DISABLE ...
    DisableStatement {},
    // OPEN ...
    OpenStatement {},
    // DENY ...
    DenyStatement {},
    // RETURN [expr]
    ReturnStatement {
      value: Option<ExpressionGroup>,
    },
    // PERIOD FOR SYSTEM_TIME (...)
    PeriodForSystemTimeClause {
      columns: Vec<NameReferenceGroup>,
    },
    // Inline INDEX definition
    InlineIndexDefinition {
      name: Option<Identifier>,
      columns: Vec<NameReferenceGroup>,
    },
    // T-SQL ALTER TABLE action
    TsqlAlterTableAction {},
    // MASKED WITH (...)
    MaskedConstraint {},
    // ON [PRIMARY] / TEXTIMAGE_ON [PRIMARY]
    FilegroupProperty {},
    // FROM table
    FromClause {
      tables: Vec<TableExpressionGroup>,
    },
    // WHERE cond
    WhereClause {
      condition: Option<ExpressionGroup>,
    },
    // GROUP BY [ALL|DISTINCT] col
    GroupByClause {
      set_quantifier: Option<SetQuantifier>,
      grouping_modifiers: Vec<GroupingModifierGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    // HAVING cond
    HavingClause {
      condition: Option<ExpressionGroup>,
    },
    // ORDER BY col ASC
    OrderByClause {
      items: Vec<OrderedExpression>,
    },
    // DISTRIBUTE BY col1, col2 (Hive)
    DistributeByClause {
      items: Vec<ExpressionGroup>,
    },
    // SORT BY col1 [ASC|DESC], col2 (Hive)
    SortByClause {
      items: Vec<OrderedExpression>,
    },
    // CLUSTER BY col1, col2 (Hive)
    ClusterByClause {
      items: Vec<ExpressionGroup>,
    },
    // LIMIT 10 [, 20]
    LimitClause {
      count: Option<ExpressionGroup>,
      offset: Option<ExpressionGroup>,
    },
    // OFFSET 5 [ROWS]
    OffsetClause {
      count: Option<ExpressionGroup>,
    },
    // FETCH FIRST 10 ROWS ONLY
    FetchClause {
      count: Option<ExpressionGroup>,
      percent: Option<KeywordPercent>,
      with_ties: Option<KeywordTies>,
    },
    // FORMAT 'YYYY-MM-DD' inside CAST / TRY_CAST
    FormatClause {
      format: Option<LiteralNodeGroup>,
    },
    // WINDOW w AS (...) [, w2 AS (...)]
    WindowClause {
      definitions: Vec<WindowDefinition>,
    },
    // w AS (PARTITION BY ... ORDER BY ...)
    WindowDefinition {
      name: Option<CanBeIdentifierGroup>,
      window_specification: Option<WindowSpecification>,
    },
    // QUALIFY row_number() > 1
    QualifyClause {
      condition: Option<ExpressionGroup>,
    },
    // INTO target [(col1, col2)]
    IntoClause {
      table: Option<TableExpressionGroup>,
      columns: Vec<NameReferenceGroup>,
    },
    // USING table1, table2 (PostgreSQL DELETE ... USING)
    UsingClause {
      tables: Vec<TableExpressionGroup>,
    },
    // SET col = val
    SetClause {
      assignments: Vec<ExpressionGroup>,
    },
    // VALUES (1, 2), (3, 4)
    ValuesClause {
      rows: Vec<ExpressionGroup>,
    },
    // RETURNING *
    ReturningClause {
      expressions: Vec<ExpressionGroup>,
    },
    // OUTPUT INSERTED.* [INTO target [(cols)]] (SQL Server)
    OutputClause {
      expressions: Vec<ExpressionGroup>,
      into_clause: Option<IntoClause>,
    },
    WithClause {
      recursive: Option<KeywordRecursive>,
      ctes: Vec<CommonTableExpressionClause>,
    },
    // SEARCH { BREADTH | DEPTH } FIRST BY col [, ...] SET seq_col
    CteSearchClause {
      columns: Vec<NameReferenceGroup>,
      set_column: Option<NameReferenceGroup>,
    },
    // CYCLE col [, ...] SET mark_col [TO val DEFAULT val] USING path_col
    CteCycleClause {
      columns: Vec<NameReferenceGroup>,
      set_column: Option<NameReferenceGroup>,
      using_column: Option<NameReferenceGroup>,
    },
    // ATTACH PARTITION p_1 {DEFAULT | FOR VALUES ...}
    AttachPartitionClause {
      partition: Option<NameReferenceGroup>,
    },
    // ADD PARTITION (col=val) [LOCATION '...'] (Hive)
    AddPartitionClause {
      location: Option<LiteralNodeGroup>,
    },
    // DROP PARTITION (col=val) [IF EXISTS] (Hive)
    DropPartitionClause {
      condition: Option<ExpressionGroup>,
    },
    // RENAME CONSTRAINT old_c TO new_c
    RenameConstraintClause {},
    // VALIDATE CONSTRAINT fk_c
    ValidateConstraintClause {},
    // [NO] {ENABLE | DISABLE | FORCE} ROW LEVEL SECURITY
    RowLevelSecurityClause {},
    // PARTITION BY col
    PartitionByClause {
      expressions: Vec<ExpressionGroup>,
    },
    /// LIKE/CLONE source table with options
    ///
    /// - MySQL: `LIKE other_table`
    /// - PostgreSQL: `LIKE other_table INCLUDING INDEXES EXCLUDING DEFAULTS`
    /// - Snowflake: `CLONE other_table COPY GRANTS`
    /// - Databricks: `SHALLOW CLONE other_table`, `DEEP CLONE other_table`
    TableCopyClause {
      table: Option<NameReferenceGroup>,
      // PostgreSQL: INCLUDING INDEXES, EXCLUDING DEFAULTS, etc
      options: Vec<TableCopyTargetKeywordGroup>,
    },
    // OF type_name
    TableOfClause {
      type_name: Option<NameReferenceGroup>,
    },
    // PARTITION OF parent_table
    TablePartitionOfClause {
      parent: Option<NameReferenceGroup>,
    },
    // WHEN cond THEN result
    WhenClause {
      condition: Option<ExpressionGroup>,
      result: Option<ExpressionGroup>,
    },
    // ON condition
    #[group(JoinClauseGroup)]
    JoinOnClause {
      condition: Option<ExpressionGroup>,
    },
    // USING (col)
    #[group(JoinClauseGroup)]
    JoinUsingClause {
      columns: Vec<NameReferenceGroup>,
    },
    // WHEN [NOT] MATCHED [BY TARGET|SOURCE] [AND cond] THEN { UPDATE SET ... | DELETE | INSERT ... | DO NOTHING }
    MergeWhenClause {
      negated: Option<KeywordNot>,
      match_target: Option<MergeMatchTargetKeywordGroup>,
      condition: Option<ExpressionGroup>,
      action: Option<MergeActionKeywordGroup>,
      columns: Vec<NameReferenceGroup>,
      set_clause: Option<SetClause>,
      values_clause: Option<ValuesClause>,
    },
    // name AS (SELECT ...) inside WITH
    CommonTableExpressionClause {
      name: Option<CanBeIdentifierGroup>,
      columns: Vec<NameReferenceGroup>,
      query: Option<QueryGroup>,
    },
    // FOR UPDATE / FOR SHARE / FOR NO KEY UPDATE
    ForUpdateClause {
      of_tables: Vec<NameReferenceGroup>,
      nowait: Option<KeywordNowait>,
      wait: Option<ExpressionGroup>,
    },
    // Trigger granularity, e.g FOR EACH ROW | FOR EACH STATEMENT
    GranularityClause {
      granularity: Option<TriggerForEachKeywordGroup>,
    },
    // BEFORE | AFTER | INSTEAD OF (trigger timing)
    TriggerTiming {
      timing: Option<TriggerTimingKeywordGroup>,
    },
    // INSERT | UPDATE [OF col, ...] | DELETE (single trigger event)
    TriggerEvent {
      event: Option<TriggerEventKeywordGroup>,
      columns: Vec<NameReferenceGroup>,
    },
    // BEGIN ... END (trigger body block)
    TriggerBody {
      body: Vec<StatementGroup>,
    },
    // CONNECT BY PRIOR parent_id = id (Oracle)
    ConnectByClause {
      condition: Option<ExpressionGroup>,
    },
    // START WITH id = 1 (Oracle)
    StartWithClause {
      condition: Option<ExpressionGroup>,
    },
    // ON CONFLICT [(col)] [ON CONSTRAINT name] DO UPDATE SET ...
    OnConflictClause {
      columns: Vec<NameReferenceGroup>,
      constraint_name: Option<ConstraintName>,
      action: Option<OnConflictActionKeywordGroup>,
      set_clause: Option<SetClause>,
      where_clauses: Vec<WhereClause>,
    },
    // ON DUPLICATE KEY UPDATE col = val (MySQL)
    OnDuplicateKeyClause {
      set_clause: Option<SetClause>,
    },
    // SELECT * EXCEPT(col) (BigQuery / DuckDB / Snowflake)
    #[group(ExpressionGroup)]
    SelectExceptClause {
      star: Option<StarExpressionGroup>,
      column_list: Option<SelectExceptColumnList>,
    },
    // Parenthesized column list inside `* EXCEPT(...)` / `* EXCLUDE(...)`
    SelectExceptColumnList {
      columns: Vec<NameReferenceGroup>,
    },
    // SELECT * REPLACE(expr AS col) (BigQuery / DuckDB / Snowflake)
    #[group(ExpressionGroup)]
    SelectReplaceClause {
      expression: Option<ExpressionGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    ModelClause {},
    // TABLESAMPLE [method] (size [PERCENT|ROWS])
    TableSampleClause {
      method: Option<CanBeIdentifierGroup>,
      size: Option<ExpressionGroup>,
      unit: Option<TableSampleUnitKeywordGroup>,
    },
    // PIVOT (agg FOR col IN (...))
    PivotClause {
      aggregate: Option<CallExpressionGroup>,
      for_expression: Option<ExpressionGroup>,
    },
    // UNPIVOT (val FOR col IN (...))
    UnpivotClause {
      value: Option<CanBeIdentifierGroup>,
      for_expression: Option<ExpressionGroup>,
    },
    // SETTINGS key = val (ClickHouse)
    SettingsClause {
      settings: Vec<ExpressionGroup>,
    },
    // ELSE expr in CASE
    ElseClause {
      result: Option<ExpressionGroup>,
    },
  }

  // WITH cte AS (...)

  Operator {}, // Wrapper node for operator tokens (single or multi-token)

  // Expressions: anything that produces a value
  // a + b, x AND y
  #[group(ExpressionGroup)]
  BinaryExpression {
    left: Option<ExpressionGroup>,
    operator: Option<Operator>,
    right: Option<ExpressionGroup>,
  },
  // -x, NOT y, PRIOR col
  #[group(ExpressionGroup)]
  UnaryExpression {
    operator: Option<Operator>,
    operand: Option<ExpressionGroup>,
  },
  // (expr)
  #[group(ExpressionGroup)]
  ParenExpression {
    inner: Option<ExpressionGroup>,
  },
  // col BETWEEN 1 AND 10
  #[group(ExpressionGroup)]
  BetweenExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
    low: Option<ExpressionGroup>,
    high: Option<ExpressionGroup>,
  },
  // val MEMBER OF(json_array)
  #[group(ExpressionGroup)]
  MemberOfExpression {},
  // expr IS [NOT] A SET (Oracle)
  #[group(ExpressionGroup)]
  IsASetExpression {},
  // expr MULTISET {UNION|INTERSECT|EXCEPT} [ALL|DISTINCT] expr (Oracle)
  #[group(ExpressionGroup)]
  MultisetExpression {},
  // agg KEEP (DENSE_RANK FIRST|LAST ORDER BY ...) (Oracle)
  #[group(ExpressionGroup)]
  KeepExpression {},
  // dt AT TIME ZONE 'UTC' (T-SQL)
  #[group(ExpressionGroup)]
  AtTimeZoneExpression {
    expressions: Vec<ExpressionGroup>,
  },
  // NEXT VALUE FOR seq [OVER (...)] (T-SQL)
  #[group(ExpressionGroup)]
  NextValueForExpression {
    sequence: Option<NameReferenceGroup>,
    window: Option<WindowSpecification>,
  },
  // col IN (1, 2, 3)
  #[group(ExpressionGroup)]
  InExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
    items: Vec<ExpressionGroup>,
    subquery: Option<SelectStatement>,
  },
  // col IS NULL, col IS DISTINCT FROM val
  #[group(ExpressionGroup)]
  IsExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
    right: Option<ExpressionGroup>,
  },
  // col LIKE 'pattern'
  #[group(ExpressionGroup)]
  LikeExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
    pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col ILIKE 'pattern'
    #[group(ExpressionGroup)]
    IlikeExpression {
      operand: Option<ExpressionGroup>,
      negated: Option<KeywordNot>,
      pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col RLIKE 'pattern'
    #[group(ExpressionGroup)]
    RlikeExpression {
      operand: Option<ExpressionGroup>,
      negated: Option<KeywordNot>,
      pattern: Option<ExpressionGroup>,
    },
    // col SIMILAR TO 'pattern'
    #[group(ExpressionGroup)]
    SimilarToExpression {
      operand: Option<ExpressionGroup>,
      negated: Option<KeywordNot>,
      pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col GLOB 'pattern'
    #[group(ExpressionGroup)]
    GlobExpression {
      operand: Option<ExpressionGroup>,
      negated: Option<KeywordNot>,
      pattern: Option<ExpressionGroup>,
    },
    // col MATCH 'pattern' (SQLite FTS)
    #[group(ExpressionGroup)]
    MatchExpression {
      operand: Option<ExpressionGroup>,
      pattern: Option<ExpressionGroup>,
    },
    // (a, b) OVERLAPS (c, d)
    #[group(ExpressionGroup)]
    OverlapsExpression {
      left: Option<ExpressionGroup>,
      right: Option<ExpressionGroup>,
    },
    // CASE WHEN ... THEN ... END
    #[group(ExpressionGroup)]
    CaseExpression {
      operand: Option<ExpressionGroup>,
      when_clauses: Vec<WhenClause>,
      else_clause: Option<ElseClause>,
    },
    group ExpressionGroup, QuantifiedExpressionGroup {
      // EXISTS (SELECT ...)
      ExistsExpression {
        subquery: Option<SubqueryExpression>,
      },
      // ANY (SELECT ...)
      AnyExpression {
        subquery: Option<SubqueryExpression>,
      },
      // SOME (SELECT ...)
      SomeExpression {
        subquery: Option<SubqueryExpression>,
      },
      // ALL (SELECT ...)
      AllExpression {
        subquery: Option<SubqueryExpression>,
      },
    }
    // (SELECT ...)
    #[group(ExpressionGroup, QueryGroup, TableExpressionGroup)]
    SubqueryExpression {
      query: Option<QueryGroup>,
    },
    // array[1]
    #[group(ExpressionGroup)]
    SubscriptExpression {
      operand: Option<ExpressionGroup>,
      index: Option<ExpressionGroup>,
    },
    // db.schema.table
    #[group(ExpressionGroup, NameReferenceGroup)]
    DotExpression {
      left: Option<ExpressionGroup>,
      right: Option<ExpressionGroup>,
    },
    // *
    #[group(ExpressionGroup, StarExpressionGroup)]
    StarExpression {
    },
    // table.*
    #[group(ExpressionGroup, StarExpressionGroup)]
    QualifiedStarExpression {
      qualifier: Option<NameReferenceGroup>,
    },
    // :: type cast
    #[group(ExpressionGroup)]
    TypeCastExpression {
      operand: Option<ExpressionGroup>,
      data_type: DataType,
    },
    // $1, $2 (Postgres positional parameter)
    #[group(ExpressionGroup)]
    PositionalParameter {
      parameter: Option<Parameter>,
    },
    // placeholder: ?, $1, :name
    #[group(ExpressionGroup)]
    PlaceholderExpression {
      question: Option<Question>,
      parameter: Option<Parameter>,
    },
    // x -> x + 1
    #[group(ExpressionGroup)]
    LambdaExpression {
      parameters: Vec<CanBeIdentifierGroup>,
      body: Option<ExpressionGroup>,
    },
    // [expr FOR x IN list IF cond]
    #[group(ExpressionGroup)]
    ListComprehensionExpression {
      body: Option<ExpressionGroup>,
    },
    // doc -> 'key'
    #[group(ExpressionGroup)]
    JsonAccessExpression {
      operand: Option<ExpressionGroup>,
      path: Option<ExpressionGroup>,
    },
    // doc ->> 'key'
    #[group(ExpressionGroup)]
    JsonAccessTextExpression {
      operand: Option<ExpressionGroup>,
      path: Option<ExpressionGroup>,
    },
    // (1, 2, 3)
    #[group(ExpressionGroup)]
    TupleExpression {
      items: Vec<ExpressionGroup>,
    },
    // ROW(1, 2)
    #[group(ExpressionGroup)]
    RowExpression {
      items: Vec<ExpressionGroup>,
    },
    // ARRAY[1, 2, 3]
    #[group(ExpressionGroup)]
    ArrayExpression {
      items: Vec<ExpressionGroup>,
    },
    // MAP { 'a': 1, 'b': 2 }
    #[group(ExpressionGroup)]
    MapExpression {
      items: Vec<ExpressionGroup>,
    },
    // STRUCT(1 AS a, 2 AS b)
    #[group(ExpressionGroup)]
    StructExpression {
      items: Vec<ExpressionGroup>,
    },
    // Complete JSON path: $.store.book[0].title
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathExpression {
      operand: Option<ExpressionGroup>,
      segments: Vec<JsonPathGroup>,
    },
    // $ (root)
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathRoot {
      dollar: Dollar,
    },
    // .key
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathKey {
      key: Option<CanBeIdentifierGroup>,
    },
    // ..key (recursive descent)
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathRecursive {
      key: Option<CanBeIdentifierGroup>,
    },
    // [index]
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathSubscript {
      index: Option<ExpressionGroup>,
    },
    // [start:end]
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathSlice {
      start: Option<ExpressionGroup>,
      end: Option<ExpressionGroup>,
    },
    // [*] or .*
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathWildcard {},
    // [?(expr)]
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathFilter {
      question: Option<Question>,
      condition: Option<ExpressionGroup>,
    },
    // [expr1, expr2]
    #[group(ExpressionGroup, JsonPathGroup)]
    JsonPathUnion {
      items: Vec<ExpressionGroup>,
    },

    // Expressions modified by a qualifier (keyword syntax)
    group ExpressionGroup, QualifiedExpressionGroup {
      // col ASC NULLS FIRST
      OrderedExpression {
        expression: Option<ExpressionGroup>,
        qualifier: Option<OrderByQualifier>,
      },
      // expr AS name
      AliasExpression {
        expression: Option<ExpressionGroup>,
        alias: Option<CanBeIdentifierGroup>,
      },
      // fn() FILTER (WHERE ...)
      FilterExpression {
        operand: Option<CallExpressionGroup>,
        where_clause: Option<WhereClause>,
      },
      // fn() WITHIN GROUP (ORDER BY ...)
      WithinGroupExpression {
        operand: Option<CallExpressionGroup>,
        order_by_clause: Option<OrderByClause>,
      },
      // _utf8 'hello' (charset introducer)
      IntroducerExpression {
        charset: Option<CanBeIdentifierGroup>,
        operand: Option<LiteralNodeGroup>,
      },
      // expr FORMAT JSON
      FormatExpression {
        operand: Option<ExpressionGroup>,
        format: Option<CanBeIdentifierGroup>,
      },
      // MATCH(col) AGAINST('text' IN BOOLEAN MODE)
      MatchAgainstExpression {
        columns: Vec<NameReferenceGroup>,
        against: Option<LiteralNodeGroup>,
      },
    }

    // Function invocations
    group ExpressionGroup, CallExpressionGroup {
      // fn(args) or EXTRACT(field FROM expr)
      CallExpression {
        function_reference: Option<NameReferenceGroup>,
        arguments: Vec<ExpressionGroup>,
      },
      // ROW_NUMBER() OVER (...)
      WindowCallExpression {
        function_reference: Option<NameReferenceGroup>,
        arguments: Vec<ExpressionGroup>,
        window_specification: Option<WindowSpecification>,
      },
    }

    // Special argument forms inside CallExpression
    group CallArgumentSpecialFormGroup {
      // EXTRACT(field FROM expr) arg form
      ExtractArgumentSpecialForm {
        field: Option<CanBeIdentifierGroup>,
        operand: Option<ExpressionGroup>,
      },
      // SUBSTRING(str FROM start FOR len) arg form
      SubstringArgumentSpecialForm {
        operand: Option<ExpressionGroup>,
        from_expr: Option<ExpressionGroup>,
        for_expr: Option<ExpressionGroup>,
      },
      // TRIM([LEADING|TRAILING|BOTH] [str] FROM expr) arg form
      TrimArgumentSpecialForm {
        trim_char: Option<ExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // POSITION(substr IN str) arg form
      PositionArgumentSpecialForm {
        substr: Option<ExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // CAST(expr AS type [FORMAT fmt]) / TRY_CAST / SAFE_CAST arg form
      CastArgumentSpecialForm {
        operand: Option<ExpressionGroup>,
        data_type: Option<DataType>,
        format: Option<FormatClause>,
      },
      // OVERLAY(str PLACING repl FROM pos [FOR len]) arg form
      OverlayArgumentSpecialForm {
        operand: Option<ExpressionGroup>,
        placing: Option<ExpressionGroup>,
        from_expr: Option<ExpressionGroup>,
        for_expr: Option<ExpressionGroup>,
      },
      // CONVERT(expr, type) or CONVERT(expr USING charset) arg form
      ConvertArgumentSpecialForm {
        operand: Option<ExpressionGroup>,
        data_type: Option<DataType>,
      },
    }

    // Literal values
    group ExpressionGroup, LiteralNodeGroup {
      // 42, 3.14
      NumberLiteral {
        token: Number,
      },
      // x'FF', X'FF' (SQLite blob literal)
      BlobLiteral {
        token: HexString,
      },
      // 'hello'
      StringLiteral {
        token: LiteralGroup,
      },
      // TRUE, FALSE
      BooleanLiteral {
      },
      // NULL
      NullLiteral {
      },
      // INTERVAL '1' DAY
      IntervalLiteral {
        value: Option<LiteralNodeGroup>,
        unit: Option<CanBeIdentifierGroup>,
      },
      // DATE '2024-01-01'
      DateLiteral {
        value: Option<StringLiteral>,
      },
      // TIME '12:30:00'
      TimeLiteral {
        value: Option<StringLiteral>,
      },
      // TIMESTAMP '2024-01-01 00:00:00'
      TimestampLiteral {
        value: Option<StringLiteral>,
      },
    }


    // Table expressions: produce a table, not a scalar value
    group ExpressionGroup, TableExpressionGroup {
      // ... JOIN ... ON ...
      JoinExpression {
        left: Option<TableExpressionGroup>,
        right: Option<TableExpressionGroup>,
        join_side: Option<JoinSideGroup>,
        join_kind: Option<JoinKindGroup>,
        join_method: Option<JoinMethodGroup>,
        join_clause: Option<JoinClauseGroup>,
      },
      // LATERAL (...) or LATERAL func(...)
      LateralExpression {
        subquery: Option<SubqueryExpression>,
        expression: Option<ExpressionGroup>,
      },
      // UNNEST(array)
      UnnestExpression {
        operand: Option<ExpressionGroup>,
      },
      // PIVOT (...)
      PivotExpression {
        table: Option<TableExpressionGroup>,
        pivot_clause: Option<PivotClause>,
      },
      // UNPIVOT (...)
      UnpivotExpression {
        table: Option<TableExpressionGroup>,
        unpivot_clause: Option<UnpivotClause>,
      },
      // TABLESAMPLE (10 PERCENT)
      TableSampleExpression {
        table: Option<TableExpressionGroup>,
        table_sample_clause: Option<TableSampleClause>,
      },
      // FOR SYSTEM_TIME ... (T-SQL)
      ForSystemTimeExpression {
        table: Option<TableExpressionGroup>,
        expressions: Vec<ExpressionGroup>,
      },
      // WITH (table_hint, ...) / WITH (col_def, ...) (T-SQL)
      TableWithExpression {
        table: Option<TableExpressionGroup>,
        with_property: Option<WithProperty>,
      },
      // USE/FORCE/IGNORE INDEX (...) (MySQL)
      IndexHintExpression {
        table: Option<TableExpressionGroup>,
        indexes: Vec<CanBeIdentifierGroup>,
      },
      // VERSIONS BETWEEN ... (Oracle)
      VersionsBetweenExpression {
        table: Option<TableExpressionGroup>,
        expression: Option<ExpressionGroup>,
      },
      // JSON_TABLE(doc, path COLUMNS (...))
      JsonTableExpression {},
      // CROSS APPLY / OUTER APPLY (SQL Server)
      ApplyExpression {
        left: Option<TableExpressionGroup>,
        subquery: Option<SubqueryExpression>,
      },
      // VALUES (1,2),(3,4) as table source
      ValuesExpression {
        values_clause: Option<ValuesClause>,
        order_by_clause: Option<OrderByClause>,
        limit_clause: Option<LimitClause>,
        offset_clause: Option<OffsetClause>,
      },
      // Wrapper around a table expression item (`FROM t`, `FROM generate_series(1, 5)`, `FROM (SELECT ...) AS s`)
      TableExpression {
        expression: Option<TableExpressionGroup>,
      },
      // MATCH_RECOGNIZE (...) (Oracle)
      MatchRecognizeExpression {
        table: Option<TableExpressionGroup>,
        partition_by_clause: Option<PartitionByClause>,
        order_by_clause: Option<OrderByClause>,
      },
      // table_func(...) WITH ORDINALITY (Postgres)
      TableOrdinalityExpression {
        table: Option<TableExpressionGroup>,
      },
      // table AS alias
      TableAliasExpression {
        table: Option<TableExpressionGroup>,
        alias: Option<CanBeIdentifierGroup>,
        columns: Vec<NameReferenceGroup>,
      },
      // [table expression] INDEXED BY ...
      IndexedByExpression {
        table: TableExpressionGroup, // Must be table or table alias
        not_keyword: KeywordNot,
        name: CanBeIdentifierGroup,
      }
    }

    // Set operations: combine query results
    group ExpressionGroup, SetOperationGroup, QueryGroup {
      // SELECT ... UNION SELECT ...
      UnionExpression {
        left: Option<QueryGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<QueryGroup>,
        order_by_clause: Option<OrderByClause>,
        limit_clause: Option<LimitClause>,
        offset_clause: Option<OffsetClause>,
        fetch_clause: Option<FetchClause>,
        for_update_clause: Option<ForUpdateClause>,
      },
      // SELECT ... INTERSECT SELECT ...
      IntersectExpression {
        left: Option<QueryGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<QueryGroup>,
        order_by_clause: Option<OrderByClause>,
        limit_clause: Option<LimitClause>,
        offset_clause: Option<OffsetClause>,
        fetch_clause: Option<FetchClause>,
        for_update_clause: Option<ForUpdateClause>,
      },
      // SELECT ... EXCEPT SELECT ...
      ExceptExpression {
        left: Option<QueryGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<QueryGroup>,
        order_by_clause: Option<OrderByClause>,
        limit_clause: Option<LimitClause>,
        offset_clause: Option<OffsetClause>,
        fetch_clause: Option<FetchClause>,
        for_update_clause: Option<ForUpdateClause>,
      },
    }

    // col INT NOT NULL
    ColumnDefinition {
      name: Option<CanBeIdentifierGroup>,
      data_type: Option<DataType>,
      constraints: Vec<ColumnConstraintGroup>,
    },
    // INT, VARCHAR(255), schema.my_type, ARRAY<INT>, STRUCT<a INT>
    DataType {
      parts: Vec<CanBeIdentifierGroup>,
      data_type_parameter: Option<DataTypeParameter>,
      type_arguments: Vec<DataType>,
      fields: Vec<ColumnDefinition>,
    },
    // INT(11), DECIMAL(10, 2) - type parameters
    DataTypeParameter {
      parameters: Vec<LiteralNodeGroup>,
    },
    // INDEX idx_name (col1, col2)
    #[group(TableIndexGroup)]
    IndexDefinition {
      name: Option<CanBeIdentifierGroup>,
      columns: Vec<OrderedExpression>,
    },

    // CONSTRAINT name (or inline MySQL constraint name)
    ConstraintName {
      name: Option<CanBeIdentifierGroup>,
    },
    // ON DELETE CASCADE | RESTRICT | SET NULL [(cols)] | SET DEFAULT [(cols)] | NO ACTION
    OnDeleteAction {
      action: Option<ConflictActionKeywordGroup>,
      columns: Vec<OrderedExpression>,
    },
    // ON UPDATE CASCADE | RESTRICT | SET NULL [(cols)] | SET DEFAULT [(cols)] | NO ACTION
    OnUpdateAction {
      action: Option<ConflictActionKeywordGroup>,
      columns: Vec<OrderedExpression>,
    },

    // Column-level and table-level constraints
    group ColumnConstraintGroup {
      // PRIMARY KEY (id)
      PrimaryKeyConstraint {
        constraint_name: Option<ConstraintName>,
        columns: Vec<OrderedExpression>,
      },
      // FOREIGN KEY (col) REFERENCES ...
      ForeignKeyConstraint {
        constraint_name: Option<ConstraintName>,
        columns: Vec<OrderedExpression>,
        references_constraint: Option<ReferencesConstraint>,
      },
      // UNIQUE (col)
      UniqueConstraint {
        constraint_name: Option<ConstraintName>,
        columns: Vec<OrderedExpression>,
      },
      // CHECK (expr)
      CheckConstraint {
        constraint_name: Option<ConstraintName>,
        condition: Option<ExpressionGroup>,
      },
      // NOT NULL
      NotNullConstraint {
        constraint_name: Option<ConstraintName>,
      },
      // NULL
      NullConstraint {
        constraint_name: Option<ConstraintName>,
      },
      // DEFAULT expr
      DefaultConstraint {
        constraint_name: Option<ConstraintName>,
        value: Option<ExpressionGroup>,
      },
      // AUTO_INCREMENT / AUTOINCREMENT / SERIAL
      AutoIncrementConstraint {
        constraint_name: Option<ConstraintName>,
      },
      // GENERATED ALWAYS AS (expr) STORED/VIRTUAL
      GeneratedExpressionConstraint {
        constraint_name: Option<ConstraintName>,
        mode: Option<GeneratedModeKeywordGroup>,
        value: Option<ExpressionGroup>,
        storage: Option<GeneratedStorageKeywordGroup>,
      },
      // GENERATED ALWAYS AS IDENTITY
      GeneratedIdentityConstraint {
        constraint_name: Option<ConstraintName>,
        mode: Option<GeneratedModeKeywordGroup>,
        on_null: Option<KeywordNull>,
        options: Option<ExpressionGroup>,
      },
      // GENERATED ALWAYS AS ROW START / END [HIDDEN]
      GeneratedRowEventConstraint {
        constraint_name: Option<ConstraintName>,
        mode: Option<GeneratedModeKeywordGroup>,
        boundary: Option<GeneratedEventBoundaryKeywordGroup>,
      },
      // COMMENT 'text'
      CommentConstraint {
        constraint_name: Option<ConstraintName>,
        value: Option<LiteralNodeGroup>,
      },
      // COLLATE utf8
      CollateConstraint {
        constraint_name: Option<ConstraintName>,
        collation: Option<CanBeIdentifierGroup>,
      },
      // REFERENCES table(col) ON DELETE CASCADE
      ReferencesConstraint {
        constraint_name: Option<ConstraintName>,
        table: Option<NameReferenceGroup>,
        columns: Vec<OrderedExpression>,
        on_delete: Option<OnDeleteAction>,
        on_update: Option<OnUpdateAction>,
      },
      // ON UPDATE CURRENT_TIMESTAMP
      OnUpdateConstraint {
        constraint_name: Option<ConstraintName>,
        value: Option<ExpressionGroup>,
      },
      // CHARACTER SET utf8
      CharacterSetConstraint {
        constraint_name: Option<ConstraintName>,
        charset: Option<CanBeIdentifierGroup>,
      },
      // ENCODING AUTO
      EncodingConstraint {
        constraint_name: Option<ConstraintName>,
        encoding: Option<CanBeIdentifierGroup>,
      },
      // INVISIBLE / VISIBLE
      VisibilityConstraint {
        constraint_name: Option<ConstraintName>,
        visibility: Option<VisibilityKeywordGroup>,
      },
      // EXCLUDE USING method (...)
      ExcludeConstraint {
        constraint_name: Option<ConstraintName>,
        method: Option<CanBeIdentifierGroup>,
        value: Option<ExpressionGroup>,
      },
    }

    // Table-level properties
    group TablePropertyGroup {
      // ENGINE = InnoDB
      EngineProperty {
        value: Option<CanBeIdentifierGroup>,
      },
      // CHARACTER SET = utf8mb4
      CharacterSetProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // COLLATE = utf8mb4_unicode_ci
      CollateProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // AUTO_INCREMENT = 1000
      AutoIncrementProperty {
        value: Option<LiteralNodeGroup>,
      },
      // COMMENT = 'text'
      CommentProperty {
        value: Option<LiteralNodeGroup>,
      },
      // ROW_FORMAT = DYNAMIC
      RowFormatProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // TABLESPACE ts_name
      TablespaceProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // PARTITION BY ...
      PartitionByProperty {
        expressions: Vec<ExpressionGroup>,
      },
      // CLUSTER BY (col)
      ClusterByProperty {
        expressions: Vec<ExpressionGroup>,
      },
      // DISTRIBUTED BY (col)
      DistributedByProperty {
        expressions: Vec<ExpressionGroup>,
      },
      // SORT BY (col)
      SortByProperty {
        expressions: Vec<ExpressionGroup>,
      },
      // STORED AS PARQUET
      StoredAsProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // CLUSTERED BY (cols) [SORTED BY (cols)] INTO N BUCKETS
      ClusteredByProperty {
        columns: Vec<NameReferenceGroup>,
      },
      // SKEWED BY (cols) ON (values) [STORED AS DIRECTORIES]
      SkewedByProperty {
        columns: Vec<NameReferenceGroup>,
      },
      // INPUTFORMAT 'class' OUTPUTFORMAT 'class'
      InputformatProperty {
        input_format: Option<LiteralNodeGroup>,
        output_format: Option<LiteralNodeGroup>,
      },
      // LOCATION '/path'
      LocationProperty {
        value: Option<LiteralNodeGroup>,
      },
      // TBLPROPERTIES ('key'='val')
      TablePropertiesProperty {
        value: Option<ExpressionGroup>,
      },
      // WITH (option = val)
      WithProperty {
        value: Option<ExpressionGroup>,
      },
      // OPTIONS (key = val)
      #[group(ColumnConstraintGroup)]
      OptionsProperty {
        value: Option<ExpressionGroup>,
      },
      // ON COMMIT PRESERVE ROWS | DELETE ROWS | DROP
      OnCommitProperty {
        action: Option<OnCommitActionKeywordGroup>,
      },
      // INHERITS (parent1, parent2)
      InheritsProperty {
        tables: Vec<NameReferenceGroup>,
      },
      // USING method
      UsingProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // WITHOUT ROWID
      WithoutRowidProperty {},
      // STRICT
      StrictProperty {},
      // FOR VALUES ... | DEFAULT (PostgreSQL partition bound)
      PartitionBoundProperty {
        kind: Option<PartitionBoundKindKeywordGroup>,
        expressions: Vec<ExpressionGroup>,
      },
    }

  // Grouping modifiers for GROUP BY
  group GroupingModifierGroup {
    // GROUPING SETS ((a), (b))
    GroupingSets {
      sets: Vec<ExpressionGroup>,
    },
    // CUBE(a, b)
    Cube {
      expressions: Vec<ExpressionGroup>,
    },
    // ROLLUP(a, b)
    Rollup {
      expressions: Vec<ExpressionGroup>,
    },
  }

  // Structural modifiers attached to expressions
  group QualifierGroup {
    // OVER (PARTITION BY a ORDER BY b ...)
    WindowSpecification {
      window_name: Option<CanBeIdentifierGroup>,
      partition_by_clause: Option<PartitionByClause>,
      order_by_clause: Option<OrderByClause>,
      window_frame: Option<WindowFrame>,
    },
    // ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
    WindowFrame {
      unit: Option<CanBeIdentifierGroup>,
      start_bound: Option<WindowFrameBound>,
      end_bound: Option<WindowFrameBound>,
      window_exclude: Option<WindowExclude>,
    },
    // UNBOUNDED PRECEDING, CURRENT ROW, 5 FOLLOWING
    WindowFrameBound {
      value: Option<ExpressionGroup>,
      keyword: Option<WindowFrameBoundKeywordGroup>,
    },
    // EXCLUDE CURRENT ROW / EXCLUDE GROUP / EXCLUDE TIES / EXCLUDE NO OTHERS
    WindowExclude {
      keyword: Option<WindowExcludeKeywordGroup>,
    },
    // ASC NULLS FIRST
    OrderByQualifier {
      order: Option<OrderKeywordGroup>,
      nulls_order: Option<NullsOrderKeywordGroup>,
    },
    // DISTINCT / ALL modifier on function args
    SetQuantifier {
      quantifier: Option<SetQuantifierKeywordGroup>,
      on_expressions: Vec<ExpressionGroup>,
    },
  }

  // command string after SHOW/EXPLAIN
  CommandNode,

  // Error recovery
  #[group(ErrorGroup)]
  ErrorNode,
}
}
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::types::TextRange;
  use crate::types::syntax::ast::syntax::SyntaxTreeBuilder;

  /// Cast root to typed node and access children
  #[test]
  fn select_statement_typed_access() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node();
    builder.start_node();
    builder.push_token(
      OreqlSyntaxKind::KeywordSelect,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 6,
      },
    );
    builder.finish_node(OreqlSyntaxKind::SelectClause);
    builder.start_node();
    builder.push_token(
      OreqlSyntaxKind::KeywordFrom,
      TextRange {
        start_byte_offset: 7,
        end_byte_offset: 11,
      },
    );
    builder.finish_node(OreqlSyntaxKind::FromClause);
    builder.start_node();
    builder.push_token(
      OreqlSyntaxKind::KeywordWhere,
      TextRange {
        start_byte_offset: 14,
        end_byte_offset: 19,
      },
    );
    builder.finish_node(OreqlSyntaxKind::WhereClause);
    builder.finish_node(OreqlSyntaxKind::SelectStatement);
    let tree = builder.finish();

    let root = tree.root();
    let select = SelectStatement::cast(root).unwrap();

    assert!(select.select_clause().is_some());
    assert!(select.from_clause().is_some());
    assert!(select.where_clause().is_some());
    assert!(select.having_clause().is_none());
  }

  /// Cast fails for wrong kind
  #[test]
  fn cast_wrong_kind_returns_none() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node();
    builder.finish_node(OreqlSyntaxKind::InsertStatement);
    let tree = builder.finish();

    let root = tree.root();
    assert!(SelectStatement::cast(root).is_none());
    assert!(InsertStatement::cast(root).is_some());
  }

  /// Group node casts using predicate
  #[test]
  fn group_node_cast() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node();
    builder.finish_node(OreqlSyntaxKind::SelectStatement);
    let tree = builder.finish();

    let root = tree.root();
    assert!(StatementGroup::cast(root).is_some());
    assert!(DmlStatementGroup::cast(root).is_some());
    assert!(ExpressionGroup::cast(root).is_none());
  }
}
