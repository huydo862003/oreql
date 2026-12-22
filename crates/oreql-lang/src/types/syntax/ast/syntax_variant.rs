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
    //
    Dot,
    // ..
    DDot,
    //
    #[group(MaybeStatementDelimiterGroup)]
    Semicolon,
    // Dynamic statement delimiter (e.g `//` after `DELIMITER //`)
    #[group(MaybeStatementDelimiterGroup)]
    CustomStatementDelimiter,
    // Batch delimiter (e.g `GO` in T-SQL)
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
    // ==
    #[group(ComparatorSingleOperatorGroup)]
    DEq,
    // !=
    #[group(ComparatorSingleOperatorGroup)]
    Neq,
    // <>
    #[group(ComparatorSingleOperatorGroup)]
    LtGt,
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
    // BOOLEAN
    KeywordBoolean,
    // BOOL
    KeywordBool,
    // TINYINT
    KeywordTinyint,
    // INT1
    KeywordInt1,
    // BYTE
    KeywordByte,
    // SMALLINT
    KeywordSmallint,
    // INT2
    KeywordInt2,
    // INT16
    KeywordInt16,
    // SHORT
    KeywordShort,
    // MEDIUMINT
    KeywordMediumint,
    // INT
    KeywordInt,
    // INT4
    KeywordInt4,
    // INT32
    KeywordInt32,
    // INTEGER
    KeywordInteger,
    // BIGINT
    KeywordBigint,
    // INT8
    KeywordInt8,
    // INT64
    KeywordInt64,
    // LONG
    KeywordLong,
    // INT128
    KeywordInt128,
    // HUGEINT
    KeywordHugeint,
    // INT256
    KeywordInt256,
    // UINT
    KeywordUint,
    // UINTEGER
    KeywordUinteger,
    // UINT128
    KeywordUint128,
    // UHUGEINT
    KeywordUhugeint,
    // UINT256
    KeywordUint256,
    // FLOAT
    KeywordFloat,
    // FLOAT4
    KeywordFloat4,
    // REAL
    KeywordReal,
    // FLOAT8
    KeywordFloat8,
    // DOUBLE
    KeywordDouble,
    // DOUBLE PRECISION
    KeywordDoublePrecision,
    // DECIMAL
    KeywordDecimal,
    // DEC
    KeywordDec,
    // NUMBER
    KeywordNumber,
    // FIXED
    KeywordFixed,
    // NUMERIC
    KeywordNumeric,
    // BIGDECIMAL
    KeywordBigdecimal,
    // BIGNUMERIC
    KeywordBignumeric,
    // CHAR
    KeywordChar,
    // CHARACTER
    KeywordCharacter,
    // NCHAR
    KeywordNchar,
    // VARCHAR
    KeywordVarchar,
    // VARCHAR2
    KeywordVarchar2,
    // CHAR VARYING
    KeywordCharVarying,
    // CHARACTER VARYING
    KeywordCharacterVarying,
    // NVARCHAR
    KeywordNvarchar,
    // NVARCHAR2
    KeywordNvarchar2,
    // TEXT
    KeywordText,
    // CLOB
    KeywordClob,
    // LONGVARCHAR
    KeywordLongvarchar,
    // STRING
    KeywordString,
    // STR
    KeywordStr,
    // BINARY
    KeywordBinary,
    // VARBINARY
    KeywordVarbinary,
    // BYTEA
    KeywordBytea,
    // JSON
    KeywordJson,
    // JSONB
    KeywordJsonb,
    // DATE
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
    // TIMESTAMP_LTZ
    KeywordTimestampLtz,
    // TIMESTAMPNTZ
    KeywordTimestampntz,
    // TIMESTAMP_NTZ
    KeywordTimestampNtz,
    // TIMESTAMP_NTZ_NANOS
    KeywordTimestampNtzNanos,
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
    // SPHERICALGEOGRAPHY
    KeywordSphericalgeography,
    // HSTORE
    KeywordHstore,
    // INET
    KeywordInet,
    // ENUM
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
    // UNIQUEIDENTIFIER
    KeywordUniqueidentifier,
    // DATETIMEOFFSET
    KeywordDatetimeoffset,
    // HIERARCHYID
    KeywordHierarchyid,
    // NTEXT
    KeywordNtext,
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
    // NAME
    KeywordName,
    // TDIGEST
    KeywordTdigest,
    // VARBYTE
    KeywordVarbyte,
    // LIST
    KeywordList,
    // LOWCARDINALITY
    KeywordLowcardinality,
    // NESTED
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
    KeywordNullable,
    // VECTOR
    KeywordVector,
    // SUPER
    KeywordSuper,
    // VOID
    KeywordVoid,
    // BYTES
    KeywordBytes,
    // UINT8
    KeywordUint8,
    // UINT16
    KeywordUint16,
    // UINT32
    KeywordUint32,
    // UINT64
    KeywordUint64,
    // FLOAT32
    KeywordFloat32,
    // FLOAT64
    KeywordFloat64,
    // BFLOAT16
    KeywordBfloat16,
    // TUPLE
    KeywordTuple,
    // BYTEINT
    KeywordByteint,
    // TIMESTAMP_TZ
    KeywordTimestampTz,
    // HYPERLOGLOG
    KeywordHyperloglog,
    // P4HYPERLOGLOG
    KeywordP4hyperloglog,
    // QDIGEST
    KeywordQdigest,
  }

  // SQL language keywords
  //
  // WARNING: multi-word keywords (e.g KeywordGroupBy, KeywordOrderBy) have a text span that includes the whitespace between words, so the token may contain trivia (spaces, tabs)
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
    #[group(CanBeIdentifierGroup, LockModeNameKeywordGroup)]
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
    // ANTI
    KeywordAnti,
    // ANY
    #[group(QuantifierKeywordGroup)]
    KeywordAny,
    // APPLY
    #[group(CanBeIdentifierGroup)]
    KeywordApply,
    // APPEND
    #[group(CanBeIdentifierGroup)]
    KeywordAppend,
    // AS
    KeywordAs,
    // TIME ZONE
    #[group(CanBeIdentifierGroup)]
    KeywordTimeZone,
    // ASC
    #[group(OrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordAsc,
    // ASOF
    #[group(CanBeIdentifierGroup, JoinMethodGroup)]
    KeywordAsof,
    // AUTO
    #[group(CanBeIdentifierGroup)]
    KeywordAuto,
    // AUTO_INCREMENT
    #[group(CanBeIdentifierGroup)]
    KeywordAutoIncrement,
    // AUTOINCREMENT
    KeywordAutoincrement,
    // AUTHORIZATION
    #[group(CanBeIdentifierGroup)]
    KeywordAuthorization,
    // BACKWARD
    #[group(CanBeIdentifierGroup)]
    KeywordBackward,
    // BEGIN
    #[group(TclKeywordGroup, CanBeIdentifierGroup)]
    KeywordBegin,
    // BERNOULLI
    KeywordBernoulli,
    // BETWEEN
    KeywordBetween,
    // BOTH
    #[group(TrimPositionKeywordGroup)]
    KeywordBoth,
    // BINDING
    #[group(CanBeIdentifierGroup)]
    KeywordBinding,
    // BOOST
    #[group(CanBeIdentifierGroup)]
    KeywordBoost,
    // BY
    #[group(CanBeIdentifierGroup)]
    KeywordBy,
    // CATALOG
    #[group(CanBeIdentifierGroup)]
    KeywordCatalog,
    // CHARACTERISTICS
    #[group(CanBeIdentifierGroup)]
    KeywordCharacteristics,
    // CACHE
    #[group(BooleanOptionKeywordGroup, CanBeIdentifierGroup)]
    KeywordCache,
    // CASE
    #[group(CanBeIdentifierGroup)]
    KeywordCase,
    // CASCADE
    #[group(ConflictActionKeywordGroup, DropBehaviorKeywordGroup)]
    KeywordCascade,
    // RESTRICT
    #[group(ConflictActionKeywordGroup, DropBehaviorKeywordGroup)]
    KeywordRestrict,
    // CAST
    KeywordCast,
    // CHARACTER SET
    KeywordCharacterSet,
    // CHECK
    KeywordCheck,
    // BIN BY
    KeywordBinBy,
    // CLUSTER BY
    KeywordClusterBy,
    // COLLECTION
    #[group(CanBeIdentifierGroup)]
    KeywordCollection,
    // COLLATE
    #[group(CanBeIdentifierGroup, SingleOperatorGroup)]
    KeywordCollate,
    // COLLATION
    #[group(CanBeIdentifierGroup)]
    KeywordCollation,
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
    // CONTINUE
    #[group(CanBeIdentifierGroup)]
    KeywordContinue,
    // CONFLICT
    #[group(CanBeIdentifierGroup)]
    KeywordConflict,
    // CONNECT
    #[group(CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordConnect,
    // CONNECTION
    #[group(CanBeIdentifierGroup)]
    KeywordConnection,
    // CONNECT BY
    KeywordConnectBy,
    // COMPRESS
    #[group(CanBeIdentifierGroup)]
    KeywordCompress,
    // NOCOMPRESS
    #[group(CanBeIdentifierGroup)]
    KeywordNocompress,
    // COMPOUND
    #[group(CanBeIdentifierGroup)]
    KeywordCompound,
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
    // CORRESPONDING - ISO SQL F301 set operation column matching by name
    #[group(CanBeIdentifierGroup)]
    KeywordCorresponding,
    // CONTAINS SQL (MySQL function characteristic, e.g `CONTAINS SQL`)
    #[group(CanBeIdentifierGroup)]
    KeywordContainsSql,
    // DATA
    KeywordData,
    // DETERMINISTIC (MySQL function characteristic)
    #[group(CanBeIdentifierGroup)]
    KeywordDeterministic,
    // DATABASE
    #[group(CanBeIdentifierGroup)]
    KeywordDatabase,
    // DATABASES
    #[group(CanBeIdentifierGroup)]
    KeywordDatabases,
    // DEALLOCATE
    #[group(CanBeIdentifierGroup)]
    KeywordDeallocate,
    // DATASHARE
    #[group(CanBeIdentifierGroup)]
    // DATA_RETENTION_TIME_IN_DAYS
    #[group(CanBeIdentifierGroup)]
    KeywordDataRetentionTimeInDays,
    KeywordDatashare,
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
    // DELETING (Snowflake incremental INSERT ... DELETING WHERE ...)
    #[group(CanBeIdentifierGroup)]
    KeywordDeleting,
    // DESC
    #[group(OrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordDesc,
    // DESCRIBE
    #[group(CanBeIdentifierGroup)]
    KeywordDescribe,
    // DIAGNOSTICS
    #[group(CanBeIdentifierGroup)]
    KeywordDiagnostics,
    // DISCONNECT
    #[group(CanBeIdentifierGroup)]
    KeywordDisconnect,
    // DISCARD
    #[group(CanBeIdentifierGroup)]
    KeywordDiscard,
    // DELIMITED
    #[group(CanBeIdentifierGroup)]
    KeywordDelimited,
    // DISTINCT
    #[group(SetQuantifierKeywordGroup)]
    KeywordDistinct,
    // DISTRIBUTED BY
    KeywordDistributedBy,
    // DISTKEY
    #[group(CanBeIdentifierGroup)]
    KeywordDistkey,
    // DISTSTYLE
    #[group(CanBeIdentifierGroup)]
    KeywordDiststyle,
    // DISTRIBUTE BY
    KeywordDistributeBy,
    // DIRECTORIES
    #[group(CanBeIdentifierGroup)]
    KeywordDirectories,
    // DIV
    #[group(CanBeIdentifierGroup)]
    KeywordDiv,
    // DUPLICATES
    #[group(CanBeIdentifierGroup)]
    KeywordDuplicates,
    // DROP
    #[group(DdlKeywordGroup, OnCommitActionKeywordGroup)]
    KeywordDrop,
    // DYNAMIC
    #[group(CanBeIdentifierGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordDynamic,
    // EACH
    #[group(CanBeIdentifierGroup)]
    KeywordEach,
    // EDITIONABLE (Oracle: marks an object as editionable)
    #[group(CanBeIdentifierGroup)]
    KeywordEditionable,
    // NONEDITIONABLE (Oracle: marks an object as non-editionable)
    #[group(CanBeIdentifierGroup)]
    KeywordNoneditionable,
    // ELSE
    KeywordElse,
    // ENCODE
    #[group(CanBeIdentifierGroup)]
    KeywordEncode,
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
    #[group(CanBeIdentifierGroup, LockModeNameKeywordGroup)]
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
    // CHECKSUM
    #[group(CanBeIdentifierGroup)]
    KeywordChecksum,
    // RELOAD
    #[group(CanBeIdentifierGroup)]
    KeywordReload,
    // SAMPLE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordSample,
    // SAVE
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
    // NOLOCK
    #[group(CanBeIdentifierGroup)]
    KeywordNolock,
    // ANSI_NULLS
    #[group(CanBeIdentifierGroup)]
    KeywordAnsiNulls,
    // XACT_ABORT
    #[group(CanBeIdentifierGroup)]
    KeywordXactAbort,
    // QUOTED_IDENTIFIER
    #[group(CanBeIdentifierGroup)]
    KeywordQuotedIdentifier,
    // QUOTA
    #[group(CanBeIdentifierGroup)]
    KeywordQuota,
    // IDENTITY_INSERT
    #[group(CanBeIdentifierGroup)]
    KeywordIdentityInsert,
    // ASSERTION
    #[group(CanBeIdentifierGroup)]
    KeywordAssertion,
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
    // SYMMETRIC
    #[group(CanBeIdentifierGroup)]
    KeywordSymmetric,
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
    // SLAVE
    #[group(CanBeIdentifierGroup)]
    KeywordSlave,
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
    // CLOSE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordClose,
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
    // RECLUSTER
    #[group(CanBeIdentifierGroup)]
    KeywordRecluster,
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
    // UNSIGNED
    #[group(CanBeIdentifierGroup)]
    KeywordUnsigned,
    // ZEROFILL
    #[group(CanBeIdentifierGroup)]
    KeywordZerofill,
    // MASKED
    #[group(CanBeIdentifierGroup)]
    KeywordMasked,
    // TEXTIMAGE_ON
    #[group(CanBeIdentifierGroup)]
    KeywordTextimageOn,
    // FILESTREAM_ON
    #[group(CanBeIdentifierGroup)]
    KeywordFilestreamOn,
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
    // EXPRESSION
    #[group(CanBeIdentifierGroup)]
    KeywordExpression,
    // EXTRACT
    #[group(CanBeIdentifierGroup)]
    KeywordExtract,
    // EXTENSION (Postgres CREATE/DROP EXTENSION)
    #[group(CanBeIdentifierGroup)]
    KeywordExtension,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    // EXTERNAL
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
    // FSCK (Databricks)
    #[group(CanBeIdentifierGroup)]
    KeywordFsck,
    // GENERATE (Databricks)
    #[group(CanBeIdentifierGroup)]
    KeywordGenerate,
    // BLOOMFILTER (Databricks)
    #[group(CanBeIdentifierGroup)]
    KeywordBloomfilter,
    // FIRST
    #[group(NullsOrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordFirst,
    // (+)
    OuterJoinPlus,
    // FLASHBACK
    #[group(CanBeIdentifierGroup)]
    KeywordFlashback,
    // SHUTDOWN (Oracle DBA command)
    #[group(CanBeIdentifierGroup)]
    KeywordShutdown,
    // STARTUP (Oracle DBA command)
    #[group(CanBeIdentifierGroup)]
    KeywordStartup,
    // BLOCKCHAIN (Oracle BLOCKCHAIN TABLE)
    #[group(CanBeIdentifierGroup)]
    KeywordBlockchain,
    // ILM (Oracle Automatic Data Optimization)
    #[group(CanBeIdentifierGroup)]
    KeywordIlm,
    // RESERVABLE (Oracle application container column option)
    #[group(CanBeIdentifierGroup)]
    KeywordReservable,
    // ANNOTATIONS (Oracle 23c object annotations)
    #[group(CanBeIdentifierGroup)]
    KeywordAnnotations,
    // INDEXTYPE (Oracle domain index type clause)
    #[group(CanBeIdentifierGroup)]
    KeywordIndextype,
    // PARTITIONSET (Oracle sharded table)
    #[group(CanBeIdentifierGroup)]
    KeywordPartitionset,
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
    // COMPILE
    #[group(CanBeIdentifierGroup)]
    KeywordCompile,
    // NOVALIDATE
    #[group(CanBeIdentifierGroup)]
    KeywordNovalidate,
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
    // FLUSH
    #[group(CanBeIdentifierGroup)]
    KeywordFlush,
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
    // OUTFILE
    #[group(CanBeIdentifierGroup)]
    KeywordOutfile,
    // DUMPFILE
    #[group(CanBeIdentifierGroup)]
    KeywordDumpfile,
    // FROM
    #[group(DmlKeywordGroup, PartitionBoundKindKeywordGroup)]
    KeywordFrom,
    // FULL
    #[group(CanBeIdentifierGroup, JoinSideGroup, FkMatchKeywordGroup)]
    KeywordFull,
    // FUNCTION
    KeywordFunction,
    #[group(CanBeIdentifierGroup)]
    // FUNCTIONS
    KeywordFunctions,
    // GLOB
    KeywordGlob,
    // ~~~
    KeywordTTilde,
    // GLOBAL
    #[group(TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup, CanBeIdentifierGroup)]
    KeywordGlobal,
    // GRAPH
    #[group(CanBeIdentifierGroup)]
    KeywordGraph,
    // GRAPH_ELEMENT
    #[group(CanBeIdentifierGroup)]
    KeywordGraphElement,
    // GRAPH_PATH
    #[group(CanBeIdentifierGroup)]
    KeywordGraphPath,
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
    // GROUP (standalone, as in ALTER GROUP / CREATE GROUP)
    #[group(CanBeIdentifierGroup)]
    KeywordGroupOf,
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
    // ~~*
    KeywordDTildeStar,
    // IN
    #[group(PartitionBoundKindKeywordGroup, ParameterModeKeywordGroup)]
    KeywordIn,
    // INDEX
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordIndex,
    // INDEXED BY
    KeywordIndexedBy,
    // NOT INDEXED
    KeywordNotIndexed,
    // INNER
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordInner,
    // INSERT
    #[group(DmlKeywordGroup, MergeActionKeywordGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
    KeywordInsert,
    // INTERLEAVED
    #[group(CanBeIdentifierGroup)]
    KeywordInterleaved,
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
    // INSTALL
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
    // LAMBDA
    KeywordLambda,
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
    // LIBRARY
    #[group(CanBeIdentifierGroup)]
    KeywordLibrary,
    // LIKE
    KeywordLike,
    // ~~
    KeywordDTilde,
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
    // MACRO
    #[group(CanBeIdentifierGroup)]
    KeywordMacro,
    // MATCH
    KeywordMatch,
    // MATCH_CONDITION (Snowflake ASOF JOIN)
    #[group(CanBeIdentifierGroup)]
    KeywordMatchCondition,
    // MATCHED
    KeywordMatched,
    // MASKING
    #[group(CanBeIdentifierGroup)]
    KeywordMasking,
    // MATERIALIZED
    KeywordMaterialized,
    // MERGE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup)]
    KeywordMerge,
    // MINUS (Oracle set operator, synonym for EXCEPT)
    #[group(CanBeIdentifierGroup)]
    KeywordMinus,
    // MODE
    #[group(CanBeIdentifierGroup)]
    KeywordMode,
    // MOD
    #[group(CanBeIdentifierGroup)]
    KeywordMod,
    // MSCK
    #[group(CanBeIdentifierGroup)]
    KeywordMsck,
    // NAMES
    #[group(CanBeIdentifierGroup)]
    KeywordNames,
    // NEAREST (Trino nearest join qualifier)
    #[group(CanBeIdentifierGroup)]
    KeywordNearest,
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
    // NOT
    KeywordNot,
    // NOWAIT
    #[group(CanBeIdentifierGroup)]
    KeywordNowait,
    // NOTHING
    #[group(CanBeIdentifierGroup, MergeActionKeywordGroup, OnConflictActionKeywordGroup)]
    KeywordNothing,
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
    // OPTIMIZE
    #[group(CanBeIdentifierGroup)]
    KeywordOptimize,
    // OPTION
    #[group(CanBeIdentifierGroup)]
    KeywordOption,
    // OIDS
    #[group(CanBeIdentifierGroup)]
    KeywordOids,
    // OWNER
    #[group(CanBeIdentifierGroup)]
    KeywordOwner,
    // OR
    KeywordOr,
    // ORDER BY
    KeywordOrderBy,
    // ORDER SIBLINGS BY
    KeywordOrderSiblingsBy,
    // ORDINALITY
    #[group(CanBeIdentifierGroup)]
    KeywordOrdinality,
    // OTHERS
    #[group(CanBeIdentifierGroup)]
    KeywordOthers,
    // OUT
    #[group(ParameterModeKeywordGroup)]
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
    // PARTIAL
    #[group(CanBeIdentifierGroup, FkMatchKeywordGroup)]
    KeywordPartial,
    // PARTITION
    #[group(CanBeIdentifierGroup)]
    KeywordPartition,
    // PARTITION BY
    KeywordPartitionBy,
    // PARTITIONED BY
    KeywordPartitionedBy,
    // PARTITIONED_BY
    KeywordPartitionedByUnderscore,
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
    // PREPARE
    #[group(CanBeIdentifierGroup)]
    KeywordPrepare,
    // PRIMARY KEY
    KeywordPrimaryKey,
    // PRIOR
    #[group(CanBeIdentifierGroup)]
    KeywordPrior,
    // PROCEDURE
    #[group(CanBeIdentifierGroup)]
    KeywordProcedure,
    #[group(CanBeIdentifierGroup)]
    // PROCEDURES
    KeywordProcedures,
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
    // READ
    #[group(CanBeIdentifierGroup)]
    KeywordRead,
    // READONLY
    #[group(CanBeIdentifierGroup)]
    KeywordReadonly,
    // WRITE
    #[group(CanBeIdentifierGroup)]
    KeywordWrite,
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
    // REORG (Databricks)
    #[group(CanBeIdentifierGroup)]
    KeywordReorg,
    // REFERENCING
    #[group(CanBeIdentifierGroup)]
    KeywordReferencing,
    // RENAME
    #[group(DdlKeywordGroup, CanBeIdentifierGroup)]
    KeywordRename,
    // RESET
    KeywordReset,
    // RESERVOIR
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
    #[group(CanBeIdentifierGroup)]
    // REGEXP
    KeywordRegexp,
    // ROLLBACK
    #[group(TclKeywordGroup, InsertOrConflictActionGroup)]
    KeywordRollback,
    // ROLLUP
    #[group(CanBeIdentifierGroup)]
    KeywordRollup,
    // ROW
    #[group(CanBeIdentifierGroup, LockModeNameKeywordGroup, TableSampleUnitKeywordGroup, TriggerForEachKeywordGroup)]
    KeywordRow,
    // ROWS
    #[group(CanBeIdentifierGroup, TableSampleUnitKeywordGroup)]
    KeywordRows,
    // ROW FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordRowFormat,
    // ROW_FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordRowFormatUnderscore,
    // SCHEMA
    #[group(CanBeIdentifierGroup)]
    KeywordSchema,
    #[group(CanBeIdentifierGroup)]
    // SCHEMAS
    KeywordSchemas,
    // SIGNAL
    #[group(CanBeIdentifierGroup)]
    KeywordSignal,
    // RESIGNAL
    #[group(CanBeIdentifierGroup)]
    KeywordResignal,
    // SELECT
    #[group(DmlKeywordGroup, PrivilegeKeywordGroup)]
    KeywordSelect,
    // SEMI
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordSemi,
    // SIMILAR
    KeywordSimilar,
    // SIMPLE
    #[group(CanBeIdentifierGroup, FkMatchKeywordGroup)]
    KeywordSimple,
    // SEQUENCE
    KeywordSequence,
    #[group(CanBeIdentifierGroup)]
    // SEQUENCES
    KeywordSequences,
    // SESSION
    #[group(CanBeIdentifierGroup)]
    KeywordSession,
    // SESSION_USER
    KeywordSessionUser,
    // SYSTEM_USER
    KeywordSystemUser,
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
    // SQL_SMALL_RESULT (MySQL optimizer hint)
    #[group(CanBeIdentifierGroup)]
    KeywordSqlSmallResult,
    // SQL_BIG_RESULT (MySQL optimizer hint)
    #[group(CanBeIdentifierGroup)]
    KeywordSqlBigResult,
    // SQL_BUFFER_RESULT (MySQL optimizer hint)
    #[group(CanBeIdentifierGroup)]
    KeywordSqlBufferResult,
    // SQL_CACHE (MySQL optimizer hint, removed in 8.0)
    #[group(CanBeIdentifierGroup)]
    KeywordSqlCache,
    // SQL_NO_CACHE (MySQL optimizer hint)
    #[group(CanBeIdentifierGroup)]
    KeywordSqlNoCache,
    // DISTINCTROW (MySQL alias for DISTINCT)
    #[group(CanBeIdentifierGroup)]
    KeywordDistinctRow,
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
    // DAYS
    #[group(CanBeIdentifierGroup)]
    KeywordDays,
    // HOUR
    #[group(CanBeIdentifierGroup)]
    KeywordHour,
    // MINUTE
    #[group(CanBeIdentifierGroup)]
    KeywordMinute,
    // MONTH
    #[group(CanBeIdentifierGroup)]
    KeywordMonth,
    // SECOND
    #[group(CanBeIdentifierGroup)]
    KeywordSecond,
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
    // INMEMORY (Oracle)
    #[group(CanBeIdentifierGroup)]
    KeywordInmemory,
    // ORGANIZATION (Oracle)
    #[group(CanBeIdentifierGroup)]
    KeywordOrganization,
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
    // JSON_ARRAYAGG
    #[group(CanBeIdentifierGroup)]
    KeywordJsonArrayagg,
    // JSON_OBJECT
    #[group(CanBeIdentifierGroup)]
    KeywordJsonObject,
    // JSON_OBJECTAGG
    #[group(CanBeIdentifierGroup)]
    KeywordJsonObjectagg,
    // JSON_VALUE - ISO SQL T821 scalar value extraction
    #[group(CanBeIdentifierGroup)]
    KeywordJsonValue,
    // JSON_QUERY - ISO SQL T821 JSON fragment extraction
    #[group(CanBeIdentifierGroup)]
    KeywordJsonQuery,
    // JSON_EXISTS - ISO SQL T821 existence check
    #[group(CanBeIdentifierGroup)]
    KeywordJsonExists,
    // ABSENT: used in JSON functions (ABSENT ON NULL)
    #[group(CanBeIdentifierGroup)]
    KeywordAbsent,
    // LAX: used in JSON path mode
    #[group(CanBeIdentifierGroup)]
    KeywordLax,
    // WRAPPER: used in JSON_QUERY (WITH ARRAY WRAPPER)
    #[group(CanBeIdentifierGroup)]
    KeywordWrapper,
    // SOME
    #[group(QuantifierKeywordGroup)]
    KeywordSome,
    // SOUNDS
    #[group(CanBeIdentifierGroup)]
    KeywordSounds,
    // SORT
    #[group(CanBeIdentifierGroup)]
    KeywordSort,
    // SORT BY
    KeywordSortBy,
    // SORTED BY
    KeywordSortedBy,
    // SORTKEY
    #[group(CanBeIdentifierGroup)]
    KeywordSortkey,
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
    // TABLESAMPLE
    KeywordTableSample,
    KeywordTags,
    // TABLESPACE
    #[group(CanBeIdentifierGroup)]
    KeywordTablespace,
    // TBLPROPERTIES
    #[group(CanBeIdentifierGroup)]
    KeywordTblproperties,
    // DBPROPERTIES
    #[group(CanBeIdentifierGroup)]
    KeywordDbproperties,
    // MANAGEDLOCATION
    #[group(CanBeIdentifierGroup)]
    KeywordManagedlocation,
    // TEMP
    #[group(CanBeIdentifierGroup)]
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordTemp,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup, PrivilegeKeywordGroup)]
    // TEMPORARY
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
    #[group(CanBeIdentifierGroup, TransactionQualifierKeywordGroup)]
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
    // TRANSIENT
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
    // TIES
    #[group(WindowExcludeKeywordGroup)]
    KeywordTies,
    // CURRENT ROW
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordCurrentRow,
    // FOLLOWING
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordFollowing,
    // PREDICATE
    #[group(CanBeIdentifierGroup)]
    KeywordPredicate,
    // PRECEDING
    #[group(WindowFrameBoundKeywordGroup)]
    KeywordPreceding,
    // UNBOUNDED
    KeywordUnbounded,
    // UNION
    KeywordUnion,
    // UNIONTYPE (Hive union complex type)
    #[group(CanBeIdentifierGroup, TypeKeywordGroup)]
    KeywordUniontype,
    // UNIQUE
    #[group(CanBeIdentifierGroup)]
    KeywordUnique,
    // UNKNOWN
    #[group(CanBeIdentifierGroup)]
    KeywordUnknown,
    // UNLOGGED
    #[group(CanBeIdentifierGroup)]
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordUnlogged,
    // UNNEST
    KeywordUnnest,
    // UNPIVOT
    #[group(CanBeIdentifierGroup)]
    KeywordUnpivot,
    // UNLOCK
    #[group(CanBeIdentifierGroup)]
    KeywordUnlock,
    // UNLISTEN
    #[group(CanBeIdentifierGroup)]
    KeywordUnlisten,
    // UPDATE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup, LockModeNameKeywordGroup, MergeActionKeywordGroup, OnConflictActionKeywordGroup, PrivilegeKeywordGroup, TriggerEventKeywordGroup)]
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
    // VERTEX: for VERTEX TABLES in property graph (SQL:2023 PGQ)
    #[group(CanBeIdentifierGroup)]
    KeywordVertex,
    // EDGE: for EDGE TABLES in property graph (SQL:2023 PGQ)
    #[group(CanBeIdentifierGroup)]
    KeywordEdge,
    // PROPERTY: for PROPERTY GRAPH DDL (SQL:2023 PGQ Part 16)
    #[group(CanBeIdentifierGroup)]
    KeywordProperty,
    // DESTINATION - DESTINATION KEY REFERENCES in edge table definition
    #[group(CanBeIdentifierGroup)]
    KeywordDestination,
    // LABEL - LABEL clause in property graph table definitions
    #[group(CanBeIdentifierGroup)]
    KeywordLabel,
    // ORDERING: for CREATE ORDERING FOR type (ISO SQL)
    #[group(CanBeIdentifierGroup)]
    KeywordOrdering,
    // TRANSLATION: for CREATE/DROP TRANSLATION (ISO SQL character set translations)
    #[group(CanBeIdentifierGroup)]
    KeywordTranslation,
    // VIEW
    KeywordView,
    #[group(CanBeIdentifierGroup)]
    // VIEWS
    KeywordViews,
    // VISIBLE
    #[group(VisibilityKeywordGroup, CanBeIdentifierGroup)]
    KeywordVisible,
    // VOLATILE
    #[group(CanBeIdentifierGroup)]
    KeywordVolatile,
    // STABLE
    KeywordStable,
    // COST
    KeywordCost,
    // IMMUTABLE
    KeywordImmutable,
    // CALLED
    KeywordCalled,
    // INPUT
    KeywordInput,
    // INVOKER
    KeywordInvoker,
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
    #[group(CanBeIdentifierGroup)]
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
    #[group(CanBeIdentifierGroup)]
    KeywordStage,
    // COMPRESSION
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    KeywordCompression,
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    // STATISTICS
    KeywordStatistics,
    #[group(TableCopyTargetKeywordGroup, CanBeIdentifierGroup)]
    // STORAGE
    KeywordStorage,
    // STORAGE INTEGRATION
    KeywordStorageIntegration,
    // STREAMLIT
    KeywordStreamlit,
    // SUBSTRING
    #[group(CanBeIdentifierGroup)]
    KeywordSubstring,
    #[group(CanBeIdentifierGroup)]
    // SUBSTR
    KeywordSubstr,
    // SUMMARIZE
    #[group(CanBeIdentifierGroup)]
    KeywordSummarize,
    // SECRET
    #[group(CanBeIdentifierGroup)]
    KeywordSecret,
    // TAG
    #[group(CanBeIdentifierGroup)]
    KeywordTag,
    // WAREHOUSE
    #[group(CanBeIdentifierGroup)]
    KeywordWarehouse,
    // ASSERT
    #[group(CanBeIdentifierGroup)]
    KeywordAssert,
    // UNDROP
    #[group(DdlKeywordGroup, CanBeIdentifierGroup)]
    KeywordUndrop,
    // FILES
    #[group(CanBeIdentifierGroup)]
    KeywordFiles,
    // RESERVATION
    #[group(CanBeIdentifierGroup)]
    KeywordReservation,
    // CAPACITY
    #[group(CanBeIdentifierGroup)]
    KeywordCapacity,
    // RAISE
    #[group(CanBeIdentifierGroup)]
    KeywordRaise,
    // EXCEPTION
    #[group(CanBeIdentifierGroup)]
    KeywordException,
    // ERROR
    #[group(CanBeIdentifierGroup)]
    KeywordError,
    // EXTEND
    #[group(CanBeIdentifierGroup)]
    KeywordExtend,
    // PREWHERE
    #[group(CanBeIdentifierGroup)]
    KeywordPrewhere,
    // TTL
    #[group(CanBeIdentifierGroup)]
    KeywordTtl,
    // CODEC
    #[group(CanBeIdentifierGroup)]
    KeywordCodec,
    // EPHEMERAL
    #[group(CanBeIdentifierGroup)]
    KeywordEphemeral,
    // ALIAS
    #[group(CanBeIdentifierGroup)]
    KeywordAlias,
    // TOTALS
    #[group(CanBeIdentifierGroup)]
    KeywordTotals,
    // FILL
    #[group(CanBeIdentifierGroup)]
    KeywordFill,
    // INTERPOLATE
    #[group(CanBeIdentifierGroup)]
    KeywordInterpolate,
    // STEP
    #[group(CanBeIdentifierGroup)]
    KeywordStep,
    // STALENESS
    #[group(CanBeIdentifierGroup)]
    KeywordStaleness,
    // POPULATE
    #[group(CanBeIdentifierGroup)]
    KeywordPopulate,
    // LIVE
    #[group(CanBeIdentifierGroup)]
    KeywordLive,
    // DEDUPLICATE
    #[group(CanBeIdentifierGroup)]
    KeywordDeduplicate,
    // PROJECTION
    #[group(CanBeIdentifierGroup)]
    KeywordProjection,
    // GRANULARITY
    #[group(CanBeIdentifierGroup)]
    KeywordGranularity,
    // CLUSTER
    #[group(CanBeIdentifierGroup)]
    KeywordCluster,
    // MUTATION
    #[group(CanBeIdentifierGroup)]
    KeywordMutation,
    // SYNC
    #[group(CanBeIdentifierGroup)]
    KeywordSync,
    // ASYNC
    #[group(CanBeIdentifierGroup)]
    KeywordAsync,
    // CLEAR
    #[group(CanBeIdentifierGroup)]
    KeywordClear,
    // FREEZE
    #[group(CanBeIdentifierGroup)]
    KeywordFreeze,
    // UNFREEZE
    #[group(CanBeIdentifierGroup)]
    KeywordUnfreeze,
    // MATERIALIZE
    #[group(CanBeIdentifierGroup)]
    KeywordMaterialize,
    // PART (ClickHouse: single data part, distinct from PARTITION)
    #[group(CanBeIdentifierGroup)]
    KeywordPart,
    // DISK (ClickHouse: storage disk target)
    #[group(CanBeIdentifierGroup)]
    KeywordDisk,
    // MOVE (ClickHouse: move partition to disk/volume/table)
    #[group(CanBeIdentifierGroup)]
    KeywordMove,
    // DETACHED (ClickHouse: detached partition state)
    #[group(CanBeIdentifierGroup)]
    KeywordDetached,
    // WATCH
    #[group(CanBeIdentifierGroup)]
    KeywordWatch,
    // LAYOUT
    #[group(CanBeIdentifierGroup)]
    KeywordLayout,
    // LIFETIME
    #[group(CanBeIdentifierGroup)]
    KeywordLifetime,
    // AST
    #[group(CanBeIdentifierGroup)]
    KeywordAst,
    // SYNTAX
    #[group(CanBeIdentifierGroup)]
    KeywordSyntax,
    // PIPELINE
    #[group(CanBeIdentifierGroup)]
    KeywordPipeline,
    // ESTIMATE
    #[group(CanBeIdentifierGroup)]
    KeywordEstimate,
    // DICTIONARIES
    #[group(CanBeIdentifierGroup)]
    KeywordDictionaries,
    // PROCESSLIST
    #[group(CanBeIdentifierGroup)]
    KeywordProcesslist,
    // STATUS
    #[group(CanBeIdentifierGroup)]
    KeywordStatus,
    // VARIABLES
    #[group(CanBeIdentifierGroup)]
    KeywordVariables,
    // DELTA
    #[group(CanBeIdentifierGroup)]
    KeywordDelta,
    // ZORDER
    #[group(CanBeIdentifierGroup)]
    KeywordZorder,
    // VOLUME
    #[group(CanBeIdentifierGroup)]
    KeywordVolume,
    // VOLUMES
    #[group(CanBeIdentifierGroup)]
    KeywordVolumes,
    // CATALOGS
    #[group(CanBeIdentifierGroup)]
    KeywordCatalogs,
    // RETAIN
    #[group(CanBeIdentifierGroup)]
    KeywordRetain,
    // HOURS
    #[group(CanBeIdentifierGroup)]
    KeywordHours,
    // DRY
    #[group(CanBeIdentifierGroup)]
    KeywordDry,
    // RUN
    #[group(CanBeIdentifierGroup)]
    KeywordRun,
    // LIQUID
    #[group(CanBeIdentifierGroup)]
    KeywordLiquid,
    // DETAIL
    #[group(CanBeIdentifierGroup)]
    KeywordDetail,
    // HISTORY
    #[group(CanBeIdentifierGroup)]
    KeywordHistory,
    // CHANGES
    #[group(CanBeIdentifierGroup)]
    KeywordChanges,
    // MASK
    #[group(CanBeIdentifierGroup)]
    KeywordMask,
    // WIDGET
    #[group(CanBeIdentifierGroup)]
    KeywordWidget,
    // DISPLAY
    #[group(CanBeIdentifierGroup)]
    KeywordDisplay,
    // IDENTIFIER
    #[group(CanBeIdentifierGroup)]
    KeywordIdentifier,
    // UNSET
    #[group(CanBeIdentifierGroup)]
    KeywordUnset,
    // LAZY
    #[group(CanBeIdentifierGroup)]
    KeywordLazy,
    // RECOVER
    #[group(CanBeIdentifierGroup)]
    KeywordRecover,
    // VARIABLE
    #[group(CanBeIdentifierGroup)]
    KeywordVariable,
    // VARYING (standalone, not compound CHAR VARYING)
    #[group(CanBeIdentifierGroup)]
    KeywordVarying,
    // VERSION
    #[group(CanBeIdentifierGroup)]
    KeywordVersion,
    // BUCKET
    #[group(CanBeIdentifierGroup)]
    KeywordBucket,
    // JAR
    #[group(CanBeIdentifierGroup)]
    KeywordJar,
    // NOSCAN
    #[group(CanBeIdentifierGroup)]
    KeywordNoscan,
    // NONATOMIC
    #[group(CanBeIdentifierGroup)]
    KeywordNonatomic,
    // CODEGEN
    #[group(CanBeIdentifierGroup)]
    KeywordCodegen,
    // FORMAT_OPTIONS
    #[group(CanBeIdentifierGroup)]
    KeywordFormatOptions,
    // COPY_OPTIONS
    #[group(CanBeIdentifierGroup)]
    KeywordCopyOptions,
    // ALERT
    #[group(CanBeIdentifierGroup)]
    KeywordAlert,
    // TASK
    #[group(CanBeIdentifierGroup)]
    KeywordTask,
    // TASKS
    #[group(CanBeIdentifierGroup)]
    KeywordTasks,
    // PIPE
    #[group(CanBeIdentifierGroup)]
    KeywordPipe,
    // PIPES
    #[group(CanBeIdentifierGroup)]
    KeywordPipes,
    // STAGES
    #[group(CanBeIdentifierGroup)]
    KeywordStages,
    // STREAMS
    #[group(CanBeIdentifierGroup)]
    KeywordStreams,
    // WAREHOUSES
    #[group(CanBeIdentifierGroup)]
    KeywordWarehouses,
    // ROLES
    #[group(CanBeIdentifierGroup)]
    KeywordRoles,
    // GRANTS
    #[group(CanBeIdentifierGroup)]
    KeywordGrants,
    // PARAMETERS
    #[group(CanBeIdentifierGroup)]
    KeywordParameters,
    // OBJECTS
    #[group(CanBeIdentifierGroup)]
    KeywordObjects,
    // REMOVE
    #[group(CanBeIdentifierGroup)]
    KeywordRemove,
    // RM
    #[group(CanBeIdentifierGroup)]
    KeywordRm,
    // LS
    #[group(CanBeIdentifierGroup)]
    KeywordLs,
    // INFORMATION
    #[group(CanBeIdentifierGroup)]
    KeywordInformation,
    // BLOCK
    #[group(CanBeIdentifierGroup)]
    KeywordBlock,
    // SEED
    #[group(CanBeIdentifierGroup)]
    KeywordSeed,
    // SUSPEND
    #[group(CanBeIdentifierGroup)]
    KeywordSuspend,
    // RESUME
    #[group(CanBeIdentifierGroup)]
    KeywordResume,
    // TERSE
    #[group(CanBeIdentifierGroup)]
    KeywordTerse,
    // SECURE
    #[group(CanBeIdentifierGroup)]
    KeywordSecure,
    // INTEGRATION
    #[group(CanBeIdentifierGroup)]
    KeywordIntegration,
    // SWAP
    #[group(CanBeIdentifierGroup)]
    KeywordSwap,
    // STATS
    #[group(CanBeIdentifierGroup)]
    KeywordStats,
    // MEASURES
    #[group(CanBeIdentifierGroup)]
    KeywordMeasures,
    // PATTERN
    #[group(CanBeIdentifierGroup)]
    KeywordPattern,
    // DEFINE
    #[group(CanBeIdentifierGroup)]
    KeywordDefine,
    // GRAPHVIZ
    #[group(CanBeIdentifierGroup)]
    KeywordGraphviz,
    // LOGICAL
    #[group(CanBeIdentifierGroup)]
    KeywordLogical,
    // DISTRIBUTED
    #[group(CanBeIdentifierGroup)]
    KeywordDistributed,
    // PROPERTIES
    #[group(CanBeIdentifierGroup)]
    KeywordProperties,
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
    #[group(CanBeIdentifierGroup, ParameterModeKeywordGroup)]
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
    // VERSIONING
    #[group(CanBeIdentifierGroup)]
    KeywordVersioning,
    // WINDOW
    #[group(CanBeIdentifierGroup)]
    KeywordWindow,
    // WORK
    #[group(CanBeIdentifierGroup, TransactionQualifierKeywordGroup)]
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
    // APPROXIMATE (Redshift: APPROXIMATE COUNT(DISTINCT col))
    #[group(CanBeIdentifierGroup)]
    KeywordApproximate,
    // ISNULL
    #[group(CanBeIdentifierGroup)]
    KeywordIsnull,
    // DFS (Hive HDFS shell command)
    #[group(CanBeIdentifierGroup)]
    KeywordDfs,
    // SETTINGS
    #[group(CanBeIdentifierGroup)]
    KeywordSettings,
    // SHARE
    #[group(CanBeIdentifierGroup, LockModeNameKeywordGroup)]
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
    // RLS (Redshift row-level security)
    #[group(CanBeIdentifierGroup)]
    KeywordRls,
    // UNLOAD
    #[group(CanBeIdentifierGroup)]
    KeywordUnload,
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
    // DIFFERENTIAL_PRIVACY (BigQuery differential privacy aggregation modifier)
    #[group(CanBeIdentifierGroup)]
    KeywordDifferentialPrivacy,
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
    // POSITIONAL
    #[group(CanBeIdentifierGroup)]
    KeywordPositional,
    // PRIMARY
    #[group(CanBeIdentifierGroup)]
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
    // SCALAR - ISO SQL T825 IS JSON SCALAR type qualifier
    #[group(CanBeIdentifierGroup)]
    KeywordScalar,
    // ATOMIC - ISO SQL T151 compound statement BEGIN ATOMIC ... END
    #[group(CanBeIdentifierGroup)]
    KeywordAtomic,
    // NORMALIZE - ISO SQL T011 Unicode normalization function
    #[group(CanBeIdentifierGroup)]
    KeywordNormalize,
    // CONDITION - ISO SQL PSM DECLARE condition name
    #[group(CanBeIdentifierGroup)]
    KeywordCondition,
    // SCROLL - ISO SQL cursor scrollability (DECLARE CURSOR)
    #[group(CanBeIdentifierGroup)]
    KeywordScroll,
    // SENSITIVE / INSENSITIVE / ASENSITIVE - ISO SQL cursor sensitivity (DECLARE CURSOR)
    #[group(CanBeIdentifierGroup)]
    KeywordSensitive,
    #[group(CanBeIdentifierGroup)]
    // INSENSITIVE
    KeywordInsensitive,
    #[group(CanBeIdentifierGroup)]
    // ASENSITIVE
    KeywordAsensitive,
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
    // CHAIN (used in AND [NO] CHAIN after COMMIT/ROLLBACK)
    #[group(CanBeIdentifierGroup)]
    KeywordChain,
    // MODIFY
    #[group(CanBeIdentifierGroup)]
    KeywordModify,
    // MODIFIES SQL DATA (MySQL function characteristic)
    #[group(CanBeIdentifierGroup)]
    KeywordModifiesSqlData,
    // NO SQL (MySQL function characteristic)
    #[group(CanBeIdentifierGroup)]
    KeywordNoSql,
    // READS SQL DATA (MySQL function characteristic)
    #[group(CanBeIdentifierGroup)]
    KeywordReadsSqlData,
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
    // HIGH_PRIORITY
    #[group(CanBeIdentifierGroup)]
    KeywordHighPriority,
    // DELAYED
    #[group(CanBeIdentifierGroup)]
    KeywordDelayed,
    // QUICK (MySQL DELETE QUICK)
    #[group(CanBeIdentifierGroup)]
    KeywordQuick,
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
    // HANDLER - ISO SQL PSM DECLARE HANDLER
    #[group(CanBeIdentifierGroup)]
    KeywordHandler,
    // ITERATE - ISO SQL PSM loop control
    #[group(CanBeIdentifierGroup)]
    KeywordIterate,
    // LEAVE - ISO SQL PSM loop exit
    #[group(CanBeIdentifierGroup)]
    KeywordLeave,
    // LOOP - ISO SQL PSM
    #[group(CanBeIdentifierGroup)]
    KeywordLoop,
    // WHILE - ISO SQL PSM
    #[group(CanBeIdentifierGroup)]
    KeywordWhile,
    // REPEAT - ISO SQL PSM
    #[group(CanBeIdentifierGroup)]
    KeywordRepeat,
    // UNTIL - ISO SQL PSM
    #[group(CanBeIdentifierGroup)]
    KeywordUntil,
    // ELSEIF / ELSIF - ISO SQL PSM conditional
    #[group(CanBeIdentifierGroup)]
    KeywordElseif,
    // ELSIF - Oracle PSM alias for ELSEIF
    #[group(CanBeIdentifierGroup)]
    KeywordElsif,
    // LOGGING - Oracle storage logging property
    #[group(CanBeIdentifierGroup)]
    KeywordLogging,
    // NOLOGGING - Oracle storage no-logging property
    #[group(CanBeIdentifierGroup)]
    KeywordNologging,
    // ARCHIVAL - Oracle ILM row archival
    #[group(CanBeIdentifierGroup)]
    KeywordArchival,
    // MEMOPTIMIZE - Oracle MemOptimized Rowstore
    #[group(CanBeIdentifierGroup)]
    KeywordMemoptimize,
    // SHARING - Oracle application container sharing mode
    #[group(CanBeIdentifierGroup)]
    KeywordSharing,
    // ENABLED - Oracle logical replication / constraint state
    #[group(CanBeIdentifierGroup)]
    KeywordEnabled,
    // DUPLICATED - Oracle sharded table kind (CREATE DUPLICATED TABLE)
    #[group(CanBeIdentifierGroup)]
    KeywordDuplicated,
    // ATTRIBUTE - Oracle attribute clustering
    #[group(CanBeIdentifierGroup)]
    KeywordAttribute,
    // CLUSTERING - Oracle attribute clustering
    #[group(CanBeIdentifierGroup)]
    KeywordClustering,
  }

  // Jinja template tokens
  // {%  {%+  {%-
  JinjaBlockStart,
  // %}  +%}  -%}
  JinjaBlockEnd,
  // {{+  {{-
  JinjaExprStart,
  // +}}  -}}
  JinjaExprEnd,

  // TREAT (Oracle object type narrowing, like CAST)
  #[group(CanBeIdentifierGroup)]
  KeywordTreat,
  // VALIDATE_CONVERSION (Oracle conversion validation)
  #[group(CanBeIdentifierGroup)]
  KeywordValidateConversion,
  // TRANSLATE (Oracle TRANSLATE(str USING charset) form)
  #[group(CanBeIdentifierGroup)]
  KeywordTranslate,
  // XMLELEMENT (Oracle XML builder function)
  #[group(CanBeIdentifierGroup)]
  KeywordXmlelement,
  // XMLTYPE (Oracle XML type keyword)
  #[group(CanBeIdentifierGroup)]
  KeywordXmltype,
  // XMLQUERY (Oracle XMLQuery function)
  #[group(CanBeIdentifierGroup)]
  KeywordXmlquery,
  // PASSING (Oracle XML PASSING clause keyword)
  #[group(CanBeIdentifierGroup)]
  KeywordPassing,
  // SEPARATOR (MySQL GROUP_CONCAT separator keyword)
  #[group(CanBeIdentifierGroup)]
  KeywordSeparator,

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
    // SELECT
    #[group(QueryGroup)]
    SelectStatement {
      with_clause: Option<WithClause>,
      select_clause: Option<SelectClause>,
      into_clause: Option<IntoClause>,
      values_clause: Option<ValuesClause>,
      from_clause: Option<FromClause>,
      prewhere_clause: Option<PrewhereClause>,
      where_clause: Option<WhereClause>,
      group_by_clause: Option<GroupByClause>,
      having_clause: Option<HavingClause>,
      window_clause: Option<WindowClause>,
      qualify_clause: Option<QualifyClause>,
      distribute_by_clause: Option<DistributeByClause>,
      sort_by_clause: Option<SortByClause>,
      cluster_by_clause: Option<ClusterByClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      limit_by_clause: Option<LimitByClause>,
      offset_clause: Option<OffsetClause>,
      fetch_clause: Option<FetchClause>,
      for_update_clause: Option<ForUpdateClause>,
      format_clause: Option<FormatClause>,
      settings_clause: Option<SettingsClause>,
      connect_by_clause: Option<ConnectByClause>,
      start_with_clause: Option<StartWithClause>,
    },
    // BigQuery pipe query `query |> pipe_op |> ...`
    #[group(QueryGroup)]
    PipeQueryStatement {
      source: Option<QueryGroup>,
      operators: Vec<PipeOperatorClause>,
    },
    // INSERT INTO ... VALUES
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
      format_clause: Option<FormatClause>,
      settings_clause: Option<SettingsClause>,
    },
    // UPDATE ... SET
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
    // DELETE FROM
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
    // MERGE INTO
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

  // CREATE TABLE/VIEW/INDEX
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
    // Inline function definition in WITH clause (Oracle/Trino WITH FUNCTION f(...) RETURN ... IS BEGIN ... END)
    WithFunctionDefinition {
      name: Option<NameReferenceGroup>,
      parameters: Vec<ColumnDefinition>,
      return_type: Option<DataType>,
      body: Option<StatementGroup>,
    },
    CreateFunctionStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      parameters: Vec<ColumnDefinition>,
      return_type: Option<DataType>,
      // Columns declared in RETURNS TABLE (col type, ...): only present when return_type is absent
      returns_table_columns: Vec<ColumnDefinition>,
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
      execute_clause: Option<TriggerExecuteClause>,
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
    // CREATE [DEFINER = ...] EVENT [IF NOT EXISTS] name ON SCHEDULE ... DO stmt
    CreateEventStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
    },
    // CREATE [PUBLIC] DATABASE LINK name [CONNECT TO user IDENTIFIED BY pass] [USING service]
    // CREATE [PUBLIC] DATABASE LINK name [CONNECT TO user IDENTIFIED BY pass] [USING service]
    CreateDatabaseLinkStatement {
      is_public: Option<KeywordPublic>,
      name: Option<NameReferenceGroup>,
      connect_user: Option<CanBeIdentifierGroup>,
      connect_password: Option<CanBeIdentifierGroup>,
      using_service: Option<ExpressionGroup>,
    },
    // CREATE [OR REPLACE] [PUBLIC] SYNONYM name FOR target
    CreateSynonymStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      is_public: Option<KeywordPublic>,
      name: Option<NameReferenceGroup>,
      target: Option<NameReferenceGroup>,
    },
    CreateTypeStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE EXTENSION [IF NOT EXISTS] name [WITH SCHEMA s] [VERSION v]
    CreateExtensionStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      schema: Option<NameReferenceGroup>,
    },
    // CREATE DOMAIN name AS data_type [DEFAULT expr] [NOT NULL | NULL] [CHECK (expr)]
    CreateDomainStatement {
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      constraints: Vec<ColumnConstraintGroup>,
    },
    // CREATE DICTIONARY
    CreateDictionaryStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE FILE FORMAT
    CreateFileFormatStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE MODEL
    CreateModelStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE NAMESPACE
    CreateNamespaceStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SEMANTIC VIEW
    CreateSemanticViewStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SINK
    CreateSinkStatement {
      name: Option<NameReferenceGroup>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE SOURCE
    CreateSourceStatement {
      name: Option<NameReferenceGroup>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE STAGE
    CreateStageStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STORAGE INTEGRATION
    CreateStorageIntegrationStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STREAMLIT
    CreateStreamlitStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE [OR REPLACE] TAG [IF NOT EXISTS] name ['comment'] (Snowflake)
    CreateTagStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      comment: Option<LiteralNodeGroup>,
    },
    // CREATE WAREHOUSE
    CreateWarehouseStatement {
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE TASK ... (Snowflake)
    CreateTaskStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
      body: Option<StatementGroup>,
    },
    // CREATE PIPE ... (Snowflake)
    CreatePipeStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
      as_statement: Option<StatementGroup>,
    },
    // CREATE ALERT ... (Snowflake)
    CreateAlertStatement {
      name: Option<NameReferenceGroup>,
      condition: Option<StatementGroup>,
      action: Option<StatementGroup>,
    },
    // CREATE STREAM ... (Snowflake)
    CreateStreamStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      target: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SHARE ... (Snowflake)
    CreateShareStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE CATALOG ... (Databricks)
    CreateCatalogStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE VOLUME ... (Databricks)
    CreateVolumeStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE RESERVATION ... (BigQuery)
    CreateReservationStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE CAPACITY ... (BigQuery)
    CreateCapacityStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // ALTER TABLE/VIEW
  group StatementGroup, DdlStatementGroup, AlterStatementGroup {
    AlterTableStatement {
      with_clause: Option<WithClause>,
      if_exists: Option<IfExistsClause>,
      table: Option<NameReferenceGroup>,
      // Alter action clauses: ADD COLUMN, DROP COLUMN, RENAME, etc
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterViewStatement {
      with_clause: Option<WithClause>,
      if_exists: Option<IfExistsClause>,
      view: Option<NameReferenceGroup>,
      as_query: Option<QueryGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterIndexStatement {
      if_exists: Option<IfExistsClause>,
      index: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterSchemaStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterDatabaseStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFunctionStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterProcedureStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    RenameTableStatement {
      // First table in rename pair (old name)
      from_table: Option<NameReferenceGroup>,
      // Second table in rename pair (new name)
      to_table: Option<NameReferenceGroup>,
    },
    AlterSessionStatement {
      // Setting name (e.g. NLS_DATE_FORMAT, TIME_ZONE)
      name: Option<CanBeIdentifierGroup>,
      // Setting value expression
      value: Option<ExpressionGroup>,
    },
    AlterTriggerStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterSequenceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTypeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
      actions: Vec<ClauseGroup>,
    },
    AlterDictionaryStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFileFormatStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterModelStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterNamespaceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterDomainStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSemanticViewStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterSinkStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSourceStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStageStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStorageIntegrationStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStreamlitStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTagStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterWarehouseStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterUserStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterGroupStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterRoleStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterTaskStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterPipeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterStreamStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterShareStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterCatalogStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
    AlterVolumeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },
  }
  // DROP TABLE/VIEW/INDEX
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
      // ON <table> in `DROP INDEX idx ON table` (MySQL, TSQL)
      on_table: Option<NameReferenceGroup>,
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
    DropMacroStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropDomainStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropExtensionStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropTriggerStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      // ON <table> in `DROP TRIGGER trg ON table` (MySQL, TSQL)
      on_table: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropEventStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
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
    DropSynonymStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropDatabaseLinkStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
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
    DropUserStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    // CREATE ROLE name
    CreateRoleStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<NameReferenceGroup>,
      actions: Vec<ClauseGroup>,
    },

    DropRoleStatement {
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
    DropTaskStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropPipeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropStreamStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropShareStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropCatalogStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropVolumeStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropReservationStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
    DropCapacityStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<NameReferenceGroup>,
      behavior: Option<DropBehaviorClause>,
    },
  }
  // TRUNCATE [TABLE] [ONLY]
  #[group(StatementGroup, DdlStatementGroup)]
  TruncateTableStatement {
    tables: Vec<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },

  // Data control: GRANT, REVOKE
  group StatementGroup, DclStatementGroup {
    // GRANT ... TO
    GrantStatement {
      privileges: Option<PrivilegeList>,
      on_target: Option<GrantTargetClause>,
      to_grantees: Option<GranteeList>,
      with_grant_option: Option<WithGrantOptionClause>,
    },
    // REVOKE ... FROM
    RevokeStatement {
      privileges: Option<PrivilegeList>,
      on_target: Option<GrantTargetClause>,
      from_grantees: Option<GranteeList>,
      behavior: Option<DropBehaviorClause>,
      grant_option_for: Option<GrantOptionForClause>,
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

  // WITH GRANT OPTION clause at the end of a GRANT statement
  #[group(NodeGroup)]
  WithGrantOptionClause {},

  // GRANT OPTION FOR prefix clause on a REVOKE statement
  #[group(NodeGroup)]
  GrantOptionForClause {},

  // Drop behavior clause, e.g CASCADE, RESTRICT, RESTART IDENTITY, CONTINUE IDENTITY
  #[group(NodeGroup)]
  DropBehaviorClause {
    behavior: Option<CanBeIdentifierGroup>,
  },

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
  BeginStatement {
    // Optional TRANSACTION or WORK qualifier after BEGIN/START
    qualifier: Option<TransactionQualifierKeywordGroup>,
  },
  // COMMIT
  #[group(StatementGroup, TclStatementGroup)]
  CommitStatement {
    // Optional TRANSACTION, WORK, or END qualifier after COMMIT/END
    qualifier: Option<TransactionQualifierKeywordGroup>,
  },
  // ROLLBACK
  #[group(StatementGroup, TclStatementGroup)]
  RollbackStatement {
    to_clause: Option<RollbackToClause>,
  },

  // TO [SAVEPOINT] name clause inside ROLLBACK
  #[group(NodeGroup)]
  RollbackToClause {
    savepoint: Option<CanBeIdentifierGroup>,
  },

  // Other statements
  // CREATE [OR REPLACE] PACKAGE [BODY] name AS ... END (Oracle)
  #[group(StatementGroup)]
  CreatePackageStatement {
    name: Option<CanBeIdentifierGroup>,
    body: Vec<StatementGroup>,
  },
  // FLASHBACK TABLE ... TO BEFORE DROP
  #[group(StatementGroup)]
  FlashbackStatement {
    table: Option<NameReferenceGroup>,
  },
  // SHUTDOWN [IMMEDIATE | TRANSACTIONAL | ABORT | NORMAL] (Oracle DBA)
  #[group(StatementGroup)]
  ShutdownStatement {
    mode: Option<CanBeIdentifierGroup>,
  },
  // STARTUP [MOUNT | OPEN | NOMOUNT | RESTRICT | FORCE | ...] (Oracle DBA)
  #[group(StatementGroup)]
  StartupStatement {
    mode: Option<CanBeIdentifierGroup>,
  },
  // PIPE ROW(expr) (Oracle pipelined function return)
  #[group(StatementGroup)]
  PipeRowStatement {
    row: Option<ExpressionGroup>,
  },
  // PURGE TABLE t | PURGE RECYCLEBIN | PURGE DBA_RECYCLEBIN (Oracle)
  #[group(StatementGroup)]
  PurgeStatement {
    target: Option<NameReferenceGroup>,
  },
  // RENAME old TO new (Oracle standalone rename)
  #[group(StatementGroup)]
  OracleRenameStatement {
    from: Option<NameReferenceGroup>,
    to: Option<NameReferenceGroup>,
  },
  // EXPLAIN SELECT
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
  // COPY ... INTO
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
  // Hive INSERT OVERWRITE DIRECTORY '/path' SELECT
  #[group(StatementGroup)]
  InsertOverwriteDirectoryStatement {
    path: Option<LiteralNodeGroup>,
    query: Option<QueryGroup>,
  },
  // Hive ADD JAR|FILE|ARCHIVE 'path'
  #[group(StatementGroup)]
  AddResourceStatement {
    resource_type: Option<CanBeIdentifierGroup>,
    path: Option<LiteralNodeGroup>,
  },
  // Hive DFS -args...  HDFS shell command passthrough
  #[group(StatementGroup)]
  DfsStatement {
    args: Option<ExpressionGroup>,
  },
  // DuckDB EXPORT DATABASE 'path' [WITH (options)]
  #[group(StatementGroup)]
  ExportDatabaseStatement {
    path: Option<LiteralNodeGroup>,
    options: Option<ExpressionGroup>,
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
  // LOAD DATA
  #[group(StatementGroup)]
  LoadStatement {
    table: Option<NameReferenceGroup>,
    into_clause: Option<IntoClause>,
  },
  // EXPORT TO 'path' SELECT ... (Spark) / EXPORT DATA OPTIONS (...) AS SELECT ... (BigQuery)
  #[group(StatementGroup)]
  ExportStatement {
    path: Option<ExpressionGroup>,
    query: Option<QueryGroup>,
  },
  // DESCRIBE/DESC table
  #[group(StatementGroup)]
  DescribeStatement {
    command_node: Option<CommandNode>,
    target: Option<NameReferenceGroup>,
  },
  // PRAGMA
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
    CommentProcedureStatement {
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
  // FETCH [NEXT|PRIOR|FIRST|LAST|ALL|count] [FROM|IN] cursor [INTO var, ...]
  #[group(StatementGroup)]
  FetchStatement {
    direction: Option<CanBeIdentifierGroup>,
    count: Option<ExpressionGroup>,
    cursor: Option<CanBeIdentifierGroup>,
    into_clause: Option<IntoClause>,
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
    nowait: Option<KeywordNowait>,
  },

  // IN ... MODE clause for LOCK
  #[group(NodeGroup)]
  LockModeClause {
    // Mode name tokens (e.g. EXCLUSIVE, SHARE, ACCESS SHARE, etc.)
    // Multiple identifier tokens between IN and MODE
    names: Vec<LockModeNameKeywordGroup>,
  },
  // UNLOAD ('query') TO 's3://...' [options]
  #[group(StatementGroup)]
  UnloadStatement {
    query: Option<LiteralNodeGroup>,
    path: Option<LiteralNodeGroup>,
  },
  // ATTACH ... POLICY name ON table TO user
  #[group(StatementGroup)]
  AttachPolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
    user: Option<CanBeIdentifierGroup>,
  },
  // DETACH ... POLICY name ON table FROM user
  #[group(StatementGroup)]
  DetachPolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
    user: Option<CanBeIdentifierGroup>,
  },
  // CREATE RLS POLICY name WITH (...) USING (...)
  #[group(StatementGroup)]
  CreateRlsPolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    with_clause: Option<ExpressionGroup>,
    using_clause: Option<ExpressionGroup>,
  },
  // DROP RLS POLICY [IF EXISTS] name
  #[group(StatementGroup)]
  DropRlsPolicyStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<CanBeIdentifierGroup>,
  },
  // CREATE DATASHARE name [SET PUBLICACCESSIBLE [TRUE|FALSE]]
  #[group(StatementGroup)]
  CreateDatashareStatement {
    name: Option<CanBeIdentifierGroup>,
    options: Vec<ExpressionGroup>,
  },
  // DROP DATASHARE name
  #[group(StatementGroup)]
  DropDatashareStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // ALTER DATASHARE name ADD|REMOVE|SET
  #[group(StatementGroup)]
  AlterDatashareStatement {
    name: Option<CanBeIdentifierGroup>,
    actions: Vec<ClauseGroup>,
  },
  // ADD TABLE/SCHEMA clause inside ALTER DATASHARE
  #[group(NodeGroup)]
  AlterDatashareAddClause {
    target: Option<NameReferenceGroup>,
  },
  // REMOVE TABLE/SCHEMA clause inside ALTER DATASHARE
  #[group(NodeGroup)]
  AlterDatashareRemoveClause {
    target: Option<NameReferenceGroup>,
  },
  // SET property clause inside ALTER DATASHARE
  #[group(NodeGroup)]
  AlterDatashareSetClause {
    property: Option<CanBeIdentifierGroup>,
    value: Option<ExpressionGroup>,
  },
  // CREATE USER name [options...]
  #[group(StatementGroup)]
  CreateUserStatement {
    if_not_exists: Option<IfNotExistsClause>,
    name: Option<NameReferenceGroup>,
    actions: Vec<ClauseGroup>,
  },
  // CREATE GROUP name [WITH USER user, ...] (Redshift)
  #[group(StatementGroup)]
  CreateGroupStatement {
    name: Option<NameReferenceGroup>,
    users: Vec<NameReferenceGroup>,
  },
  // CREATE MASKING POLICY name [IF NOT EXISTS] USING (expr) - Redshift/Snowflake
  #[group(StatementGroup)]
  CreateMaskingPolicyStatement {
    if_not_exists: Option<IfNotExistsClause>,
    name: Option<CanBeIdentifierGroup>,
    using_clause: Option<ExpressionGroup>,
  },
  // ALTER MASKING POLICY name USING (expr) - Redshift/Snowflake
  #[group(StatementGroup)]
  AlterMaskingPolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    using_clause: Option<ExpressionGroup>,
  },
  // CREATE LIBRARY [IF NOT EXISTS] name LANGUAGE lang FROM 'path' (Redshift)
  #[group(StatementGroup)]
  CreateLibraryStatement {
    if_not_exists: Option<IfNotExistsClause>,
    name: Option<CanBeIdentifierGroup>,
    // LANGUAGE plpythonu|sql|
    language: Option<CanBeIdentifierGroup>,
    // FROM 's3://...' source location
    from: Option<ExpressionGroup>,
  },
  // CREATE EXTERNAL SCHEMA name FROM data_catalog_type DATABASE '...' (Redshift)
  #[group(StatementGroup)]
  CreateExternalSchemaStatement {
    name: Option<CanBeIdentifierGroup>,
    from: Option<CanBeIdentifierGroup>,
  },
  // CREATE EXTERNAL FUNCTION name(...) RETURNS type LAMBDA 'arn' CREDENTIALS ... (Redshift)
  #[group(StatementGroup)]
  CreateExternalFunctionStatement {
    name: Option<NameReferenceGroup>,
    parameters: Vec<ExpressionGroup>,
    returns: Option<DataType>,
    lambda: Option<ExpressionGroup>,
  },
  // PREPARE name AS statement
  #[group(StatementGroup)]
  PrepareStatement {
    name: Option<CanBeIdentifierGroup>,
    statement: Option<StatementGroup>,
  },
  // DEALLOCATE [PREPARE] name
  #[group(StatementGroup)]
  DeallocateStatement {
    name: Option<CanBeIdentifierGroup>,
  },
  // CONNECT TO server [AS connection] [USER user]
  #[group(StatementGroup)]
  ConnectStatement {
    server: Option<LiteralNodeGroup>,
    connection: Option<CanBeIdentifierGroup>,
    user: Option<LiteralNodeGroup>,
  },
  // DISCONNECT [connection | ALL | CURRENT | DEFAULT]
  #[group(StatementGroup)]
  DisconnectStatement {
    // Optional connection target expression
    connection: Option<ExpressionGroup>,
  },
  // CREATE ASSERTION name CHECK (condition) [deferrable]
  #[group(StatementGroup)]
  CreateAssertionStatement {
    name: Option<NameReferenceGroup>,
    condition: Option<ExpressionGroup>,
  },
  // DROP ASSERTION name
  #[group(StatementGroup)]
  DropAssertionStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
  },
  // CREATE CHARACTER SET name [AS] [GET existing] [COLLATE col]
  #[group(StatementGroup)]
  CreateCharacterSetStatement {
    name: Option<NameReferenceGroup>,
    get: Option<NameReferenceGroup>,
    collate: Option<NameReferenceGroup>,
  },
  // CREATE COLLATION name FOR charset FROM existing [NO PAD | PAD SPACE]
  #[group(StatementGroup)]
  CreateCollationStatement {
    name: Option<NameReferenceGroup>,
    for_charset: Option<NameReferenceGroup>,
    from: Option<NameReferenceGroup>,
  },
  // DROP CHARACTER SET name - ISO SQL E021
  #[group(StatementGroup)]
  DropCharacterSetStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
  },
  // DROP COLLATION name - ISO SQL
  #[group(StatementGroup)]
  DropCollationStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
  },
  // CREATE CAST (src AS target) WITH FUNCTION func [AS ASSIGNMENT | AS IMPLICIT] - ISO SQL
  #[group(StatementGroup)]
  CreateCastStatement {
    signature: Option<CastTypeSignature>,
  },
  // DROP CAST (src AS target) [CASCADE | RESTRICT] - ISO SQL
  #[group(StatementGroup)]
  DropCastStatement {
    if_exists: Option<IfExistsClause>,
    behavior: Option<DropBehaviorClause>,
  },
  // CREATE PROPERTY GRAPH name [VERTEX TABLES (...)] [EDGE TABLES (...)] - SQL:2023 PGQ Part 16
  #[group(StatementGroup)]
  CreatePropertyGraphStatement {
    if_not_exists: Option<IfNotExistsClause>,
    name: Option<NameReferenceGroup>,
    vertex_tables: Option<PropertyGraphVertexTablesClause>,
    edge_tables: Option<PropertyGraphEdgeTablesClause>,
  },
  // ALTER PROPERTY GRAPH name ADD/DROP VERTEX|EDGE TABLES (...) - SQL:2023 PGQ Part 16
  #[group(StatementGroup)]
  AlterPropertyGraphStatement {
    name: Option<NameReferenceGroup>,
    vertex_tables: Option<PropertyGraphVertexTablesClause>,
    edge_tables: Option<PropertyGraphEdgeTablesClause>,
  },
  // DROP PROPERTY GRAPH [IF EXISTS] name - SQL:2023 PGQ Part 16
  #[group(StatementGroup)]
  DropPropertyGraphStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // VERTEX TABLES (...) clause inside CREATE/ALTER PROPERTY GRAPH
  PropertyGraphVertexTablesClause {
    // Vertex table specifications
    tables: Vec<PropertyGraphTableSpec>,
  },
  // EDGE TABLES (...) clause inside CREATE/ALTER PROPERTY GRAPH
  PropertyGraphEdgeTablesClause {
    // Edge table specifications
    tables: Vec<PropertyGraphTableSpec>,
  },
  // Individual vertex/edge table definition inside property graph
  PropertyGraphTableSpec {
    name: Option<NameReferenceGroup>,
    // Optional alias for the table in graph context
    alias: Option<NameReferenceGroup>,
    key_clause: Option<PropertyGraphKeyClause>,
    source_key: Option<PropertyGraphSourceKeyClause>,
    destination_key: Option<PropertyGraphDestinationKeyClause>,
    label_clause: Option<PropertyGraphLabelClause>,
    properties_clause: Option<PropertyGraphPropertiesClause>,
  },
  // KEY (col, ...) clause in property graph table spec
  PropertyGraphKeyClause {
    columns: Vec<NameReferenceGroup>,
  },
  // SOURCE KEY (...) REFERENCES table (...) in edge table spec
  PropertyGraphSourceKeyClause {
    columns: Vec<NameReferenceGroup>,
    references: Option<NameReferenceGroup>,
  },
  // DESTINATION KEY (...) REFERENCES table (...) in edge table spec
  PropertyGraphDestinationKeyClause {
    columns: Vec<NameReferenceGroup>,
    references: Option<NameReferenceGroup>,
  },
  // LABEL label_name in property graph table spec
  PropertyGraphLabelClause {
    name: Option<NameReferenceGroup>,
  },
  // PROPERTIES ARE ALL COLUMNS | NO PROPERTIES | PROPERTIES (col, ...) in table spec
  PropertyGraphPropertiesClause {
    columns: Vec<NameReferenceGroup>,
  },
  // Type signature in CAST DDL: (src_type AS target_type)
  CastTypeSignature {
    source: Option<DataType>,
    target: Option<DataType>,
  },
  // CREATE ORDERING FOR type_name EQUALS | RELATIVE WITH | MAP WITH | STATE WITH - ISO SQL
  #[group(StatementGroup)]
  CreateOrderingStatement {
    name: Option<NameReferenceGroup>,
    ordering: Option<CanBeIdentifierGroup>,
    function: Option<NameReferenceGroup>,
  },
  // DROP ORDERING FOR type_name - ISO SQL
  #[group(StatementGroup)]
  DropOrderingStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // CREATE TRANSLATION name FOR src TO tgt FROM base - ISO SQL character set translations
  #[group(StatementGroup)]
  CreateTranslationStatement {
    name: Option<NameReferenceGroup>,
    for_charset: Option<NameReferenceGroup>,
    to_charset: Option<NameReferenceGroup>,
    from: Option<NameReferenceGroup>,
  },
  // DROP TRANSLATION name [CASCADE | RESTRICT] - ISO SQL
  #[group(StatementGroup)]
  DropTranslationStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // CREATE [OR REPLACE] TRANSFORM FOR type_name lang_clause (...) - ISO SQL external type transforms
  #[group(StatementGroup)]
  CreateTransformStatement {
    name: Option<NameReferenceGroup>,
    for_type: Option<DataType>,
    language: Option<CanBeIdentifierGroup>,
  },
  // DROP TRANSFORM { ALL | FOR LANGUAGE lang } FOR type_name - ISO SQL
  #[group(StatementGroup)]
  DropTransformStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    for_type: Option<DataType>,
    behavior: Option<DropBehaviorClause>,
  },
  // DROP FUNCTION name(params)
  #[group(StatementGroup)]
  DropFunctionWithParamsStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // DROP PROCEDURE name(params)
  #[group(StatementGroup)]
  DropProcedureWithParamsStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // DROP GROUP name
  #[group(StatementGroup)]
  DropGroupStatement {
    name: Option<NameReferenceGroup>,
  },
  // DROP LIBRARY [IF EXISTS] name
  #[group(StatementGroup)]
  DropLibraryStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
  },
  // DROP MASKING POLICY [IF EXISTS] name
  #[group(StatementGroup)]
  DropMaskingPolicyStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<NameReferenceGroup>,
  },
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
  // FLUSH TABLES / FLUSH PRIVILEGES (MySQL)
  #[group(StatementGroup)]
  FlushStatement {
    target: Option<CanBeIdentifierGroup>,
  },
  // OPTIMIZE TABLE t (MySQL / ClickHouse / Databricks)
  #[group(StatementGroup)]
  OptimizeTableStatement {
    table: Option<NameReferenceGroup>,
    where_clause: Option<WhereClause>,
    zorder_by: Option<ClusterByClause>,
  },
  // EXECUTE IMMEDIATE sql_string [INTO var] [USING expr AS name [, ...]] (Databricks)
  #[group(StatementGroup)]
  ExecuteImmediateStatement {
    sql: Option<ExpressionGroup>,
    into_clause: Option<IntoClause>,
  },
  // DECLARE [OR REPLACE] VARIABLE v type [DEFAULT expr] (Databricks)
  #[group(StatementGroup)]
  DeclareVariableStatement {
    name: Option<CanBeIdentifierGroup>,
    data_type: Option<DataType>,
    default_value: Option<ExpressionGroup>,
  },
  // COPY INTO t FROM 'path' [FILEFORMAT = fmt] [FORMAT_OPTIONS (...)] [COPY_OPTIONS (...)] (Databricks)
  #[group(StatementGroup)]
  CopyIntoStatement {
    table: Option<NameReferenceGroup>,
    source: Option<ExpressionGroup>,
  },
  // INSERT OVERWRITE DIRECTORY 'path' USING format SELECT ... (Databricks/Hive)
  #[group(StatementGroup)]
  InsertDirectoryStatement {
    path: Option<ExpressionGroup>,
    query: Option<QueryGroup>,
  },
  // CONVERT TO DELTA parquet_path [NO STATISTICS] (Databricks)
  #[group(StatementGroup)]
  ConvertToDeltaStatement {
    path: Option<ExpressionGroup>,
  },
  // REORG TABLE t APPLY (PURGE) (Databricks)
  #[group(StatementGroup)]
  ReorgTableStatement {
    table: Option<NameReferenceGroup>,
  },
  // GENERATE manifest_type FOR TABLE t (Databricks)
  #[group(StatementGroup)]
  GenerateStatement {
    manifest_type: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
  },
  // FSCK REPAIR TABLE t [DRY RUN] (Databricks)
  #[group(StatementGroup)]
  FsckRepairStatement {
    table: Option<NameReferenceGroup>,
  },
  // CREATE BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (col, ...) (Databricks)
  #[group(StatementGroup)]
  CreateBloomfilterIndexStatement {
    table: Option<NameReferenceGroup>,
    columns: Vec<NameReferenceGroup>,
  },
  // DROP BLOOMFILTER INDEX ON TABLE t FOR COLUMNS (col, ...) (Databricks)
  #[group(StatementGroup)]
  DropBloomfilterIndexStatement {
    table: Option<NameReferenceGroup>,
    columns: Vec<NameReferenceGroup>,
  },
  // REPAIR TABLE t (MySQL)
  #[group(StatementGroup)]
  RepairTableStatement {
    table: Option<NameReferenceGroup>,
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
  // DO [LANGUAGE lang] $$ code $$ (Postgres anonymous block)
  #[group(StatementGroup)]
  DoStatement {
    language: Option<CanBeIdentifierGroup>,
    body: Option<LiteralNodeGroup>,
  },
  // UNLISTEN { channel | * } (Postgres)
  #[group(StatementGroup)]
  UnlistenStatement {
    channel: Option<CanBeIdentifierGroup>,
  },
  // CLUSTER [table [USING index]] (Postgres)
  #[group(StatementGroup)]
  ClusterStatement {
    table: Option<NameReferenceGroup>,
    index: Option<CanBeIdentifierGroup>,
  },
  // DISCARD { ALL | PLANS | SEQUENCES | TEMPORARY | TEMP } (Postgres)
  #[group(StatementGroup)]
  DiscardStatement {
    target: Option<CanBeIdentifierGroup>,
  },
  // SECURITY LABEL [FOR provider] ON object IS label (Postgres)
  #[group(StatementGroup)]
  SecurityLabelStatement {
    provider: Option<CanBeIdentifierGroup>,
    label: Option<ExpressionGroup>,
  },
  // LOCK TABLES table [READ | WRITE] (MySQL)
  #[group(StatementGroup)]
  LockTablesStatement {
    tables: Vec<NameReferenceGroup>,
  },
  // UNLOCK TABLES (MySQL)
  #[group(StatementGroup)]
  UnlockTablesStatement {},
  // CHECKSUM TABLE table [QUICK | EXTENDED] (MySQL)
  #[group(StatementGroup)]
  ChecksumTableStatement {
    table: Option<NameReferenceGroup>,
  },
  // RELOAD FUNCTION (Hive)
  #[group(StatementGroup)]
  ReloadStatement {
    function: Option<CanBeIdentifierGroup>,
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
  // CREATE [OR REPLACE] POLICY name ON table [AS PERMISSIVE|RESTRICTIVE] [FOR cmd] [USING ()] [WITH CHECK ()]
  #[group(StatementGroup)]
  CreatePolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
    command: Option<CanBeIdentifierGroup>,
    using_clause: Option<ExpressionGroup>,
    with_check: Option<ExpressionGroup>,
  },
  // ALTER [ROW ACCESS|ROW] POLICY name ON table [USING ()] [WITH CHECK ()]
  #[group(StatementGroup, DdlStatementGroup)]
  AlterPolicyStatement {
    name: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
    using_clause: Option<ExpressionGroup>,
    with_check: Option<ExpressionGroup>,
  },
  // DROP [ROW ACCESS|ROW] POLICY [IF EXISTS] name [CASCADE|RESTRICT]
  #[group(StatementGroup, DdlStatementGroup)]
  DropPolicyStatement {
    if_exists: Option<IfExistsClause>,
    name: Option<CanBeIdentifierGroup>,
    behavior: Option<DropBehaviorClause>,
  },
  // UNDROP TABLE|SCHEMA|DATABASE name (BigQuery / Snowflake)
  #[group(StatementGroup, DdlStatementGroup)]
  UndropStatement {
    name: Option<NameReferenceGroup>,
  },
  // EXCHANGE TABLES|DICTIONARIES a AND b (ClickHouse)
  #[group(StatementGroup, DdlStatementGroup)]
  ExchangeTablesStatement {
    from_table: Option<NameReferenceGroup>,
    to_table: Option<NameReferenceGroup>,
  },
  // ASSERT expr [AS 'msg'] (BigQuery)
  #[group(StatementGroup)]
  AssertStatement {
    condition: Option<ExpressionGroup>,
    message: Option<ExpressionGroup>,
  },
  // EXPORT DATA ... AS query (BigQuery)
  #[group(StatementGroup)]
  ExportDataStatement {
    query: Option<QueryGroup>,
  },
  // RAISE [USING MESSAGE = expr] (BigQuery)
  #[group(StatementGroup)]
  RaiseStatement {
    message: Option<ExpressionGroup>,
  },
  // SYSTEM ... (ClickHouse)
  #[group(StatementGroup)]
  SystemStatement {
    target: Option<NameReferenceGroup>,
  },
  // CHECK TABLE ... (ClickHouse)
  #[group(StatementGroup)]
  CheckTableStatement {
    tables: Vec<NameReferenceGroup>,
  },
  // OPTIMIZE TABLE t [PARTITION p] [FINAL] [DEDUPLICATE] (ClickHouse)
  #[group(StatementGroup)]
  OptimizeStatement {
    table: Option<NameReferenceGroup>,
    partition: Option<ExpressionGroup>,
  },
  // EXISTS [TABLE|DICTIONARY|...] name (ClickHouse)
  #[group(StatementGroup)]
  ExistsObjectStatement {
    object_type: Option<CanBeIdentifierGroup>,
    name: Option<NameReferenceGroup>,
  },
  // WATCH tbl [LIMIT n] (ClickHouse)
  #[group(StatementGroup)]
  WatchStatement {
    target: Option<NameReferenceGroup>,
    limit_clause: Option<LimitClause>,
  },
  // PUT file://... @stage (Snowflake)
  #[group(StatementGroup)]
  PutStatement {
    source: Option<ExpressionGroup>,
    target: Option<ExpressionGroup>,
  },
  // GET @stage file://... (Snowflake)
  #[group(StatementGroup)]
  GetStatement {
    source: Option<ExpressionGroup>,
    target: Option<ExpressionGroup>,
  },
  // LIST/LS @stage | LIST JAR (Snowflake / Spark)
  #[group(StatementGroup)]
  ListStatement {
    target: Option<ExpressionGroup>,
  },
  // REMOVE/RM @stage | REMOVE WIDGET (Snowflake / Databricks)
  #[group(StatementGroup)]
  RemoveStatement {
    target: Option<ExpressionGroup>,
  },
  // CLEAR CACHE (Spark)
  #[group(StatementGroup)]
  ClearCacheStatement {},
  // CREATE [OR REPLACE] RULE name AS ON event TO table [WHERE (cond)] DO [ALSO|INSTEAD] action (Postgres)
  #[group(StatementGroup)]
  CreateRuleStatement {
    name: Option<CanBeIdentifierGroup>,
    event: Option<CanBeIdentifierGroup>,
    table: Option<NameReferenceGroup>,
    where_clause: Option<WhereClause>,
    action: Option<StatementGroup>,
  },
  // ALTER DEFAULT PRIVILEGES ... (Postgres)
  #[group(StatementGroup)]
  AlterDefaultPrivilegesStatement {
    // FOR ROLE/USER target
    role: Option<NameReferenceGroup>,
    // The inner GRANT or REVOKE statement
    statement: Option<StatementGroup>,
  },
  // BEGIN [ATOMIC] stmts END - ISO SQL T151 compound statement / BEGIN...END block
  #[group(StatementGroup)]
  CompoundStatement {
    // Body statements inside BEGIN...END
    statements: Vec<StatementGroup>,
  },

  // ISO SQL PSM (Persistent Stored Modules) control-flow and handler statements
  group PsmStatementGroup {
    // IF cond THEN stmts [ELSEIF cond THEN stmts]... [ELSE stmts] END IF
    IfThenStatement {
      condition: Option<ExpressionGroup>,
      body: Vec<PsmStatementGroup>,
    },
    // WHILE cond DO stmts END WHILE
    WhileStatement {
      condition: Option<ExpressionGroup>,
      body: Vec<PsmStatementGroup>,
    },
    // label: LOOP|WHILE|REPEAT|BEGIN stmts END ... label
    LabeledStatement {
      label: Option<CanBeIdentifierGroup>,
      body: Option<PsmStatementGroup>,
    },
    // LOOP stmts END LOOP
    LoopStatement {
      body: Vec<PsmStatementGroup>,
    },
    // REPEAT stmts UNTIL cond END REPEAT
    RepeatStatement {
      body: Vec<PsmStatementGroup>,
      condition: Option<ExpressionGroup>,
    },
    // ITERATE label: restart current loop iteration
    IterateStatement {
      label: Option<CanBeIdentifierGroup>,
    },
    // LEAVE label: exit current loop or BEGIN block
    LeaveStatement {
      label: Option<CanBeIdentifierGroup>,
    },
    // FOR var AS [cursor CURSOR FOR] select DO stmts END FOR: cursor for-loop
    ForStatement {
      variable: Option<CanBeIdentifierGroup>,
      query: Option<QueryGroup>,
      body: Vec<PsmStatementGroup>,
    },
    // DECLARE {CONTINUE|EXIT|UNDO} HANDLER FOR condition handler
    DeclareHandlerStatement {
      handler_type: Option<CanBeIdentifierGroup>,
      condition: Option<ExpressionGroup>,
      body: Option<StatementGroup>,
    },
    // CASE [val] WHEN cond THEN stmts... [ELSE stmts] END CASE
    CaseStatement {
      operand: Option<ExpressionGroup>,
      else_body: Vec<PsmStatementGroup>,
    },
    // SIGNAL condition_name [SET item = value, ...]
    SignalStatement {
      condition: Option<CanBeIdentifierGroup>,
      set_items: Vec<ExpressionGroup>,
    },
    // RESIGNAL [condition_name] [SET item = value, ...]
    ResignalStatement {
      condition: Option<CanBeIdentifierGroup>,
      set_items: Vec<ExpressionGroup>,
    },
    // GET [CURRENT | STACKED] DIAGNOSTICS
    GetDiagnosticsStatement {
      // Diagnostic item assignments
      items: Vec<ExpressionGroup>,
    },
  }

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
    // FOR JSON <AUTO|PATH>
    ForJsonClause {
      mode: Option<Identifier>,
    },
    // FOR XML <RAW|AUTO|EXPLICIT|PATH>
    ForXmlClause {
      mode: Option<Identifier>,
    },
    // OPTION (hint, ...)
    OptionClause {
      expressions: Vec<ExpressionGroup>,
    },
    // EXEC[UTE]
    ExecStatement {
      expressions: Vec<ExpressionGroup>,
    },
    // IF ... [ELSE ...]
    IfStatement {
      condition: Option<ExpressionGroup>,
      statements: Vec<StatementGroup>,
    },
    // GO [count]
    BatchSeparator {
      count: Option<ExpressionGroup>,
    },
    // THROW
    ThrowStatement {
      // Error number (integer literal)
      error_number: Option<LiteralNodeGroup>,
      // Error message (string literal)
      message: Option<LiteralNodeGroup>,
      // Error state (integer literal)
      state: Option<LiteralNodeGroup>,
    },
    // RAISERROR (...)
    RaiserrorStatement {
      // Message and arguments
      arguments: Vec<ExpressionGroup>,
    },
    // WAITFOR DELAY|TIME 'time' | WAITFOR (receive_statement) [, TIMEOUT n]
    WaitforStatement {
      kind: Option<CanBeIdentifierGroup>,
      target: Option<ExpressionGroup>,
    },
    // PRINT expr
    PrintStatement {
      // Value to print
      value: Option<ExpressionGroup>,
    },
    // DBCC
    DbccStatement {
      // DBCC command name
      command: Option<CanBeIdentifierGroup>,
    },
    // RECONFIGURE [WITH OVERRIDE]
    ReconfigureStatement {
      with_override: Option<NodeGroup>,
    },
    // UPDATE STATISTICS
    UpdateStatisticsStatement {
      // Target table
      table: Option<NameReferenceGroup>,
    },
    // BACKUP
    BackupStatement {
      // Database or log name
      database: Option<CanBeIdentifierGroup>,
    },
    // RESTORE
    #[group(StatementGroup)]
    RestoreStatement {
      // Database name
      database: Option<CanBeIdentifierGroup>,
      // Target table (Databricks RESTORE TABLE)
      table: Option<NameReferenceGroup>,
    },
    // CLONE t SHALLOW CLONE source_t [AT|BEFORE (TIMESTAMP|VERSION => val)] (Databricks)
    #[group(StatementGroup)]
    CloneStatement {
      target: Option<NameReferenceGroup>,
      source: Option<NameReferenceGroup>,
    },
    // DISPLAY t (Databricks notebook display command)
    #[group(StatementGroup)]
    DisplayStatement {
      target: Option<ExpressionGroup>,
    },
    // BULK INSERT table FROM 'file' WITH (options) (T-SQL)
    BulkInsertStatement {
      table: Option<NameReferenceGroup>,
      file: Option<LiteralNodeGroup>,
    },
    // CHECKPOINT
    CheckpointStatement {
      // Optional database name
      database: Option<CanBeIdentifierGroup>,
    },
    // FORCE CHECKPOINT [database] (DuckDB)
    DuckdbForceCheckpointStatement {
      database: Option<CanBeIdentifierGroup>,
    },
    // SUMMARIZE [TABLE] name (DuckDB)
    DuckdbSummarizeStatement {
      table: Option<NameReferenceGroup>,
    },
    // CREATE [OR REPLACE] [PERSISTENT] SECRET [IF NOT EXISTS] [name] (TYPE t, ...) (DuckDB)
    DuckdbCreateSecretStatement {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<CanBeIdentifierGroup>,
      secret_type: Option<CanBeIdentifierGroup>,
      options: Vec<ExpressionGroup>,
    },
    // DROP SECRET [IF EXISTS] name (DuckDB)
    DuckdbDropSecretStatement {
      if_exists: Option<IfExistsClause>,
      name: Option<CanBeIdentifierGroup>,
    },
    // RECEIVE
    ReceiveStatement {
      // Source queue reference (after FROM)
      queue: Option<NameReferenceGroup>,
      // Optional INTO table clause
      into_clause: Option<IntoClause>,
      // Optional WHERE filter
      where_clause: Option<WhereClause>,
    },
    // SEND
    SendStatement {
      // Conversation handle expression(s)
      conversations: Vec<ExpressionGroup>,
    },
    // END CONVERSATION
    EndConversationStatement {
      // Conversation handle expression
      handle: Option<ExpressionGroup>,
    },
    // T-SQL CREATE <object>
    CreateObjectStatement {
      name: Option<NameReferenceGroup>,
    },
    // T-SQL ALTER <object>
    AlterObjectStatement {
      name: Option<NameReferenceGroup>,
    },
    // ENABLE TRIGGER name [, name] ON table (T-SQL)
    EnableStatement {
      triggers: Vec<NameReferenceGroup>,
      table: Option<NameReferenceGroup>,
    },
    // DISABLE TRIGGER name [, name] ON table (T-SQL)
    DisableStatement {
      triggers: Vec<NameReferenceGroup>,
      table: Option<NameReferenceGroup>,
    },
    // OPEN cursor_name (ISO SQL cursor management)
    OpenStatement {
      // Cursor or key name being opened
      cursor: Option<CanBeIdentifierGroup>,
    },
    // CLOSE cursor_name (ISO SQL cursor management)
    CloseStatement {
      // Cursor name being closed
      cursor: Option<CanBeIdentifierGroup>,
    },
    // SET TRANSACTION ISOLATION LEVEL ... (ISO SQL F111)
    SetTransactionStatement {
      isolation_level: Option<CanBeIdentifierGroup>,
    },
    // DENY
    #[group(StatementGroup, DclStatementGroup)]
    DenyStatement {
      // Privileges or roles being denied
      privileges: Option<PrivilegeList>,
      // Optional ON target clause
      on_target: Option<GrantTargetClause>,
      // Grantees in TO clause
      to_grantees: Option<GranteeList>,
    },
    // RETURN [expr]
    ReturnStatement {
      value: Option<ExpressionGroup>,
    },
    // PERIOD FOR SYSTEM_TIME (...)
    #[group(ColumnConstraintGroup)]
    PeriodForSystemTimeClause {
      columns: Vec<NameReferenceGroup>,
    },
    // Inline INDEX definition in CREATE TABLE
    #[group(TableIndexGroup)]
    InlineIndexDefinition {
      name: Option<Identifier>,
      columns: Vec<NameReferenceGroup>,
    },
    // ALTER TABLE ADD [COLUMN] [IF NOT EXISTS] name type [constraints]
    AlterTableAddColumnClause {
      if_not_exists: Option<IfNotExistsClause>,
      column: Option<ColumnDefinition>,
    },
    // ALTER TABLE DROP [COLUMN] [IF EXISTS] name [CASCADE|RESTRICT]
    AlterTableDropColumnClause {
      if_exists: Option<IfExistsClause>,
      column: Option<Identifier>,
      behavior: Option<DropBehaviorClause>,
    },
    // ALTER GROUP ADD USER name
    AlterGroupAddUserClause {
      name: Option<NameReferenceGroup>,
    },
    // ALTER GROUP DROP USER name
    AlterGroupDropUserClause {
      name: Option<NameReferenceGroup>,
    },
    // ALTER USER RENAME TO name
    AlterUserRenameClause {
      new_name: Option<NameReferenceGroup>,
    },
    // ALTER USER name IDENTIFIED BY password (Oracle, MySQL)
    AlterUserIdentifiedByClause {
      password: Option<ExpressionGroup>,
    },
    // ALTER ROLE RENAME TO name
    AlterRoleRenameClause {
      new_name: Option<NameReferenceGroup>,
    },
    // ALTER TABLE RENAME [TO|AS] name
    AlterTableRenameClause {
      new_name: Option<NameReferenceGroup>,
    },
    // ALTER TABLE SWAP WITH other_table (Snowflake)
    AlterTableSwapWithClause {
      other_table: Option<Identifier>,
    },
    // ALTER TABLE RENAME COLUMN old TO new
    AlterTableRenameColumnClause {
      old_name: Option<Identifier>,
      new_name: Option<Identifier>,
    },
    // ALTER TABLE DROP CONSTRAINT [IF EXISTS] name [CASCADE|RESTRICT]
    AlterTableDropConstraintClause {
      if_exists: Option<IfExistsClause>,
      name: Option<Identifier>,
      behavior: Option<DropBehaviorClause>,
    },
    // ALTER TABLE ADD PERIOD FOR SYSTEM_TIME (begin_col, end_col) - ISO SQL T151
    AlterTableAddPeriodClause {
      period_clause: Option<PeriodForSystemTimeClause>,
    },
    // ALTER TABLE ADD CONSTRAINT name <constraint>
    AlterTableAddConstraintClause {
      name: Option<Identifier>,
      constraint: Option<ColumnConstraintGroup>,
    },
    // ALTER TABLE ALTER [COLUMN] col <action>
    AlterTableAlterColumnClause {
      column: Option<Identifier>,
      action: Option<ClauseGroup>,
    },
    // SET DEFAULT expr
    AlterColumnSetDefault {
      value: Option<ExpressionGroup>,
    },
    // DROP DEFAULT
    AlterColumnDropDefault {},
    // SET NOT NULL
    AlterColumnSetNotNull {},
    // DROP NOT NULL
    AlterColumnDropNotNull {},
    // SET GENERATED - ISO SQL F386 set identity column generation type (ALWAYS | BY DEFAULT)
    AlterColumnSetGenerated {
      generation: Option<CanBeIdentifierGroup>,
    },
    // DROP IDENTITY - ISO SQL F384
    AlterColumnDropIdentity {},
    // DROP EXPRESSION - ISO SQL F385
    AlterColumnDropExpression {},
    // ALTER DOMAIN: SET DEFAULT expr
    AlterDomainSetDefaultClause {
      // Default value expression
      value: Option<ExpressionGroup>,
    },
    // ALTER DOMAIN: DROP DEFAULT
    AlterDomainDropDefaultClause {},
    // ALTER DOMAIN: SET NOT NULL
    AlterDomainSetNotNullClause {},
    // ALTER DOMAIN: DROP NOT NULL
    AlterDomainDropNotNullClause {},
    // ALTER DOMAIN: ADD CONSTRAINT name CHECK (expr) (ISO SQL)
    AlterDomainAddConstraintClause {
      name: Option<CanBeIdentifierGroup>,
      // CHECK (condition) expression
      condition: Option<ExpressionGroup>,
    },
    // ALTER DOMAIN: DROP CONSTRAINT name [RESTRICT|CASCADE]
    AlterDomainDropConstraintClause {
      name: Option<CanBeIdentifierGroup>,
    },
    // TYPE type [USING expr] / SET DATA TYPE type
    AlterColumnType {
      new_type: Option<DataType>,
    },
    // ALTER TABLE BACKUP {NO|YES}
    AlterTableBackupClause {
      value: Option<CanBeIdentifierGroup>,
    },
    // ALTER TABLE t APPEND FROM source
    AlterTableAppendFromClause {
      source: Option<NameReferenceGroup>,
    },
    // ALTER TABLE t ALTER DISTKEY col
    AlterTableDistKeyClause {
      column: Option<Identifier>,
    },
    // ALTER TABLE t ALTER DISTSTYLE {ALL|EVEN|KEY|AUTO}
    AlterTableDistStyleClause {
      style: Option<CanBeIdentifierGroup>,
    },
    // ALTER TABLE t ALTER SORTKEY (cols)
    AlterTableSortKeyClause {
      columns: Vec<ColumnDefinition>,
    },
    // ALTER COLUMN c COMMENT 'text' (Databricks/MySQL/ClickHouse)
    AlterColumnComment {
      comment: Option<StringLiteral>,
    },
    // ALTER COLUMN c FIRST | AFTER other_col (Databricks/MySQL/ClickHouse)
    AlterColumnPosition {
      after_column: Option<Identifier>,
    },
    // ALTER COLUMN c ENCODE encoding
    AlterColumnEncodeClause {
      encoding: Option<Identifier>,
    },
    // Databricks ALTER COLUMN col SET MASK policy [USING (cols)]
    DatabricksAlterColumnSetMaskClause {
      policy: Option<NameReferenceGroup>,
    },
    // Databricks ALTER COLUMN col DROP MASK
    DatabricksAlterColumnDropMaskClause {},
    // ALTER COLUMN col SET TAGS ('key' = 'val') / UNSET TAGS ('key')
    DatabricksAlterColumnSetTagsClause {
      tags: Vec<ExpressionGroup>,
    },
    DatabricksAlterColumnUnsetTagsClause {
      tags: Vec<ExpressionGroup>,
    },
    // ALTER TYPE ... ADD VALUE 'str' [IF NOT EXISTS] [BEFORE|AFTER 'str']
    AlterTypeAddValueClause {
      if_not_exists: Option<IfNotExistsClause>,
      value: Option<StringLiteral>,
      // BEFORE or AFTER keyword indicating neighbor position
      neighbor_position: Option<CanBeIdentifierGroup>,
      // The neighbor enum value literal (BEFORE/AFTER 'existing_val')
      neighbor: Option<StringLiteral>,
    },
    // ALTER TYPE ... RENAME VALUE 'old' TO 'new'
    AlterTypeRenameValueClause {
      old_value: Option<StringLiteral>,
      new_value: Option<StringLiteral>,
    },
    // ALTER TYPE ... ADD ATTRIBUTE name type
    AlterTypeAddAttributeClause {
      name: Option<Identifier>,
      new_type: Option<DataType>,
    },
    // ALTER TYPE ... DROP ATTRIBUTE [IF EXISTS] name [CASCADE|RESTRICT]
    AlterTypeDropAttributeClause {
      if_exists: Option<IfExistsClause>,
      name: Option<Identifier>,
      behavior: Option<DropBehaviorClause>,
    },
    // CHANGE [COLUMN] old new type (Hive)
    AlterTableChangeColumnClause {
      old_name: Option<Identifier>,
      new_name: Option<Identifier>,
      new_type: Option<DataType>,
    },
    // SET LOCATION '/path' (Hive, Redshift)
    AlterSetLocationClause {
      path: Option<StringLiteral>,
    },
    // SET FILEFORMAT format (Hive)
    AlterSetFileformatClause {
      format: Option<CanBeIdentifierGroup>,
    },
    // TOUCH [PARTITION (...)] (Hive)
    AlterTouchClause {
      partition: Option<ExpressionGroup>,
    },
    // ARCHIVE PARTITION (...) (Hive)
    AlterArchiveClause {
      partition: Option<ExpressionGroup>,
    },
    // UNARCHIVE PARTITION (...) (Hive)
    AlterUnarchiveClause {
      partition: Option<ExpressionGroup>,
    },
    // COMPACT 'type' (Hive)
    AlterCompactClause {
      compact_type: Option<LiteralNodeGroup>,
    },
    // NOT SKEWED | NOT STORED AS DIRECTORIES (Hive)
    AlterNotSkewedClause {},
    // EXCHANGE PARTITION (...) WITH TABLE t (Hive)
    AlterExchangePartitionClause {
      table: Option<NameReferenceGroup>,
    },
    // REPLACE COLUMNS (col_def [, ...]) (Hive)
    AlterReplaceColumnsClause {
      columns: Vec<ColumnDefinition>,
    },
    // SET TBLPROPERTIES (...) (Hive)
    AlterSetTblpropertiesClause {
      properties: Option<ExpressionGroup>,
    },
    AlterUnsetTblpropertiesClause {
      properties: Option<ExpressionGroup>,
    },
    AlterSetTagsClause {
      tags: Vec<ExpressionGroup>,
    },
    AlterUnsetTagsClause {
      tags: Vec<ExpressionGroup>,
    },
    AlterSetRowFilterClause {
      function: Option<NameReferenceGroup>,
      columns: Vec<NameReferenceGroup>,
    },
    AlterDropRowFilterClause {},
    // SET SERDEPROPERTIES (...) (Hive)
    AlterSetSerdepropertiesClause {
      properties: Option<ExpressionGroup>,
    },
    // SET SCHEMA name
    AlterSetSchemaClause {
      schema: Option<Identifier>,
    },
    // SET TABLESPACE name
    AlterSetTablespaceClause {
      tablespace: Option<Identifier>,
    },
    // SET AUTHORIZATION [USER|ROLE] name
    AlterSetAuthorizationClause {
      grantee: Option<Identifier>,
    },
    // SET PROPERTIES (key = val, ...)
    AlterSetPropertiesClause {
      properties: Option<ExpressionGroup>,
    },
    // OWNER TO name
    AlterOwnerToClause {
      role: Option<Identifier>,
    },
    // COMPILE
    AlterCompileClause {},
    // ENABLE [NOVALIDATE] - NOVALIDATE skips constraint validation on enable
    AlterEnableClause {
      novalidate: Option<CanBeIdentifierGroup>,
    },
    // DISABLE
    AlterDisableClause {},
    // ENABLE TRIGGER name | ENABLE TRIGGER ALL
    AlterEnableTriggerClause {
      trigger: Option<Identifier>,
    },
    // DISABLE TRIGGER name | DISABLE TRIGGER ALL
    AlterDisableTriggerClause {
      trigger: Option<Identifier>,
    },
    // ENABLE KEYS (MySQL)
    AlterEnableKeysClause {},
    // DISABLE KEYS (MySQL)
    AlterDisableKeysClause {},
    // ENABLE [CONSTRAINT] name (Oracle)
    AlterEnableConstraintClause {
      name: Option<ConstraintName>,
    },
    // DISABLE [CONSTRAINT] name (Oracle)
    AlterDisableConstraintClause {
      name: Option<ConstraintName>,
    },
    // Oracle MODIFY (col_def [, ...]) clause
    OracleAlterModifyClause {
      columns: Vec<ColumnDefinition>,
    },
    // Oracle MODIFY CONSTRAINT name ENABLE|DISABLE clause
    OracleModifyConstraintClause {
      name: Option<ConstraintName>,
    },
    // Oracle SET UNUSED [COLUMN] col [CASCADE CONSTRAINTS] clause
    OracleSetUnusedClause {
      column: Option<Identifier>,
    },
    // Oracle DROP UNUSED COLUMNS clause
    OracleDropUnusedColumnsClause {},
    // Oracle DROP PARTITION name clause
    OracleDropPartitionClause {
      partition: Option<CanBeIdentifierGroup>,
    },
    // Oracle INMEMORY [MEMCOMPRESS ...] [PRIORITY ...] table property
    OracleInmemoryProperty {
      options: Vec<CanBeIdentifierGroup>,
    },
    // Oracle ORGANIZATION {INDEX|EXTERNAL|HEAP} [...] table property
    OracleOrganizationProperty {
      kind: Option<CanBeIdentifierGroup>,
    },
    // Oracle LOGGING table/index storage property
    OracleLoggingProperty {},
    // Oracle NOLOGGING table/index storage property
    OracleNologgingProperty {},
    // Oracle ROW ARCHIVAL ILM row-level archival property
    OracleRowArchivalProperty {},
    // Oracle MEMOPTIMIZE FOR {READ|WRITE} MemOptimized Rowstore property
    OracleMemoptimizeProperty {
      direction: Option<CanBeIdentifierGroup>,
    },
    // Oracle SHARING = {METADATA|DATA|EXTENDED DATA|NONE} application container sharing
    OracleSharingProperty {
      mode: Option<CanBeIdentifierGroup>,
    },
    // Oracle LOGICAL REPLICATION [ALLOW_NOVALIDATE_FK] ENABLED|DISABLED
    OracleLogicalReplicationProperty {
      enabled: Option<CanBeIdentifierGroup>,
    },
    // Oracle ATTRIBUTE CLUSTERING BY (...) table property
    OracleAttributeClusteringProperty {
      columns: Vec<NameReferenceGroup>,
    },
    // Oracle FLASHBACK ARCHIVE [archive_name] table property
    OracleFlashbackArchiveProperty {
      name: Option<CanBeIdentifierGroup>,
    },
    // Oracle NESTED TABLE col STORE AS nt_name after column list
    OracleNestedTableProperty {
      column: Option<Identifier>,
      store_as: Option<Identifier>,
    },
    // Oracle CREATE BLOCKCHAIN TABLE modifier keyword
    OracleBlockchainTableModifier {},
    // Oracle ILM ADD POLICY ... table / index property
    OracleIlmProperty {
      policy: Option<ExpressionGroup>,
    },
    // Oracle PARTITIONSET BY ... (sharded table)
    OraclePartitionsetProperty {
      columns: Vec<NameReferenceGroup>,
    },
    // Oracle ANNOTATIONS (name) column / index annotation clause
    OracleAnnotationsClause {
      annotations: Vec<ExpressionGroup>,
    },
    // Oracle INDEXTYPE IS schema.type domain index type clause
    OracleIndextypeClause {
      name: Option<NameReferenceGroup>,
    },
    // Oracle OBJECT IDENTIFIER IS PRIMARY KEY / SYSTEM GENERATED after OF type clause
    OracleObjectIdentifierClause {
      kind: Option<CanBeIdentifierGroup>,
    },
    // Oracle XMLTYPE col STORE AS CLOB / BINARY XML / OBJECT RELATIONAL XMLType storage
    OracleXmltypeStorageProperty {
      storage_type: Option<CanBeIdentifierGroup>,
    },
    // Oracle EXTERNAL PARTITION ATTRIBUTES (...) external table partition specification
    OracleExternalPartitionProperty {
      attributes: Option<ExpressionGroup>,
    },
    // MySQL MODIFY [COLUMN] col_def [FIRST|AFTER col] clause
    MysqlAlterModifyColumnClause {
      column: Option<ColumnDefinition>,
    },
    // MySQL CHANGE [COLUMN] old new col_def [FIRST|AFTER col] clause
    MysqlAlterChangeColumnClause {
      old_name: Option<Identifier>,
      column: Option<ColumnDefinition>,
    },
    // MySQL DROP PRIMARY KEY clause
    MysqlAlterDropPrimaryKeyClause {},
    // MySQL DROP FOREIGN KEY name clause
    MysqlAlterDropForeignKeyClause {
      name: Option<Identifier>,
    },
    // MySQL DROP INDEX/KEY name clause
    MysqlAlterDropIndexClause {
      name: Option<Identifier>,
    },
    // MySQL CONVERT TO CHARACTER SET [COLLATE] clause
    MysqlAlterConvertCharsetClause {
      charset: Option<CanBeIdentifierGroup>,
      collation: Option<CanBeIdentifierGroup>,
    },
    // MySQL ADD [UNIQUE] INDEX/KEY clause
    MysqlAlterAddIndexClause {
      name: Option<CanBeIdentifierGroup>,
    },
    // MySQL DROP CHECK name clause
    AlterTableDropCheckClause {
      name: Option<Identifier>,
    },
    // MySQL ALTER CHECK name ENFORCED|NOT ENFORCED clause
    AlterTableAlterCheckClause {
      name: Option<Identifier>,
      // ENFORCED or NOT ENFORCED
      enforced: Option<EnforcedClause>,
    },
    // MySQL single partition definition (PARTITION name VALUES LESS THAN (n) | VALUES IN (...))
    MysqlPartitionDefinition {
      name: Option<CanBeIdentifierGroup>,
      // VALUES LESS THAN (...) or VALUES IN (...) range/list bound
      values: Option<ExpressionGroup>,
    },
    // MySQL ADD PARTITION (partition_definition)
    MysqlAlterAddPartitionClause {
      partitions: Vec<MysqlPartitionDefinition>,
    },
    // MySQL DROP PARTITION name [, name ...]
    MysqlAlterDropPartitionClause {
      names: Vec<CanBeIdentifierGroup>,
    },
    // MySQL TRUNCATE PARTITION name [, name ...]
    MysqlAlterTruncatePartitionClause {
      names: Vec<CanBeIdentifierGroup>,
    },
    // MySQL REORGANIZE PARTITION names INTO (partition_defs)
    MysqlAlterReorganizePartitionClause {
      names: Vec<CanBeIdentifierGroup>,
      partitions: Vec<MysqlPartitionDefinition>,
    },
    // MySQL ALGORITHM = INPLACE|COPY|INSTANT|DEFAULT
    MysqlAlgorithmProperty {
      algorithm: Option<CanBeIdentifierGroup>,
    },
    // MySQL LOCK = NONE|SHARED|EXCLUSIVE|DEFAULT
    MysqlLockProperty {
      lock_mode: Option<CanBeIdentifierGroup>,
    },
    // MySQL ADD COLUMN (col1 type, col2 type): parenthesized multi-column form
    MysqlAlterAddMultipleColumnsClause {
      columns: Vec<ColumnDefinition>,
    },
    // MySQL LOCK IN SHARE MODE locking clause
    MysqlLockInShareModeClause {},
    // ALTER SEQUENCE ... INCREMENT [BY] n
    AlterSequenceIncrementByClause {
      value: Option<NumberLiteral>,
    },
    // ALTER SEQUENCE ... RESTART [WITH n]
    AlterSequenceRestartClause {
      value: Option<NumberLiteral>,
    },
    // ALTER SEQUENCE ... OWNED BY table.column
    AlterSequenceOwnedByClause {
      name: Option<NameReferenceGroup>,
    },
    // ALTER SEQUENCE ... MINVALUE n
    AlterSequenceMinvalueClause {
      value: Option<NumberLiteral>,
    },
    // ALTER SEQUENCE ... MAXVALUE n
    AlterSequenceMaxvalueClause {
      value: Option<NumberLiteral>,
    },
    // ALTER SEQUENCE ... NO MINVALUE
    AlterSequenceNoMinvalueClause {},
    // ALTER SEQUENCE ... NO MAXVALUE
    AlterSequenceNoMaxvalueClause {},
    // ALTER SEQUENCE ... CACHE n
    AlterSequenceCacheClause {
      value: Option<NumberLiteral>,
    },
    // ALTER SEQUENCE ... NO CYCLE
    AlterSequenceNoCycleClause {},
    // ALTER SEQUENCE ... START WITH n
    AlterSequenceStartWithClause {
      value: Option<NumberLiteral>,
    },
    // T-SQL WITH {CHECK|NOCHECK} {CHECK|NOCHECK|ADD} ... clause
    TsqlAlterWithCheckClause {
      name: Option<Identifier>,
    },
    // T-SQL NOCHECK CONSTRAINT {name|ALL} clause
    TsqlAlterNocheckConstraintClause {
      name: Option<Identifier>,
    },
    // T-SQL ENABLE|DISABLE TRIGGER|CHANGE_TRACKING clause
    TsqlAlterEnableDisableClause {
      name: Option<CanBeIdentifierGroup>,
    },
    // T-SQL SWITCH [PARTITION expr] TO table [PARTITION expr] clause
    TsqlAlterSwitchPartitionClause {
      target: Option<NameReferenceGroup>,
    },
    // T-SQL REBUILD [WITH (...)] clause (ALTER TABLE or ALTER INDEX)
    TsqlAlterRebuildClause {
      partition: Option<ExpressionGroup>,
    },
    // T-SQL DISABLE on ALTER INDEX
    TsqlAlterIndexDisableClause {},
    // MASKED WITH (...)
    #[group(ColumnConstraintGroup)]
    MaskedConstraint {
      function: Option<ExpressionGroup>,
    },
    // ON [PRIMARY] / TEXTIMAGE_ON [PRIMARY]
    #[group(TablePropertyGroup)]
    FilegroupProperty {
      name: Option<CanBeIdentifierGroup>,
    },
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
    // BIN BY time_col BUCKETS n (Databricks time series)
    BinByClause {
      col: Option<ExpressionGroup>,
      buckets: Option<ExpressionGroup>,
    },
    // CLUSTER BY col1, col2 (Hive)
    ClusterByClause {
      items: Vec<ExpressionGroup>,
    },
    // LIMIT 10 [, 20] [BY cols]
    LimitClause {
      count: Option<ExpressionGroup>,
      offset: Option<ExpressionGroup>,
      limit_by: Option<LimitByClause>,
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
    // FORMAT 'YYYY-MM-DD' inside CAST / TRY_CAST, or FORMAT TabSeparated (ClickHouse)
    FormatClause {
      format: Option<LiteralNodeGroup>,
      name: Option<CanBeIdentifierGroup>,
    },
    // ALTER TABLE t SET (...) / RESET (...) (DuckDB 1.5+ table options)
    DuckdbAlterTableSetClause {
      options: Vec<ExpressionGroup>,
    },
    DuckdbAlterTableResetClause {
      options: Vec<CanBeIdentifierGroup>,
    },
    // BY NAME / BY POSITION (DuckDB INSERT column matching mode)
    DuckdbInsertByNameClause {},
    DuckdbInsertByPositionClause {},
    // #1 column ordinal reference in ORDER BY (DuckDB)
    DuckdbHashOrdinalExpression {
      ordinal: Option<ExpressionGroup>,
    },
    // SEPARATOR ',' inside GROUP_CONCAT(col ORDER BY col SEPARATOR ',') (MySQL)
    SeparatorClause {
      separator: Option<ExpressionGroup>,
    },
    // INTO var1, var2 (MySQL SELECT INTO user variables)
    MysqlSelectIntoVariablesClause {
      variables: Vec<ExpressionGroup>,
    },
    // INTO DUMPFILE 'file' (MySQL binary dump)
    DumpfileClause {
      path: Option<LiteralNodeGroup>,
    },
    // INTO OUTFILE 'file' [TRUNCATE] [COMPRESSION type [LEVEL n]] (ClickHouse)
    OutfileClause {
      path: Option<LiteralNodeGroup>,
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
    // FROM|TO [PROGRAM] <path|identifier|subquery> inside COPY statement
    CopyDirectionClause {
      path: Option<LiteralNodeGroup>,
      reference: Option<NameReferenceGroup>,
      query: Option<SubqueryExpression>,
    },
    // [WITH] (<options>) after direction in COPY statement
    CopyOptionsClause {
      options: Vec<ExpressionGroup>,
    },
    // DELETING WHERE (condition): Snowflake incremental INSERT
    DeletingWhereClause {
      condition: Option<ExpressionGroup>,
    },
    // INTO target [(col1, col2)]
    IntoClause {
      table: Option<TableExpressionGroup>,
      columns: Vec<NameReferenceGroup>,
    },
    // @ branch_name (Trino/Iceberg branch reference in DML)
    #[group(CanBeIdentifierGroup)]
    IcebergBranchClause {
      name: Option<CanBeIdentifierGroup>,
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
    // RENAME PARTITION (col=old_val) TO (col=new_val) (Databricks/Hive)
    RenamePartitionClause {
      from: Option<ExpressionGroup>,
      to: Option<ExpressionGroup>,
    },
    // SET SERDE 'class' [WITH SERDEPROPERTIES (...)]
    SetSerdeClause {
      serde: Option<LiteralNodeGroup>,
    },
    // RENAME CONSTRAINT old_c TO new_c
    RenameConstraintClause {
      from: Option<Identifier>,
      to: Option<Identifier>,
    },
    // VALIDATE CONSTRAINT fk_c
    ValidateConstraintClause {
      name: Option<Identifier>,
    },
    // [NO] {ENABLE | DISABLE | FORCE} ROW LEVEL SECURITY
    RowLevelSecurityClause {
      no: Option<KeywordNo>,
      action: Option<CanBeIdentifierGroup>,
    },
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
    // MATCH_CONDITION (cond) (Snowflake ASOF JOIN condition clause)
    #[group(JoinClauseGroup)]
    MatchConditionClause {
      condition: Option<ExpressionGroup>,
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
    // REFERENCING clause in trigger - ISO SQL F111 transition variable names
    TriggerReferencingClause {
      references: Vec<ExpressionGroup>,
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
    // EXECUTE { FUNCTION | PROCEDURE } name [(args)] trigger body
    TriggerExecuteClause {
      name: Option<NameReferenceGroup>,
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
    // ON CONFLICT [(col)] [ON CONSTRAINT name] DO UPDATE SET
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
    // OVERRIDING { SYSTEM | USER } VALUE clause in INSERT (SQL:2003 identity column)
    OverridingValueClause {
      kind: Option<CanBeIdentifierGroup>,
    },
    // WITH SYSTEM VERSIONING clause on CREATE/ALTER TABLE (ISO SQL T151 system-versioned temporal tables)
    WithSystemVersioningClause {
      options: Vec<ExpressionGroup>,
    },
    // WITH DATA / WITH NO DATA clause on CREATE TABLE AS ... or REFRESH
    WithDataClause {
      no_data: Option<KeywordNot>,
    },
    // WITH OIDS clause (deprecated Postgres option)
    WithOidsClause {},
    // WITH [CASCADED | LOCAL] CHECK OPTION clause on CREATE VIEW (ISO SQL F221)
    WithCheckOptionClause {
      scope: Option<CanBeIdentifierGroup>,
    },
    // WITH TOTALS modifier on GROUP BY clause (ClickHouse)
    WithTotalsClause {},
    WithRollupClause {},
    WithCubeClause {},
    // NULLS [NOT] DISTINCT clause on CREATE INDEX (PostgreSQL 15+)
    NullsDistinctClause {
      negated: Option<KeywordNot>,
    },
    // [NOT] MATERIALIZED hint on a CTE (PostgreSQL, SQLite)
    MaterializedClause {
      negated: Option<KeywordNot>,
    },
    // [NOT] DEFERRABLE constraint timing modifier (ISO SQL)
    DeferrabilityClause {
      negated: Option<KeywordNot>,
    },
    // INITIALLY { DEFERRED | IMMEDIATE } constraint timing modifier (ISO SQL)
    InitiallyClause {
      timing: Option<CanBeIdentifierGroup>,
    },
    // [NOT] ENFORCED constraint enforcement modifier (ISO SQL)
    EnforcedClause {
      negated: Option<KeywordNot>,
    },
    // NO INHERIT constraint modifier (PostgreSQL)
    NoInheritClause {},
    // NOT FOR REPLICATION constraint modifier (T-SQL)
    NotForReplicationClause {},
    // MATCH { FULL | PARTIAL | SIMPLE } referential match type in REFERENCES constraint (ISO SQL)
    FkMatchClause {
      match_type: Option<FkMatchKeywordGroup>,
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
    // SELECT * RENAME(col AS alias, ...) (Snowflake)
    SelectRenameClause {
      expressions: Vec<ExpressionGroup>,
    },
    #[group(ExpressionGroup)]
    SelectReplaceClause {
      expression: Option<ExpressionGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    ModelClause {
      rules: Vec<ExpressionGroup>,
    },
    // WITH READ ONLY (Oracle inline view constraint)
    ReadOnlyClause {},
    // WITH OFFSET [AS alias] (BigQuery UNNEST with positional index column)
    WithOffsetClause {
      alias: Option<CanBeIdentifierGroup>,
    },
    // NEAREST ON (cols) MATCH (expr) (Trino nearest join qualifier)
    NearestJoinClause {
      on_cols: Option<ExpressionGroup>,
      match_expr: Option<ExpressionGroup>,
    },
    // TABLESAMPLE [method] (size [PERCENT|ROWS])
    TableSampleClause {
      method: Option<CanBeIdentifierGroup>,
      size: Option<ExpressionGroup>,
      unit: Option<TableSampleUnitKeywordGroup>,
    },
    // BUCKET x OUT OF y [ON col] inside TABLESAMPLE (Spark/Hive bucket sampling)
    BucketSampleClause {
      bucket: Option<ExpressionGroup>,
      total: Option<ExpressionGroup>,
      column: Option<NameReferenceGroup>,
    },
    // FOR SYSTEM_TIME {AS OF expr | FROM e1 TO e2 | BETWEEN e1 AND e2 | ALL} - ISO SQL T002/T003/T004
    ForSystemTimeClause {
      expressions: Vec<ExpressionGroup>,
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
    // CORRESPONDING [BY (col, ...)] - ISO SQL F301 set operation column matching by name
    CorrespondingClause {
      columns: Vec<NameReferenceGroup>,
    },
    // BigQuery pipe operator `|> WHERE/SELECT/EXTEND/...`
    PipeOperatorClause {
      select_clause: Option<SelectClause>,
      where_clause: Option<WhereClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      expressions: Vec<ExpressionGroup>,
    },
    // ClickHouse `PREWHERE expr`
    PrewhereClause {
      condition: Option<ExpressionGroup>,
    },
    // ClickHouse `LIMIT n BY cols`
    LimitByClause {
      count: Option<ExpressionGroup>,
      columns: Vec<ExpressionGroup>,
    },
    // ClickHouse `[LEFT|INNER] ARRAY JOIN`
    #[group(TableExpressionGroup)]
    ArrayJoinClause {
      table: Option<TableExpressionGroup>,
      arrays: Vec<ExpressionGroup>,
    },
    // ClickHouse `ORDER BY ... WITH FILL`
    WithFillClause {
      from_expr: Option<ExpressionGroup>,
      to_expr: Option<ExpressionGroup>,
      step_expr: Option<ExpressionGroup>,
      staleness_expr: Option<ExpressionGroup>,
    },
    // Inner clause of TimeTravelExpression / TableCopyClause
    TimeTravelClause {
      expressions: Vec<ExpressionGroup>,
    },
    // ClickHouse `ON CLUSTER c`
    OnClusterClause {
      cluster: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse column & table `TTL expr`
    #[group(ColumnConstraintGroup, TablePropertyGroup)]
    TtlClause {
      expression: Option<ExpressionGroup>,
    },
    // ClickHouse `PROJECTION p (SELECT ...)`
    #[group(TableIndexGroup)]
    ProjectionDefinition {
      name: Option<CanBeIdentifierGroup>,
      query: Option<QueryGroup>,
    },
    // Snowflake `ALTER TABLE t1 SWAP WITH t2`
    AlterTableSwapClause {
      target: Option<NameReferenceGroup>,
    },
    // Databricks/Spark `UNSET TBLPROPERTIES (...)`
    AlterTableUnsetPropertiesClause {
      properties: Vec<ExpressionGroup>,
    },
    // ClickHouse `ALTER TABLE ... UPDATE/DELETE`
    AlterTableMutationClause {
      set_clause: Option<SetClause>,
      where_clause: Option<WhereClause>,
    },
    // ClickHouse `CLEAR COLUMN [IF EXISTS] col [IN PARTITION expr]`
    AlterTableClearColumnClause {
      if_exists: Option<IfExistsClause>,
      column: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse `COMMENT COLUMN [IF EXISTS] col 'text'`
    AlterTableCommentColumnClause {
      if_exists: Option<IfExistsClause>,
      column: Option<CanBeIdentifierGroup>,
      comment: Option<LiteralNodeGroup>,
    },
    // ClickHouse `MODIFY COLUMN [IF EXISTS] col [type] [DEFAULT expr] [COMMENT 'text'] [CODEC] [TTL] [AFTER col | FIRST]`
    AlterTableModifyColumnClause {
      if_exists: Option<IfExistsClause>,
      column: Option<ColumnDefinition>,
    },
    // ClickHouse `MATERIALIZE COLUMN col [IN PARTITION expr]`
    AlterTableMaterializeColumnClause {
      column: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse `DETACH PARTITION|PART expr`
    AlterTableDetachPartitionClause {
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `DROP PARTITION|PART expr` / `DROP DETACHED PARTITION|PART [ALL|expr]`
    AlterTableDropPartitionClause {
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `ATTACH PARTITION|PART expr [FROM t]`
    AlterTableAttachPartitionClause {
      partition: Option<ExpressionGroup>,
      from: Option<NameReferenceGroup>,
    },
    // ClickHouse `REPLACE PARTITION expr FROM t`
    AlterTableReplacePartitionClause {
      partition: Option<ExpressionGroup>,
      from: Option<NameReferenceGroup>,
    },
    // ClickHouse `MOVE PARTITION|PART expr TO TABLE t | DISK 'name' | VOLUME 'name'`
    AlterTableMovePartitionClause {
      partition: Option<ExpressionGroup>,
      target: Option<ExpressionGroup>,
    },
    // ClickHouse `FREEZE [PARTITION expr] [WITH NAME 'name']`
    AlterTableFreezePartitionClause {
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `UNFREEZE [PARTITION expr] WITH NAME 'name'`
    AlterTableUnfreezePartitionClause {
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `FETCH PARTITION|PART expr FROM 'zk-path'`
    AlterTableFetchPartitionClause {
      partition: Option<ExpressionGroup>,
      path: Option<LiteralNodeGroup>,
    },
    // ClickHouse `ADD INDEX idx expr TYPE type GRANULARITY n`
    AlterTableAddIndexClause {
      name: Option<CanBeIdentifierGroup>,
      expression: Option<ExpressionGroup>,
    },
    // ClickHouse `DROP INDEX idx`
    AlterTableDropIndexClause {
      name: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse `MATERIALIZE INDEX idx [IN PARTITION expr]`
    AlterTableMaterializeIndexClause {
      name: Option<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `CLEAR INDEX idx IN PARTITION expr`
    AlterTableClearIndexClause {
      name: Option<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `ADD PROJECTION [IF NOT EXISTS] name (SELECT ...)`
    AlterTableAddProjectionClause {
      if_not_exists: Option<IfNotExistsClause>,
      name: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse `DROP PROJECTION [IF EXISTS] name`
    AlterTableDropProjectionClause {
      if_exists: Option<IfExistsClause>,
      name: Option<CanBeIdentifierGroup>,
    },
    // ClickHouse `MATERIALIZE PROJECTION name [IN PARTITION expr]`
    AlterTableMaterializeProjectionClause {
      name: Option<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `CLEAR PROJECTION name [IN PARTITION expr]`
    AlterTableClearProjectionClause {
      name: Option<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `ADD STATISTICS [IF NOT EXISTS] col TYPE stat_type`
    AlterTableAddStatisticsClause {
      columns: Vec<CanBeIdentifierGroup>,
    },
    // ClickHouse `MODIFY STATISTICS col TYPE stat_type`
    AlterTableModifyStatisticsClause {
      columns: Vec<CanBeIdentifierGroup>,
    },
    // ClickHouse `DROP STATISTICS [IF EXISTS] col`
    AlterTableDropStatisticsClause {
      columns: Vec<CanBeIdentifierGroup>,
    },
    // ClickHouse `CLEAR STATISTICS [IF EXISTS] col [IN PARTITION expr]`
    AlterTableClearStatisticsClause {
      columns: Vec<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // ClickHouse `MATERIALIZE STATISTICS col [IN PARTITION expr]`
    AlterTableMaterializeStatisticsClause {
      columns: Vec<CanBeIdentifierGroup>,
      partition: Option<ExpressionGroup>,
    },
    // Snowflake/Databricks `CLUSTER BY` / `DROP CLUSTERING KEY` / `RECLUSTER`
    AlterTableClusterByClause {
      expressions: Vec<ExpressionGroup>,
    },
    // BigQuery `BEGIN ... EXCEPTION WHEN ERROR`
    ExceptionClause {
      when_clauses: Vec<WhenClause>,
      statements: Vec<StatementGroup>,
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
  MemberOfExpression {
    operand: Option<ExpressionGroup>,
    value: Option<ExpressionGroup>,
  },
  // expr IS [NOT] A SET (Oracle)
  #[group(ExpressionGroup)]
  IsASetExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
  },
  // expr MULTISET {UNION|INTERSECT|EXCEPT} [ALL|DISTINCT] expr (Oracle)
  #[group(ExpressionGroup)]
  MultisetExpression {
    left: Option<ExpressionGroup>,
    right: Option<ExpressionGroup>,
  },
  // agg KEEP (DENSE_RANK FIRST|LAST ORDER BY ...) (Oracle)
  #[group(ExpressionGroup)]
  KeepExpression {
    aggregate: Option<ExpressionGroup>,
    rank: Option<CanBeIdentifierGroup>,
    order_by: Option<OrderByClause>,
  },
  // dt AT TIME ZONE 'UTC' (T-SQL)
  #[group(ExpressionGroup)]
  AtTimeZoneExpression {
    expressions: Vec<ExpressionGroup>,
  },
  // The timezone name/string in an AT TIME ZONE expression
  TimeZoneSpecification {
    name: Option<ExpressionGroup>,
  },

  // SQL:2023 PGQ Part 16 - Property Graph Query expressions
  // All graph pattern AST nodes (used in both GRAPH TABLE and MATCH_RECOGNIZE contexts)
  group GraphPatternGroup {
    // GRAPH TABLE (graph_name MATCH ...) - SQL:2023 PGQ
    #[group(ExpressionGroup)]
    GraphTableExpression {
      graph: Option<NameReferenceGroup>,
      match_clause: Option<GraphMatchClause>,
      columns: Option<GraphColumnsClause>,
    },
    // MATCH path_pattern [, path_pattern ...] inside GRAPH TABLE - SQL:2023 PGQ
    GraphMatchClause {
      patterns: Vec<GraphPathPattern>,
    },
    // Single path pattern inside MATCH, e.g (a)-[e]->(b) - SQL:2023 PGQ
    GraphPathPattern {
      nodes: Vec<GraphNodePattern>,
      edges: Vec<GraphEdgePattern>,
    },
    // (variable [IS label] [WHERE cond]) - SQL:2023 PGQ node element pattern
    GraphNodePattern {
      variable: Option<CanBeIdentifierGroup>,
      label: Option<GraphLabelFilter>,
      condition: Option<WhereClause>,
    },
    // -[variable [IS label]] [quantifier]-> - SQL:2023 PGQ edge element pattern
    GraphEdgePattern {
      variable: Option<CanBeIdentifierGroup>,
      label: Option<GraphLabelFilter>,
      quantifier: Option<GraphPathQuantifier>,
    },
    // IS label_name or :label_name - SQL:2023 PGQ label filter inside a pattern
    GraphLabelFilter {
      label: Option<CanBeIdentifierGroup>,
    },
    // {n,m} or {n,} or {n}: hop quantifier after an edge/path pattern - SQL:2023 PGQ
    GraphPathQuantifier {
      min: Option<NumberLiteral>,
      max: Option<NumberLiteral>,
    },
    // COLUMNS (col_expr [AS alias], ...) inside GRAPH TABLE - SQL:2023 PGQ
    GraphColumnsClause {
      columns: Vec<ExpressionGroup>,
    },
  }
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
  // col IS [NOT] JSON [VALUE|ARRAY|OBJECT|SCALAR] [WITH UNIQUE KEYS] (SQL:2023 T821-T826)
  #[group(ExpressionGroup)]
  IsJsonExpression {
    operand: Option<ExpressionGroup>,
    negated: Option<KeywordNot>,
  },
  // UNIQUE (subquery) - ISO SQL F291 uniqueness predicate (true if subquery has no duplicates)
  #[group(ExpressionGroup)]
  UniquePredicateExpression {
    subquery: Option<SubqueryExpression>,
  },
  // NORMALIZE(string [, form]) - ISO SQL T011 Unicode normalization (NFC/NFD/NFKC/NFKD)
  #[group(ExpressionGroup)]
  NormalizeExpression {
    value: Option<ExpressionGroup>,
    form: Option<CanBeIdentifierGroup>,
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
    // @stage - Snowflake stage reference
    #[group(ExpressionGroup, TableExpressionGroup)]
    StageExpression {
      name: Option<ExpressionGroup>,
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
    // col:a.b[0] (Snowflake / Databricks)
    #[group(ExpressionGroup)]
    VariantPathExpression {
      operand: Option<ExpressionGroup>,
      segments: Vec<ExpressionGroup>,
    },
    // { key: val, ... } (Snowflake object constructor)
    #[group(ExpressionGroup)]
    ObjectConstructExpression {
      items: Vec<ExpressionGroup>,
    },
    // cond ? a : b (ClickHouse)
    #[group(ExpressionGroup)]
    TernaryExpression {
      condition: Option<ExpressionGroup>,
      then_expr: Option<ExpressionGroup>,
      else_expr: Option<ExpressionGroup>,
    },
    // arg => val (BigQuery / Snowflake / Databricks / Spark)
    #[group(ExpressionGroup)]
    NamedArgumentExpression {
      name: Option<CanBeIdentifierGroup>,
      value: Option<ExpressionGroup>,
    },
    // TRY(expr) (Trino)
    #[group(ExpressionGroup)]
    TryExpression {
      inner: Option<ExpressionGroup>,
    },
    // IDENTIFIER('t') (Databricks / Spark / Snowflake)
    #[group(ExpressionGroup, NameReferenceGroup)]
    DynamicIdentifierExpression {
      expression: Option<ExpressionGroup>,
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
      // (expr) DAY TO SECOND (SQL standard interval qualifier postfix, DuckDB)
      IntervalQualifiedExpression {
        value: Option<ExpressionGroup>,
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
      // RANGE<DATE> '[2024-01-01, 2024-12-31)' BigQuery range literal
      RangeLiteral {
        inner_type: Option<DataType>,
        value: Option<StringLiteral>,
      },
      // Unquoted filesystem path (e.g. Hive ADD JAR /path/to/file.jar)
      // Wraps the expression tree produced by tokenizing a bare path
      UnquotedPath {
        path: Option<ExpressionGroup>,
      },
    }

    // Table expressions: produce a table, not a scalar value
    group ExpressionGroup, TableExpressionGroup {
      // ... JOIN ... ON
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
      // FOR SYSTEM_TIME ... - ISO SQL T002/T003/T004
      ForSystemTimeExpression {
        table: Option<TableExpressionGroup>,
        for_system_time_clause: Option<ForSystemTimeClause>,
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
      // table@dblink (Oracle): remote table access via database link
      DbLinkExpression {
        table: Option<TableExpressionGroup>,
        link: Option<CanBeIdentifierGroup>,
      },
      // JSON_TABLE(doc, path COLUMNS (...))
      JsonTableExpression {
        doc: Option<ExpressionGroup>,
        path: Option<ExpressionGroup>,
      },
      // JSON_VALUE(doc, path RETURNING type ON EMPTY ... ON ERROR ...) - ISO SQL T821
      JsonValueExpression {
        doc: Option<ExpressionGroup>,
        path: Option<ExpressionGroup>,
        returning: Option<DataType>,
      },
      // JSON_QUERY(doc, path RETURNING type WITH/WITHOUT ARRAY WRAPPER ...) - ISO SQL T821
      JsonQueryExpression {
        doc: Option<ExpressionGroup>,
        path: Option<ExpressionGroup>,
        returning: Option<DataType>,
      },
      // JSON_EXISTS(doc, path ON ERROR ...) - ISO SQL T821
      JsonExistsExpression {
        doc: Option<ExpressionGroup>,
        path: Option<ExpressionGroup>,
      },
      // JSON_ARRAY(val, ... NULL|ABSENT ON NULL RETURNING type) - ISO SQL T821
      JsonArrayExpression {
        elements: Vec<ExpressionGroup>,
        returning: Option<DataType>,
      },
      // JSON_OBJECT(key: val, ... NULL|ABSENT ON NULL RETURNING type) - ISO SQL T821
      JsonObjectExpression {
        members: Vec<ExpressionGroup>,
        returning: Option<DataType>,
      },
      // JSON_ARRAYAGG(expr ORDER BY ... NULL|ABSENT ON NULL RETURNING type) - ISO SQL T821
      JsonArrayaggExpression {
        expression: Option<ExpressionGroup>,
        order_by: Option<OrderByClause>,
        returning: Option<DataType>,
      },
      // JSON_OBJECTAGG(key: val NULL|ABSENT ON NULL RETURNING type) - ISO SQL T821
      JsonObjectaggExpression {
        key: Option<ExpressionGroup>,
        value: Option<ExpressionGroup>,
        returning: Option<DataType>,
      },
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
      // [table expression] INDEXED BY
      IndexedByExpression {
        table: TableExpressionGroup, // Must be table or table alias
        not_keyword: KeywordNot,
        name: CanBeIdentifierGroup,
      },
      // Time travel table expression (`AT(...)`, `BEFORE(...)`, `CHANGES(...)`, `VERSION/TIMESTAMP AS OF`)
      TimeTravelExpression {
        table: Option<TableExpressionGroup>,
        clause: Option<TimeTravelClause>,
      },
      // ClickHouse `FROM t FINAL`
      FinalTableExpression {
        table: Option<TableExpressionGroup>,
      },
    }

    // Set operations: combine query results
    group ExpressionGroup, SetOperationGroup, QueryGroup {
      // SELECT ... UNION SELECT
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
      // SELECT ... INTERSECT SELECT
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
      // SELECT ... EXCEPT SELECT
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
      parameter_mode: Option<ParameterModeKeywordGroup>,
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
    // INT(11), DECIMAL(10, 2): type parameters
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
      // FOREIGN KEY (col) REFERENCES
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
      // WITH (property = val): column-level properties (Trino)
      ColumnWithPropertiesConstraint {
        options: Vec<ExpressionGroup>,
      },
      // MASKING POLICY name [USING (cols)] (Snowflake)
      MaskingPolicyConstraint {
        policy: Option<NameReferenceGroup>,
        columns: Vec<NameReferenceGroup>,
      },
      // PROJECTION POLICY name (Snowflake)
      ProjectionPolicyConstraint {
        policy: Option<NameReferenceGroup>,
      },
      // TAG (name = 'value') (Snowflake)
      TagConstraint {
        tags: Vec<ExpressionGroup>,
      },
      // AGGREGATION POLICY name [ENTITY KEY (col)] (Snowflake column constraint)
      AggregationPolicyConstraint {
        policy: Option<NameReferenceGroup>,
      },
      // JOIN POLICY name [ALLOWED JOIN KEYS (col)] (Snowflake column constraint)
      JoinPolicyConstraint {
        policy: Option<NameReferenceGroup>,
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
      // ENCODE delta (Redshift column-level compression encoding)
      EncodeConstraint {
        encoding: Option<CanBeIdentifierGroup>,
      },
      // DISTKEY (Redshift column-level distribution key marker)
      DistKeyConstraint {},
      // SORTKEY (Redshift column-level sort key marker)
      SortKeyConstraint {},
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
      // CODEC(...) (ClickHouse)
      CodecConstraint {
        expressions: Vec<ExpressionGroup>,
      },
      // MATERIALIZED | EPHEMERAL | ALIAS expr (ClickHouse)
      ColumnExpressionConstraint {
        value: Option<ExpressionGroup>,
      },
      // MASK fn (Databricks)
      MaskConstraint {
        function: Option<NameReferenceGroup>,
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
      // COMPRESS / NOCOMPRESS
      CompressProperty {},
      NocompressProperty {},
      // DATA_RETENTION_TIME_IN_DAYS = n
      DataRetentionTimeProperty {
        value: Option<ExpressionGroup>,
      },
      // Generic key = value table property (Snowflake: CHANGE_TRACKING, ENABLE_SCHEMA_EVOLUTION, etc.)
      TableKeyValueProperty {
        name: Option<CanBeIdentifierGroup>,
        value: Option<ExpressionGroup>,
      },
      TablespaceProperty {
        name: Option<CanBeIdentifierGroup>,
      },
      // PARTITION BY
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
      // SAMPLE BY expr (ClickHouse)
      SampleByProperty {
        expression: Option<ExpressionGroup>,
      },
      // REFRESH EVERY n UNIT (ClickHouse refreshable materialized view)
      RefreshEveryClause {
        interval: Option<ExpressionGroup>,
      },
      // PRIMARY KEY expr (ClickHouse table-level)
      PrimaryKeyProperty {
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
      // WITH ROW ACCESS POLICY name ON (cols) (Snowflake)
      RowAccessPolicyProperty {
        policy: Option<NameReferenceGroup>,
        columns: Vec<NameReferenceGroup>,
      },
      // AGGREGATION POLICY name (Snowflake)
      AggregationPolicyProperty {
        policy: Option<NameReferenceGroup>,
      },
      // JOIN POLICY name (Snowflake)
      JoinPolicyProperty {
        policy: Option<NameReferenceGroup>,
      },
      // COPY TAGS (Snowflake)
      CopyTagsProperty {},
      // COPY = (COMMENTS, TAGS, GRANTS) (Snowflake selective metadata copy)
      CopyMetadataProperty {},
      // WITH CONTACT (purpose = contact_name) (Snowflake)
      WithContactProperty {},
      // STORAGE LIFECYCLE POLICY name ON (cols) (Snowflake)
      StorageLifecyclePolicyProperty {
        policy: Option<NameReferenceGroup>,
      },
      // ALTER COLUMN SET MASKING POLICY name (Snowflake)
      AlterColumnSetMaskingPolicy {
        policy: Option<NameReferenceGroup>,
      },
      // ALTER COLUMN UNSET MASKING POLICY (Snowflake)
      AlterColumnUnsetMaskingPolicy {},
      // ALTER TABLE ... MODIFY CONSTRAINT name ENABLE|DISABLE (Snowflake)
      AlterTableModifyConstraintAction {
        name: Option<ConstraintName>,
      },
      // ALTER TABLE ... SUSPEND/RESUME RECLUSTER / DROP CLUSTERING KEY (Snowflake)
      AlterTableReclusterAction {
        action: Option<CanBeIdentifierGroup>,
      },
      // ALTER TABLE ... UNSET option (Snowflake)
      AlterTableUnsetAction {
        properties: Vec<CanBeIdentifierGroup>,
      },
      // ALTER TABLE ... ADD ROW ACCESS POLICY name ON (cols) (Snowflake)
      AlterTableAddRowAccessPolicyAction {
        policy: Option<NameReferenceGroup>,
        columns: Vec<NameReferenceGroup>,
      },
      // ALTER TABLE ... DROP ROW ACCESS POLICY name (Snowflake)
      AlterTableDropRowAccessPolicyAction {
        policy: Option<NameReferenceGroup>,
      },
      // ALTER TABLE ... SET/UNSET TAG name = val (Snowflake)
      AlterTableTagAction {
        tags: Vec<ExpressionGroup>,
      },
      // ALTER TABLE ... ADD/DROP SEARCH OPTIMIZATION (Snowflake)
      AlterTableSearchOptimizationAction {
        options: Vec<ExpressionGroup>,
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
      // DISTKEY(col) (Redshift table-level distribution key)
      DistKeyProperty {
        column: Option<CanBeIdentifierGroup>,
      },
      // [COMPOUND | INTERLEAVED] SORTKEY(col, ...) (Redshift table sort key)
      SortKeyProperty {
        columns: Vec<CanBeIdentifierGroup>,
      },
      // DISTSTYLE {ALL | EVEN | KEY | NONE | AUTO} (Redshift distribution style)
      DiststyleProperty {
        style: Option<CanBeIdentifierGroup>,
      },
      // BACKUP {YES | NO} (Redshift backup option for CREATE TABLE/VIEW)
      BackupProperty {
        value: Option<CanBeIdentifierGroup>,
      },
      // AUTO REFRESH {YES | NO} (Redshift materialized view auto-refresh option)
      AutoRefreshProperty {
        value: Option<CanBeIdentifierGroup>,
      },
      // WITH [NO] SCHEMA BINDING (Redshift CREATE VIEW option)
      SchemaBindingClause {
        no: Option<KeywordNo>,
      },
      // CONNECTION LIMIT {n | UNLIMITED} (Redshift database/user limit)
      ConnectionLimitProperty {
        value: Option<CanBeIdentifierGroup>,
      },
      // QUOTA {n TB | n GB | n MB | UNLIMITED} (Redshift schema quota)
      QuotaProperty {
        value: Option<CanBeIdentifierGroup>,
      },
      // WITH ROW FILTER fn ON (col1, col2) (Databricks)
      RowFilterProperty {
        function: Option<NameReferenceGroup>,
        columns: Vec<NameReferenceGroup>,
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
    // BigQuery `WITH DIFFERENTIAL_PRIVACY OPTIONS (...)` SELECT clause modifier
    DifferentialPrivacyClause {
      options: Option<ExpressionGroup>,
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
#[allow(non_snake_case)]
mod tests {
  use super::*;
  use crate::types::TextRange;
  use crate::types::syntax::ast::syntax::SyntaxTreeBuilder;

  /// Cast root to typed node and access children
  #[test]
  fn select_statement_typed_access__should_parse() {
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
  fn cast_wrong_kind_returns_none__should_parse() {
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
  fn group_node_cast__should_parse() {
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
