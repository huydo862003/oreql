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
    #[group(CanBeIdentifierGroup)]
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
    // TIMESTAMPNTZ
    KeywordTimestampntz,
    // DATETIME
    KeywordDatetime,
    // INTERVAL
    KeywordInterval,
    // UUID
    KeywordUuid,
    // XML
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
    // UNKNOWN
    KeywordUnknown,
  }

  // SQL language keywords
  //
  // WARNING: multi-word keywords (e.g. KeywordGroupBy, KeywordOrderBy) have a text span that includes the whitespace between words, so the token may contain trivia (spaces, tabs)
  group KeywordGroup {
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
    // ANTI
    #[group(CanBeIdentifierGroup)]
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
    // BEGIN
    #[group(TclKeywordGroup, CanBeIdentifierGroup)]
    KeywordBegin,
    // BETWEEN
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
    // DATA
    KeywordData,
    // DATABASE
    KeywordDatabase,
    // DECLARE
    KeywordDeclare,
    // DEEP
    KeywordDeep,
    // DEFAULT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup, PartitionBoundKindKeywordGroup)]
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
    // DISTINCT
    #[group(SetQuantifierKeywordGroup)]
    KeywordDistinct,
    // DISTRIBUTED BY
    KeywordDistributedBy,
    // DISTRIBUTE BY
    KeywordDistributeBy,
    // DIV
    #[group(CanBeIdentifierGroup)]
    KeywordDiv,
    // DROP
    #[group(DdlKeywordGroup, OnCommitActionKeywordGroup)]
    KeywordDrop,
    // DUPLICATE KEY
    KeywordDuplicateKey,
    // ELSE
    KeywordElse,
    // ENCODING
    #[group(CanBeIdentifierGroup)]
    KeywordEncoding,
    // END
    #[group(CanBeIdentifierGroup)]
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
    // EXECUTE
    #[group(CommandKeywordGroup, CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordExecute,
    // EXISTS
    KeywordExists,
    // EXTRACT
    #[group(CanBeIdentifierGroup)]
    KeywordExtract,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordExternal,
    // EXPLAIN
    KeywordExplain,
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
    // FOR
    KeywordFor,
    // FORCE
    #[group(BooleanOptionKeywordGroup, ForceKeywordGroup)]
    KeywordForce,
    // FOREIGN KEY
    KeywordForeignKey,
    // FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordFormat,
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
    #[group(TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup)]
    KeywordGlobal,
    // GRANT
    #[group(DclKeywordGroup)]
    KeywordGrant,
    // GENERATED
    #[group(TableCopyTargetKeywordGroup)]
    KeywordGenerated,
    // STORED
    #[group(GeneratedStorageKeywordGroup)]
    KeywordStored,
    // VIRTUAL
    #[group(GeneratedStorageKeywordGroup, TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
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
    KeywordIgnore,
    // ILIKE
    KeywordIlike,
    // IN
    #[group(PartitionBoundKindKeywordGroup)]
    KeywordIn,
    // INDEX
    #[group(TableCopyTargetKeywordGroup)]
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
    // INVISIBLE
    #[group(VisibilityKeywordGroup, CanBeIdentifierGroup)]
    KeywordInvisible,
    // IS
    KeywordIs,
    // JOIN
    KeywordJoin,
    // KEEP
    #[group(CanBeIdentifierGroup)]
    KeywordKeep,
    // LAST
    #[group(NullsOrderKeywordGroup, CanBeIdentifierGroup)]
    KeywordLast,
    // KEY
    KeywordKey,
    // KILL
    #[group(CanBeIdentifierGroup)]
    KeywordKill,
    // LANGUAGE
    KeywordLanguage,
    // LATERAL
    KeywordLateral,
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
    #[group(TablePrefixActionModifierKeywordGroup, TableScopeActionModifierKeywordGroup)]
    KeywordLocal,
    // LOCATION
    #[group(CanBeIdentifierGroup)]
    KeywordLocation,
    // LOCK
    #[group(CanBeIdentifierGroup)]
    KeywordLock,
    // MATCH
    #[group(CanBeIdentifierGroup)]
    KeywordMatch,
    // MATCHED
    KeywordMatched,
    // MATERIALIZED
    KeywordMaterialized,
    // MERGE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup)]
    KeywordMerge,
    // MOD
    KeywordMod,
    // NATURAL
    #[group(CanBeIdentifierGroup, JoinMethodGroup)]
    KeywordNatural,
    // NEXT
    #[group(CanBeIdentifierGroup)]
    KeywordNext,
    // NO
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
    KeywordOn,
    // ONLY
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
    KeywordProcedure,
    // QUALIFY
    KeywordQualify,
    // RANGE
    #[group(CanBeIdentifierGroup)]
    KeywordRange,
    // RECURSIVE
    #[group(CanBeIdentifierGroup)]
    KeywordRecursive,
    // REFERENCES
    #[group(CanBeIdentifierGroup, PrivilegeKeywordGroup)]
    KeywordReferences,
    // RENAME
    #[group(DdlKeywordGroup, CanBeIdentifierGroup)]
    KeywordRename,
    // REPLACE
    #[group(CreateAlternativeActionModifierGroup, CanBeIdentifierGroup)]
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
    #[group(TclKeywordGroup)]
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
    KeywordSchema,
    // SELECT
    #[group(DmlKeywordGroup, PrivilegeKeywordGroup)]
    KeywordSelect,
    // SEMI
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordSemi,
    // SEPARATOR
    #[group(CanBeIdentifierGroup)]
    KeywordSeparator,
    // SEQUENCE
    KeywordSequence,
    // SESSION
    KeywordSession,
    // SESSION_USER
    KeywordSessionUser,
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
    // SOME
    #[group(QuantifierKeywordGroup)]
    KeywordSome,
    // SORT BY
    KeywordSortBy,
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
    // WHEN
    KeywordWhen,
    // WHERE
    KeywordWhere,
    // DICTIONARY
    KeywordDictionary,
    // FILE FORMAT
    KeywordFileFormat,
    // MODEL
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
    #[group(TableCopyTargetKeywordGroup)]
    KeywordCompression,
    #[group(TableCopyTargetKeywordGroup)]
    KeywordStatistics,
    #[group(TableCopyTargetKeywordGroup)]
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
    #[group(CanBeIdentifierGroup)]
    KeywordFulltext,
    // SPATIAL
    #[group(CanBeIdentifierGroup)]
    KeywordSpatial,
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
      tables: Vec<TableReference>,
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
      if_not_exists: Option<KeywordExists>,
      table: Option<TableReference>,
      // Schema path
      columns: Vec<ColumnDefinition>,
      constraints: Vec<ColumnConstraintGroup>,
      // CTAS path
      as_query: Option<QueryGroup>,
      as_table: Option<TableReference>,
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
      if_not_exists: Option<KeywordExists>,
      with_clause: Option<WithClause>,
      view: Option<TableReference>,
      columns: Vec<CanBeIdentifierGroup>,
      as_query: Option<QueryGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    #[group(TableIndexGroup)]
    CreateIndexStatement {
      if_not_exists: Option<KeywordExists>,
      index: Option<CanBeIdentifierGroup>,
      table: Option<TableReference>,
      columns: Vec<OrderedExpression>,
      where_clause: Option<WhereClause>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateSchemaStatement {
      if_not_exists: Option<KeywordExists>,
      name: Option<SchemaReference>,
      authorization: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateDatabaseStatement {
      if_not_exists: Option<KeywordExists>,
      name: Option<DatabaseReference>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateFunctionStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<KeywordExists>,
      name: Option<FunctionReference>,
      parameters: Vec<ColumnDefinition>,
      return_type: Option<DataType>,
      language: Option<CanBeIdentifierGroup>,
      body: Option<StatementGroup>,
    },
    CreateProcedureStatement {
      alternative_action: Option<CreateAlternativeActionModifierGroup>,
      if_not_exists: Option<KeywordExists>,
      name: Option<FunctionReference>,
      parameters: Vec<ColumnDefinition>,
      language: Option<CanBeIdentifierGroup>,
      body: Option<StatementGroup>,
    },
    CreateTriggerStatement {
      if_not_exists: Option<KeywordExists>,
      name: Option<CanBeIdentifierGroup>,
      timing: Option<TriggerTimingKeywordGroup>,
      events: Vec<TriggerEventKeywordGroup>,
      table: Option<TableReference>,
      for_each: Option<TriggerForEachKeywordGroup>,
      when_condition: Option<ExpressionGroup>,
      execute_function: Option<FunctionReference>,
      body: Option<StatementGroup>,
    },
    CreateSequenceStatement {
      if_not_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      data_type: Option<DataType>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateTypeStatement {
      if_not_exists: Option<KeywordExists>,
      name: Option<TypeReference>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE DICTIONARY ...
    CreateDictionaryStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE FILE FORMAT ...
    CreateFileFormatStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE MODEL ...
    CreateModelStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE NAMESPACE ...
    CreateNamespaceStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SEMANTIC VIEW ...
    CreateSemanticViewStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE SINK ...
    CreateSinkStatement {
      name: Option<TableReference>,
      select_statement: Option<SelectStatement>,
    },
    // CREATE SOURCE ...
    CreateSourceStatement {
      name: Option<TableReference>,
      columns: Vec<ColumnDefinition>,
    },
    // CREATE STAGE ...
    CreateStageStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STORAGE INTEGRATION ...
    CreateStorageIntegrationStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE STREAMLIT ...
    CreateStreamlitStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    // CREATE TAG ...
    CreateTagStatement {
      name: Option<TableReference>,
    },
    // CREATE WAREHOUSE ...
    CreateWarehouseStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // ALTER TABLE/VIEW ...
  group StatementGroup, DdlStatementGroup, AlterStatementGroup {
    AlterTableStatement {
      with_clause: Option<WithClause>,
      table: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterViewStatement {
      with_clause: Option<WithClause>,
      view: Option<TableReference>,
      as_query: Option<QueryGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterIndexStatement {
      index: Option<TableReference>,
    },
    AlterSchemaStatement {
      name: Option<SchemaReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterDatabaseStatement {
      name: Option<DatabaseReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFunctionStatement {
      name: Option<FunctionReference>,
    },
    AlterProcedureStatement {
      name: Option<FunctionReference>,
    },
    AlterTriggerStatement {
      name: Option<TableReference>,
    },
    AlterSequenceStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTypeStatement {
      name: Option<TypeReference>,
      data_type: Option<DataType>,
      columns: Vec<ColumnDefinition>,
    },
    AlterDictionaryStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFileFormatStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterModelStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterNamespaceStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSemanticViewStatement {
      name: Option<TableReference>,
    },
    AlterSinkStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterSourceStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStageStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStorageIntegrationStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterStreamlitStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTagStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterWarehouseStatement {
      name: Option<TableReference>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // DROP TABLE/VIEW/INDEX ...
  group StatementGroup, DdlStatementGroup, DropStatementGroup {
    DropTableStatement {
      if_exists: Option<KeywordExists>,
      tables: Vec<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropViewStatement {
      if_exists: Option<KeywordExists>,
      views: Vec<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropIndexStatement {
      if_exists: Option<KeywordExists>,
      index: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropSchemaStatement {
      if_exists: Option<KeywordExists>,
      name: Option<SchemaReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropDatabaseStatement {
      if_exists: Option<KeywordExists>,
      name: Option<DatabaseReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropFunctionStatement {
      if_exists: Option<KeywordExists>,
      name: Option<FunctionReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropProcedureStatement {
      if_exists: Option<KeywordExists>,
      name: Option<FunctionReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropTriggerStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropSequenceStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropTypeStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TypeReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropDictionaryStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropFileFormatStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropModelStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropNamespaceStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropSemanticViewStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropSinkStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropSourceStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropStageStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropStorageIntegrationStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropStreamlitStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropTagStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
    DropWarehouseStatement {
      if_exists: Option<KeywordExists>,
      name: Option<TableReference>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
  }
  // TRUNCATE [TABLE] [ONLY] ...
  #[group(StatementGroup, DdlStatementGroup)]
  TruncateTableStatement {
    tables: Vec<TableReference>,
    behavior: Option<DropBehaviorKeywordGroup>,
  },

  // Data control: GRANT, REVOKE
  group StatementGroup, DclStatementGroup {
    // GRANT ... TO ...
    GrantStatement {
      privileges: Vec<PrivilegeKeywordGroup>,
      on_target: Option<ReferenceGroup>,
      to_principals: Vec<CanBeIdentifierGroup>,
    },
    // REVOKE ... FROM ...
    RevokeStatement {
      privileges: Vec<PrivilegeKeywordGroup>,
      on_target: Option<ReferenceGroup>,
      from_principals: Vec<CanBeIdentifierGroup>,
      behavior: Option<DropBehaviorKeywordGroup>,
    },
  }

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
  // SHOW TABLES
  #[group(StatementGroup)]
  ShowStatement {
    command_node: Option<CommandNode>,
    target: Option<TableReference>,
    from_clause: Option<FromClause>,
    where_clause: Option<WhereClause>,
    limit_clause: Option<LimitClause>,
    offset_clause: Option<OffsetClause>,
  },
  // USE database
  #[group(StatementGroup)]
  UseStatement {
    database: Option<DatabaseReference>,
  },
  // EXECUTE/EXEC proc
  #[group(StatementGroup)]
  ExecuteStatement {
    name: Option<FunctionReference>,
    arguments: Vec<ExpressionGroup>,
  },
  // CALL procedure(args)
  #[group(StatementGroup)]
  CallStatement {
    name: Option<FunctionReference>,
    arguments: Vec<ExpressionGroup>,
  },
  // COPY ... INTO ...
  #[group(StatementGroup)]
  CopyStatement {
    table: Option<TableReference>,
    query: Option<SubqueryExpression>,
    from_clause: Option<FromClause>,
    into_clause: Option<IntoClause>,
  },
  // LOAD DATA ...
  #[group(StatementGroup)]
  LoadStatement {
    table: Option<TableReference>,
    into_clause: Option<IntoClause>,
  },
  // DESCRIBE/DESC table
  #[group(StatementGroup)]
  DescribeStatement {
    command_node: Option<CommandNode>,
    target: Option<TableReference>,
  },
  // PRAGMA ...
  #[group(StatementGroup)]
  PragmaStatement {
    command_node: Option<CommandNode>,
  },
  // ANALYZE [TABLE] t
  #[group(StatementGroup)]
  AnalyzeStatement {
    tables: Vec<TableReference>,
    partition_by_clause: Option<PartitionByClause>,
  },
  // COMMENT ON TABLE/COLUMN/VIEW/... IS 'text'
  group StatementGroup, CommentStatementGroup {
    CommentTableStatement {
      target: Option<TableReference>,
      value: Option<ExpressionGroup>,
    },
    CommentColumnStatement {
      target: Option<ColumnReference>,
      value: Option<ExpressionGroup>,
    },
    CommentViewStatement {
      target: Option<TableReference>,
      value: Option<ExpressionGroup>,
    },
    CommentIndexStatement {
      target: Option<TableReference>,
      value: Option<ExpressionGroup>,
    },
    CommentSchemaStatement {
      target: Option<SchemaReference>,
      value: Option<ExpressionGroup>,
    },
    CommentDatabaseStatement {
      target: Option<DatabaseReference>,
      value: Option<ExpressionGroup>,
    },
    CommentFunctionStatement {
      target: Option<FunctionReference>,
      value: Option<ExpressionGroup>,
    },
  }
  // ATTACH [DATABASE] expr [AS alias]
  #[group(StatementGroup)]
  AttachStatement {
    target: Option<ExpressionGroup>,
    alias: Option<CanBeIdentifierGroup>,
  },
  // DETACH [DATABASE] [IF EXISTS] name
  #[group(StatementGroup)]
  DetachStatement {
    if_exists: Option<KeywordExists>,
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
    view: Option<TableReference>,
  },
  // LOCK TABLE t
  #[group(StatementGroup)]
  LockStatement {
    tables: Vec<TableReference>,
  },
  // VACUUM
  #[group(StatementGroup)]
  VacuumStatement {
    tables: Vec<TableReference>,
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
    table: Option<TableReference>,
    as_query: Option<QueryGroup>,
  },
  // UNCACHE TABLE t
  #[group(StatementGroup)]
  UncacheStatement {
    table: Option<TableReference>,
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

  // Clauses: structural parts of statements
  group ClauseGroup {
    // SELECT [DISTINCT|ALL] [TOP n] a, b
    SelectClause {
      set_quantifier: Option<SetQuantifier>,
      top_clause: Option<TopClause>,
      expressions: Vec<ExpressionGroup>,
    },
    // TOP n [PERCENT] [WITH TIES]
    TopClause {
      count: Option<ExpressionGroup>,
      percent: Option<KeywordPercent>,
      with_ties: Option<KeywordTies>,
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
      format: Option<ExpressionGroup>,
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
      columns: Vec<ColumnReference>,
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
      table: Option<TableReference>,
      // PostgreSQL: INCLUDING INDEXES, EXCLUDING DEFAULTS, etc
      options: Vec<TableCopyTargetKeywordGroup>,
    },
    // OF type_name
    TableOfClause {
      type_name: Option<TypeReference>,
    },
    // PARTITION OF parent_table
    TablePartitionOfClause {
      parent: Option<TableReference>,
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
      columns: Vec<ColumnReference>,
    },
    // WHEN [NOT] MATCHED [BY TARGET|SOURCE] [AND cond] THEN { UPDATE SET ... | DELETE | INSERT ... | DO NOTHING }
    MergeWhenClause {
      negated: Option<KeywordNot>,
      match_target: Option<MergeMatchTargetKeywordGroup>,
      condition: Option<ExpressionGroup>,
      action: Option<MergeActionKeywordGroup>,
      columns: Vec<ColumnReference>,
      set_clause: Option<SetClause>,
      values_clause: Option<ValuesClause>,
    },
    // name AS (SELECT ...) inside WITH
    CommonTableExpressionClause {
      name: Option<CanBeIdentifierGroup>,
      columns: Vec<ColumnReference>,
      query: Option<QueryGroup>,
    },
    // FOR UPDATE / FOR SHARE / FOR NO KEY UPDATE
    ForUpdateClause {
      of_tables: Vec<TableReference>,
      nowait: Option<KeywordNowait>,
      wait: Option<ExpressionGroup>,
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
      columns: Vec<ColumnReference>,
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
      expression: Option<ExpressionGroup>,
      columns: Vec<ColumnReference>,
    },
    // SELECT * REPLACE(expr AS col) (BigQuery / DuckDB / Snowflake)
    #[group(ExpressionGroup)]
    SelectReplaceClause {
      expression: Option<ExpressionGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    // MATCH_RECOGNIZE (...)
    MatchRecognizeClause {
      partition_by_clause: Option<PartitionByClause>,
      order_by_clause: Option<OrderByClause>,
    },
    // TABLESAMPLE [method] (size [PERCENT|ROWS])
    TableSampleClause {
      method: Option<CanBeIdentifierGroup>,
      size: Option<ExpressionGroup>,
      unit: Option<TableSampleUnitKeywordGroup>,
    },
    // PIVOT (agg FOR col IN (...))
    PivotClause {
      aggregate: Option<ExpressionGroup>,
      for_expression: Option<ExpressionGroup>,
    },
    // UNPIVOT (val FOR col IN (...))
    UnpivotClause {
      value: Option<ExpressionGroup>,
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
    low: Option<ExpressionGroup>,
    high: Option<ExpressionGroup>,
  },
  // col IN (1, 2, 3)
  #[group(ExpressionGroup)]
  InExpression {
    operand: Option<ExpressionGroup>,
    items: Vec<ExpressionGroup>,
    subquery: Option<SelectStatement>,
  },
  // col IS NULL, col IS DISTINCT FROM val
  #[group(ExpressionGroup)]
  IsExpression {
    operand: Option<ExpressionGroup>,
    right: Option<ExpressionGroup>,
  },
  // col LIKE 'pattern'
  #[group(ExpressionGroup)]
  LikeExpression {
    operand: Option<ExpressionGroup>,
    pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col ILIKE 'pattern'
    #[group(ExpressionGroup)]
    IlikeExpression {
      operand: Option<ExpressionGroup>,
      pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col RLIKE 'pattern'
    #[group(ExpressionGroup)]
    RlikeExpression {
      operand: Option<ExpressionGroup>,
      pattern: Option<ExpressionGroup>,
    },
    // col SIMILAR TO 'pattern'
    #[group(ExpressionGroup)]
    SimilarToExpression {
      operand: Option<ExpressionGroup>,
      pattern: Option<ExpressionGroup>,
      escape: Option<ExpressionGroup>,
    },
    // col GLOB 'pattern'
    #[group(ExpressionGroup)]
    GlobExpression {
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
    // CAST(x AS INT)
    #[group(ExpressionGroup)]
    CastExpression {
      operand: Option<ExpressionGroup>,
      data_type: DataType,
      format: Option<FormatClause>,
    },
    // TRY_CAST(x AS INT)
    #[group(ExpressionGroup)]
    TryCastExpression {
      operand: Option<ExpressionGroup>,
      data_type: DataType,
      format: Option<FormatClause>,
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
    BracketExpression {
      operand: Option<ExpressionGroup>,
      index: Option<ExpressionGroup>,
    },
    // db.schema.table
    #[group(ExpressionGroup)]
    DotExpression {
      left: Option<ExpressionGroup>,
      right: Option<ExpressionGroup>,
    },
    // *
    #[group(ExpressionGroup)]
    StarExpression {
    },
    // table.*
    #[group(ExpressionGroup)]
    QualifiedStarExpression {
      qualifier: Option<TableReference>,
    },
    // :: type cast
    #[group(ExpressionGroup)]
    TypeCastExpression {
      operand: Option<ExpressionGroup>,
      data_type: DataType,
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
        operand: Option<ExpressionGroup>,
        where_clause: Option<WhereClause>,
      },
      // fn() WITHIN GROUP (ORDER BY ...)
      WithinGroupExpression {
        operand: Option<ExpressionGroup>,
        order_by_clause: Option<OrderByClause>,
      },
      // _utf8 'hello' (charset introducer)
      IntroducerExpression {
        charset: Option<CanBeIdentifierGroup>,
        operand: Option<ExpressionGroup>,
      },
      // expr FORMAT JSON
      FormatExpression {
        operand: Option<ExpressionGroup>,
        format: Option<CanBeIdentifierGroup>,
      },
      // CONVERT(expr, type) or CONVERT(expr USING charset)
      ConvertExpression {
        operand: Option<ExpressionGroup>,
        data_type: Option<DataType>,
      },
      // EXTRACT(YEAR FROM date)
      ExtractExpression {
        field: Option<CanBeIdentifierGroup>,
        operand: Option<ExpressionGroup>,
      },
      // SUBSTRING(str FROM 1 FOR 3)
      SubstringExpression {
        operand: Option<ExpressionGroup>,
        from_expr: Option<ExpressionGroup>,
        for_expr: Option<ExpressionGroup>,
      },
      // TRIM(BOTH ' ' FROM str)
      TrimExpression {
        trim_char: Option<ExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // OVERLAY(str PLACING repl FROM pos FOR len)
      OverlayExpression {
        operand: Option<ExpressionGroup>,
        placing: Option<ExpressionGroup>,
        from_expr: Option<ExpressionGroup>,
        for_expr: Option<ExpressionGroup>,
      },
      // POSITION(substr IN str)
      PositionExpression {
        substr: Option<ExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // MATCH(col) AGAINST('text' IN BOOLEAN MODE)
      MatchAgainstExpression {
        columns: Vec<ExpressionGroup>,
        against: Option<ExpressionGroup>,
      },
    }

    // Function invocations
    group ExpressionGroup, CallExpressionGroup {
      // fn(args)
      FunctionCall {
        function_reference: Option<FunctionReference>,
        arguments: Vec<ExpressionGroup>,
      },
      // ROW_NUMBER() OVER (...)
      WindowFunctionCall {
        function_reference: Option<FunctionReference>,
        arguments: Vec<ExpressionGroup>,
        window_specification: Option<WindowSpecification>,
      },
    }

    // Literal values
    group ExpressionGroup, LiteralNodeGroup {
      // 42, 3.14
      NumberLiteral {
        token: Number,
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
    }

    // Named object references
    group ExpressionGroup, ReferenceGroup {
      // my_col or t.my_col
      ColumnReference {
        parts: Vec<CanBeIdentifierGroup>,
      },
      // my_table or db.schema.my_table
      #[group(TableExpressionGroup)]
      TableReference {
        parts: Vec<CanBeIdentifierGroup>,
      },
      // my_schema or db.my_schema
      SchemaReference {
        parts: Vec<CanBeIdentifierGroup>,
      },
      // my_db
      DatabaseReference {
        parts: Vec<CanBeIdentifierGroup>,
      },
      // my_func or schema.my_func
      FunctionReference {
        parts: Vec<CanBeIdentifierGroup>,
      },
      // my_type or schema.my_type
      TypeReference {
        parts: Vec<CanBeIdentifierGroup>,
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
      // TABLE(fn()) table function
      TableFunctionExpression {
        call: Option<CallExpressionGroup>,
      },
      // MATCH_RECOGNIZE (...) (Oracle)
      MatchRecognizeExpression {
        table: Option<TableExpressionGroup>,
        match_recognize_clause: Option<MatchRecognizeClause>,
      },
      // table AS alias
      TableAliasExpression {
        table: Option<TableExpressionGroup>,
        alias: Option<CanBeIdentifierGroup>,
        columns: Vec<ColumnReference>,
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
      parameters: Vec<ExpressionGroup>,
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
      GeneratedConstraint {
        constraint_name: Option<ConstraintName>,
        value: Option<ExpressionGroup>,
        storage: Option<GeneratedStorageKeywordGroup>,
      },
      // GENERATED ALWAYS AS IDENTITY
      IdentityConstraint {
        constraint_name: Option<ConstraintName>,
      },
      // COMMENT 'text'
      CommentConstraint {
        constraint_name: Option<ConstraintName>,
        value: Option<ExpressionGroup>,
      },
      // COLLATE utf8
      CollateConstraint {
        constraint_name: Option<ConstraintName>,
        collation: Option<CanBeIdentifierGroup>,
      },
      // REFERENCES table(col) ON DELETE CASCADE
      ReferencesConstraint {
        constraint_name: Option<ConstraintName>,
        table: Option<TableReference>,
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
        value: Option<ExpressionGroup>,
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
        value: Option<ExpressionGroup>,
      },
      // COMMENT = 'text'
      CommentProperty {
        value: Option<ExpressionGroup>,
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
      // LOCATION '/path'
      LocationProperty {
        value: Option<ExpressionGroup>,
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
        tables: Vec<TableReference>,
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
