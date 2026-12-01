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
  group OperatorGroup {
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
    #[group(ComparatorOperatorGroup)]
    Eq,
    // != or <>
    #[group(ComparatorOperatorGroup)]
    Neq,
    // <
    #[group(ComparatorOperatorGroup)]
    Lt,
    // <=
    #[group(ComparatorOperatorGroup)]
    Lte,
    // >
    #[group(ComparatorOperatorGroup)]
    Gt,
    // >=
    #[group(ComparatorOperatorGroup)]
    Gte,
    // <=>
    #[group(ComparatorOperatorGroup)]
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
    // unresolved name
    #[group(CanBeIdentifierGroup)]
    Variable,
  }

  // SQL type name keywords
  group TypeKeywordGroup {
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
    // AGAINST
    #[group(CanBeIdentifierGroup)]
    KeywordAgainst,
    // ALL
    #[group(QuantifierKeywordGroup, SetQuantifierKeywordGroup, CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordAll,
    // ALTER
    #[group(DdlKeywordGroup, CreateAlternativeActionModifierGroup)]
    KeywordAlter,
    // AND
    KeywordAnd,
    // ANTI
    #[group(CanBeIdentifierGroup)]
    KeywordAlways,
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
    #[group(ConflictActionKeywordGroup)]
    KeywordCascade,
    // NO ACTION
    #[group(ConflictActionKeywordGroup)]
    KeywordNoAction,
    // RESTRICT
    #[group(ConflictActionKeywordGroup)]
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
    #[group(CanBeIdentifierGroup)]
    KeywordCollate,
    // COLUMN
    KeywordColumn,
    // COMMENT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordComment,
    // COMMIT
    #[group(TclKeywordGroup, CanBeIdentifierGroup)]
    KeywordCommit,
    // CONFLICT
    #[group(CanBeIdentifierGroup)]
    KeywordConflict,
    // CONNECT BY
    KeywordConnectBy,
    // CONSTRAINT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordConstraint,
    // COPY
    #[group(CanBeIdentifierGroup)]
    KeywordCopy,
    // CREATE
    #[group(DdlKeywordGroup)]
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
    // DATABASE
    KeywordDatabase,
    // DECLARE
    KeywordDeclare,
    // DEFAULT
    #[group(CanBeIdentifierGroup, TableCopyTargetKeywordGroup)]
    KeywordDefault,
    // DELETE
    #[group(DmlKeywordGroup, CanBeIdentifierGroup)]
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
    #[group(DdlKeywordGroup)]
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
    #[group(CommandKeywordGroup, CanBeIdentifierGroup)]
    KeywordExecute,
    // EXISTS
    KeywordExists,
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
    #[group(DmlKeywordGroup)]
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
    KeywordIn,
    // INDEX
    #[group(TableCopyTargetKeywordGroup)]
    KeywordIndex,
    // INNER
    #[group(CanBeIdentifierGroup, JoinKindGroup)]
    KeywordInner,
    // INSERT
    #[group(DmlKeywordGroup)]
    KeywordInsert,
    // INTERSECT
    KeywordIntersect,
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
    // OVERWRITE
    #[group(CanBeIdentifierGroup)]
    KeywordOverwrite,
    // PARTITION
    #[group(CanBeIdentifierGroup)]
    KeywordPartition,
    // PARTITION BY
    KeywordPartitionBy,
    // PERCENT
    #[group(CanBeIdentifierGroup)]
    KeywordPercent,
    // PIVOT
    #[group(CanBeIdentifierGroup)]
    KeywordPivot,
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
    #[group(CanBeIdentifierGroup)]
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
    #[group(CanBeIdentifierGroup)]
    KeywordRow,
    // ROWS
    #[group(CanBeIdentifierGroup)]
    KeywordRows,
    // ROW_FORMAT
    #[group(CanBeIdentifierGroup)]
    KeywordRowFormat,
    // SCHEMA
    KeywordSchema,
    // SELECT
    #[group(DmlKeywordGroup)]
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
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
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
    KeywordTrigger,
    #[group(TablePrefixActionModifierKeywordGroup, TablePersistenceActionModifierKeywordGroup)]
    KeywordTransient,
    // TRUE
    #[group(CanBeIdentifierGroup)]
    KeywordTrue,
    // TRUNCATE
    #[group(DdlKeywordGroup, CanBeIdentifierGroup)]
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
    #[group(DmlKeywordGroup, CanBeIdentifierGroup)]
    KeywordUpdate,
    // USE
    #[group(CanBeIdentifierGroup)]
    KeywordUse,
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
    // WITH
    #[group(DmlKeywordGroup)]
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
    SelectStatement {
      with_clause: Option<WithClause>,
      select_clause: SelectClause,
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
      select_clause: Option<SelectClause>,
      values_clause: Option<ValuesClause>,
      returning_clause: Option<ReturningClause>,
      on_conflict_clause: Option<OnConflictClause>,
      on_duplicate_key_clause: Option<OnDuplicateKeyClause>,
      settings_clause: Option<SettingsClause>,
    },
    // UPDATE ... SET ...
    UpdateStatement {
      with_clause: Option<WithClause>,
      table: Option<TableReference>,
      set_clause: SetClause,
      from_clause: Option<FromClause>,
      where_clause: Option<WhereClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      returning_clause: Option<ReturningClause>,
    },
    // DELETE FROM ...
    DeleteStatement {
      with_clause: Option<WithClause>,
      from_clause: Option<FromClause>,
      where_clause: Option<WhereClause>,
      order_by_clause: Option<OrderByClause>,
      limit_clause: Option<LimitClause>,
      returning_clause: Option<ReturningClause>,
    },
    // MERGE INTO ...
    MergeStatement {
      with_clause: Option<WithClause>,
      target: Option<TableReference>,
      source: Option<TableExpressionGroup>,
      merge_when_clause: Option<MergeWhenClause>,
      merge_insert_clause: Option<MergeInsertClause>,
      returning_clause: Option<ReturningClause>,
    },
  }

  ForceActionModifier {
    negated: Option<KeywordNo>,
    force: Option<ForceKeywordGroup>,
  },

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
      as_query: Option<SelectStatement>,
      as_table: Option<TableReference>,
      // LIKE/CLONE path
      table_copy: Option<TableCopyClause>,
      // Properties (flat, from post_name + post_schema + post_body positions)
      with_clause: Option<WithClause>,
      partition_by_clause: Option<PartitionByClause>,
      settings_clause: Option<SettingsClause>,
      properties: Vec<TablePropertyGroup>,
      // Trailing indexes (e.g. Teradata PRIMARY INDEX)
      indexes: Vec<CreateIndexStatement>,
    },
    CreateViewStatement {

      with_clause: Option<WithClause>,
      view: Option<TableReference>,
      as_query: Option<SelectStatement>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateIndexStatement {
      index: Option<CanBeIdentifierGroup>,
      table: Option<TableReference>,
      columns: Vec<OrderByItem>,
    },
    CreateSchemaStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    CreateDatabaseStatement {
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateFunctionStatement {

      name: Option<CanBeIdentifierGroup>,
      parameters: Vec<ColumnDefinition>,
      return_type: Option<DataType>,
      body: Option<StatementGroup>,
    },
    CreateProcedureStatement {

      name: Option<CanBeIdentifierGroup>,
      parameters: Vec<ColumnDefinition>,
      body: Option<StatementGroup>,
    },
    CreateTriggerStatement {
      name: Option<CanBeIdentifierGroup>,
      table: Option<TableReference>,
      body: Option<StatementGroup>,
    },
    CreateSequenceStatement {
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    CreateTypeStatement {
      name: Option<CanBeIdentifierGroup>,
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
      name: Option<CanBeIdentifierGroup>,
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
      name: Option<CanBeIdentifierGroup>,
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
      as_query: Option<SelectStatement>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterIndexStatement {
      index: Option<CanBeIdentifierGroup>,
    },
    AlterSchemaStatement {
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterDatabaseStatement {
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterFunctionStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    AlterProcedureStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    AlterTriggerStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    AlterSequenceStatement {
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
    AlterTypeStatement {
      name: Option<CanBeIdentifierGroup>,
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
      name: Option<CanBeIdentifierGroup>,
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
      name: Option<CanBeIdentifierGroup>,
      properties: Vec<TablePropertyGroup>,
    },
  }
  // DROP TABLE/VIEW/INDEX ...
  group StatementGroup, DdlStatementGroup, DropStatementGroup {
    DropTableStatement {
      tables: Vec<TableReference>,
    },
    DropViewStatement {
      views: Vec<TableReference>,
    },
    DropIndexStatement {
      index: Option<CanBeIdentifierGroup>,
    },
    DropSchemaStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropDatabaseStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropFunctionStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropProcedureStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropTriggerStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropSequenceStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropTypeStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropDictionaryStatement {
      name: Option<TableReference>,
    },
    DropFileFormatStatement {
      name: Option<TableReference>,
    },
    DropModelStatement {
      name: Option<TableReference>,
    },
    DropNamespaceStatement {
      name: Option<TableReference>,
    },
    DropSemanticViewStatement {
      name: Option<TableReference>,
    },
    DropSinkStatement {
      name: Option<TableReference>,
    },
    DropSourceStatement {
      name: Option<TableReference>,
    },
    DropStageStatement {
      name: Option<TableReference>,
    },
    DropStorageIntegrationStatement {
      name: Option<CanBeIdentifierGroup>,
    },
    DropStreamlitStatement {
      name: Option<TableReference>,
    },
    DropTagStatement {
      name: Option<TableReference>,
    },
    DropWarehouseStatement {
      name: Option<CanBeIdentifierGroup>,
    },
  }
  // TRUNCATE [TABLE] [ONLY] ...
  #[group(StatementGroup, DdlStatementGroup)]
  TruncateTableStatement {
    tables: Vec<TableReference>,
  },

  // Data control: GRANT, REVOKE
  group StatementGroup, DclStatementGroup {
    // GRANT ... TO ...
    GrantStatement {
      privileges: Vec<CanBeIdentifierGroup>,
      on_target: Option<TableReference>,
      to_principals: Vec<CanBeIdentifierGroup>,
    },
    // REVOKE ... FROM ...
    RevokeStatement {
      privileges: Vec<CanBeIdentifierGroup>,
      on_target: Option<TableReference>,
      from_principals: Vec<CanBeIdentifierGroup>,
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
  RollbackStatement {},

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
    from_clause: Option<FromClause>,
    where_clause: Option<WhereClause>,
    limit_clause: Option<LimitClause>,
    offset_clause: Option<OffsetClause>,
  },
  // USE database
  #[group(StatementGroup)]
  UseStatement {
    database: Option<CanBeIdentifierGroup>,
  },
  // EXECUTE/EXEC proc
  #[group(StatementGroup)]
  ExecuteStatement {
    name: Option<CanBeIdentifierGroup>,
    arguments: Vec<ExpressionGroup>,
  },
  // CALL procedure(args)
  #[group(StatementGroup)]
  CallStatement {
    name: Option<CanBeIdentifierGroup>,
    arguments: Vec<ExpressionGroup>,
  },
  // COPY ... INTO ...
  #[group(StatementGroup)]
  CopyStatement {
    table: Option<TableReference>,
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
    table: Option<TableReference>,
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
      target: Option<CanBeIdentifierGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentSchemaStatement {
      target: Option<CanBeIdentifierGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentDatabaseStatement {
      target: Option<CanBeIdentifierGroup>,
      value: Option<ExpressionGroup>,
    },
    CommentFunctionStatement {
      target: Option<CanBeIdentifierGroup>,
      value: Option<ExpressionGroup>,
    },
  }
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
    table: Option<TableReference>,
  },
  // KILL query_id
  #[group(StatementGroup)]
  KillStatement {
    target: Option<ExpressionGroup>,
  },
  // CACHE TABLE t
  #[group(StatementGroup)]
  CacheStatement {
    table: Option<TableReference>,
    as_query: Option<SelectStatement>,
  },
  // UNCACHE TABLE t
  #[group(StatementGroup)]
  UncacheStatement {
    table: Option<TableReference>,
  },

  // Clauses: structural parts of statements
  group ClauseGroup {
    // SELECT a, b
    SelectClause {
      set_quantifier: Option<SetQuantifier>,
      expressions: Vec<ExpressionGroup>,
    },
    // FROM table
    FromClause {
      table_expression: Option<TableExpressionGroup>,
      tables: Vec<TableExpressionGroup>,
    },
    // WHERE cond
    WhereClause {
      condition: Option<ExpressionGroup>,
    },
    // GROUP BY col
    GroupByClause {
      grouping_modifier: Option<GroupingModifierGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    // HAVING cond
    HavingClause {
      condition: Option<ExpressionGroup>,
    },
    // ORDER BY col ASC
    OrderByClause {
      order_by_item: Option<OrderByItem>,
      items: Vec<OrderByItem>,
    },
    // LIMIT 10
    LimitClause {
      count: Option<ExpressionGroup>,
    },
    // OFFSET 5
    OffsetClause {
      count: Option<ExpressionGroup>,
    },
    // FETCH FIRST 10 ROWS ONLY
    FetchClause {
      count: Option<ExpressionGroup>,
    },
    // WINDOW w AS (...)
    WindowClause {
      name: Option<CanBeIdentifierGroup>,
      window_specification: Option<WindowSpecification>,
    },
    // QUALIFY row_number() > 1
    QualifyClause {
      condition: Option<ExpressionGroup>,
    },
    // INTO target
    IntoClause {
      table: Option<TableReference>,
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
    WithClause {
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
      shallow: Option<KeywordShallow>,
      table: Option<TableReference>,
      // PostgreSQL: INCLUDING INDEXES, INCLUDING ALL, etc
      including: Vec<TableCopyTargetKeywordGroup>,
      // PostgreSQL: EXCLUDING DEFAULTS, EXCLUDING ALL, etc
      excluding: Vec<TableCopyTargetKeywordGroup>,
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
      columns: Vec<CanBeIdentifierGroup>,
    },
    // WHEN MATCHED THEN UPDATE ...
    MergeWhenClause {
      condition: Option<ExpressionGroup>,
      set_clause: Option<SetClause>,
    },
    // WHEN NOT MATCHED THEN INSERT ...
    MergeInsertClause {
      condition: Option<ExpressionGroup>,
      values_clause: Option<ValuesClause>,
    },
    // name AS (SELECT ...) inside WITH
    CommonTableExpressionClause {
      name: Option<CanBeIdentifierGroup>,
      columns: Vec<CanBeIdentifierGroup>,
      select_statement: Option<SelectStatement>,
    },
    // FOR UPDATE / FOR SHARE / FOR NO KEY UPDATE
    ForUpdateClause {
      of_tables: Vec<TableReference>,
    },
    // CONNECT BY PRIOR parent_id = id (Oracle)
    ConnectByClause {
      condition: Option<ExpressionGroup>,
    },
    // START WITH id = 1 (Oracle)
    StartWithClause {
      condition: Option<ExpressionGroup>,
    },
    // ON CONFLICT (col) DO UPDATE SET ...
    OnConflictClause {
      columns: Vec<CanBeIdentifierGroup>,
      set_clause: Option<SetClause>,
      where_clause: Option<WhereClause>,
    },
    // ON DUPLICATE KEY UPDATE col = val (MySQL)
    OnDuplicateKeyClause {
      set_clause: Option<SetClause>,
    },
    // SELECT * EXCEPT(col) (BigQuery)
    SelectExceptClause {
      expression: Option<ExpressionGroup>,
      columns: Vec<CanBeIdentifierGroup>,
    },
    // SELECT * REPLACE(expr AS col) (BigQuery)
    SelectReplaceClause {
      expression: Option<ExpressionGroup>,
      expressions: Vec<ExpressionGroup>,
    },
    // MATCH_RECOGNIZE (...)
    MatchRecognizeClause {
      partition_by_clause: Option<PartitionByClause>,
      order_by_clause: Option<OrderByClause>,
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

  // Expressions: anything that produces a value
  // a + b, x AND y
  #[group(ExpressionGroup)]
  BinaryExpression {
    left: Option<ExpressionGroup>,
    operator: Option<OperatorGroup>,
    right: Option<ExpressionGroup>,
  },
  // -x, NOT y, PRIOR col
  #[group(ExpressionGroup)]
  UnaryExpression {
    operator: Option<OperatorGroup>,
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
    },
    // TRY_CAST(x AS INT)
    #[group(ExpressionGroup)]
    TryCastExpression {
      operand: Option<ExpressionGroup>,
      data_type: DataType,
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
    #[group(ExpressionGroup)]
    SubqueryExpression {
      select_statement: Option<SelectStatement>,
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
      // expr COLLATE utf8mb4
      CollateExpression {
        operand: Option<ExpressionGroup>,
        collation: Option<CanBeIdentifierGroup>,
      },
      // expr AT TIME ZONE 'UTC'
      AtTimeZoneExpression {
        operand: Option<ExpressionGroup>,
        time_zone: Option<ExpressionGroup>,
      },
      // fn() IGNORE NULLS
      IgnoreNullsExpression {
        operand: Option<ExpressionGroup>,
      },
      // fn() RESPECT NULLS
      RespectNullsExpression {
        operand: Option<ExpressionGroup>,
      },
      // expr FORMAT JSON
      FormatExpression {
        operand: Option<ExpressionGroup>,
        format: Option<CanBeIdentifierGroup>,
      },
      // IF(cond, true, false)
      IfExpression {
        condition: Option<ExpressionGroup>,
        true_expr: Option<ExpressionGroup>,
        false_expr: Option<ExpressionGroup>,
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
      // DISTINCT expr, ALL expr
      SetQuantifiedExpression {
        set_quantifier: SetQuantifier,
        operand: Option<ExpressionGroup>,
      },
      // GROUP_CONCAT(col SEPARATOR ',')
      GroupConcatExpression {
        expressions: Vec<ExpressionGroup>,
        order_by_clause: Option<OrderByClause>,
        separator: Option<ExpressionGroup>,
      },
    }

    // Function invocations
    group ExpressionGroup, CallExpressionGroup {
      // fn(args)
      FunctionCall {
        function_reference: Option<FunctionReference>,
        arguments: Vec<ExpressionGroup>,
      },
      // COUNT(DISTINCT x)
      AggregateFunctionCall {
        function_reference: Option<FunctionReference>,
        arguments: Vec<ExpressionGroup>,
        order_by_clause: Option<OrderByClause>,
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
      // my_col
      ColumnReference {
        name: Option<CanBeIdentifierGroup>,
      },
      // my_table
      TableReference {
        name: Option<CanBeIdentifierGroup>,
      },
      // my_schema
      SchemaReference {
        name: Option<CanBeIdentifierGroup>,
      },
      // my_db
      DatabaseReference {
        name: Option<CanBeIdentifierGroup>,
      },
      // my_func
      FunctionReference {
        name: Option<CanBeIdentifierGroup>,
      },
      // my_type
      TypeReference {
        name: Option<CanBeIdentifierGroup>,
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
      // LATERAL (...)
      LateralExpression {
        subquery: Option<SubqueryExpression>,
      },
      // UNNEST(array)
      UnnestExpression {
        operand: Option<ExpressionGroup>,
      },
      // PIVOT (...)
      PivotExpression {
        table: Option<TableExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // UNPIVOT (...)
      UnpivotExpression {
        table: Option<TableExpressionGroup>,
        operand: Option<ExpressionGroup>,
      },
      // TABLESAMPLE (10 PERCENT)
      TableSampleExpression {
        table: Option<TableExpressionGroup>,
        operand: Option<ExpressionGroup>,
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
        columns: Vec<CanBeIdentifierGroup>,
      },
    }

    // Set operations: combine query results
    group ExpressionGroup, SetOperationGroup {
      // SELECT ... UNION SELECT ...
      UnionExpression {
        left: Option<DmlStatementGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<DmlStatementGroup>,
      },
      // SELECT ... INTERSECT SELECT ...
      IntersectExpression {
        left: Option<DmlStatementGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<DmlStatementGroup>,
      },
      // SELECT ... EXCEPT SELECT ...
      ExceptExpression {
        left: Option<DmlStatementGroup>,
        set_quantifier: Option<SetQuantifier>,
        right: Option<DmlStatementGroup>,
      },
    }

    // col INT NOT NULL
    ColumnDefinition {
      name: Option<CanBeIdentifierGroup>,
      data_type: Option<DataType>,
      constraints: Vec<ColumnConstraintGroup>,
    },
    // INT, VARCHAR(255)
    DataType {
      keyword: Option<TypeKeywordGroup>,
      name: Option<CanBeIdentifierGroup>,
      data_type_parameter: Option<DataTypeParameter>,
    },
    // INT(11), DECIMAL(10, 2) - type parameters
    DataTypeParameter {
      parameters: Vec<ExpressionGroup>,
    },
    // INDEX idx_name (col1, col2)
    IndexDefinition {
      name: Option<CanBeIdentifierGroup>,
      columns: Vec<OrderByItem>,
    },
    // PARTITION BY RANGE (col) (...)
    PartitionDefinition {
      expressions: Vec<ExpressionGroup>,
    },

    // Column-level constraints
    group ColumnConstraintGroup {
      // PRIMARY KEY (id)
      PrimaryKeyConstraint {
        columns: Vec<CanBeIdentifierGroup>,
      },
      // FOREIGN KEY (col) REFERENCES ...
      ForeignKeyConstraint {
        columns: Vec<CanBeIdentifierGroup>,
        references_constraint: Option<ReferencesConstraint>,
      },
      // UNIQUE (col)
      UniqueConstraint {
        columns: Vec<CanBeIdentifierGroup>,
      },
      // CHECK (expr)
      CheckConstraint {
        condition: Option<ExpressionGroup>,
      },
      // NOT NULL
      NotNullConstraint {
      },
      // NULL
      NullConstraint {
      },
      // DEFAULT expr
      DefaultConstraint {
        value: Option<ExpressionGroup>,
      },
      // AUTO_INCREMENT / AUTOINCREMENT / SERIAL
      AutoIncrementConstraint {
        token: Option<CanBeIdentifierGroup>,
      },
      // GENERATED ALWAYS AS (expr) STORED/VIRTUAL
      GeneratedConstraint {
        value: Option<ExpressionGroup>,
        storage: Option<GeneratedStorageKeywordGroup>,
      },
      // GENERATED ALWAYS AS IDENTITY
      IdentityConstraint {
        token: Option<CanBeIdentifierGroup>,
      },
      // COMMENT 'text'
      CommentConstraint {
        value: Option<StringLiteral>,
      },
      // COLLATE utf8
      CollateConstraint {
        collation: Option<CanBeIdentifierGroup>,
      },
      // REFERENCES table(col) ON DELETE CASCADE
      ReferencesConstraint {
        table: Option<TableReference>,
        columns: Vec<CanBeIdentifierGroup>,
        on_delete_action: Option<ConflictActionKeywordGroup>,
        on_update_action: Option<ConflictActionKeywordGroup>,
      },
      // CONSTRAINT name ...
      NamedConstraint {
        name: Option<CanBeIdentifierGroup>,
        constraint: Option<ColumnConstraintGroup>,
      },
      // ON UPDATE CURRENT_TIMESTAMP
      OnUpdateConstraint {
        value: Option<ExpressionGroup>,
      },
      // CHARACTER SET utf8
      CharacterSetConstraint {
        charset: Option<CanBeIdentifierGroup>,
      },
      // ENCODING AUTO
      EncodingConstraint {
        encoding: Option<CanBeIdentifierGroup>,
      },
      // INVISIBLE / VISIBLE
      VisibilityConstraint {
        visibility: Option<VisibilityKeywordGroup>,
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
        value: Option<ExpressionGroup>,
      },
      // COLLATE = utf8mb4_unicode_ci
      CollateProperty {
        value: Option<ExpressionGroup>,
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
        value: Option<ExpressionGroup>,
      },
      // TABLESPACE ts_name
      TablespaceProperty {
        value: Option<ExpressionGroup>,
      },
      // PARTITION BY ...
      PartitionByProperty {
        value: Option<ExpressionGroup>,
      },
      // CLUSTER BY (col)
      ClusterByProperty {
        value: Option<ExpressionGroup>,
      },
      // DISTRIBUTED BY (col)
      DistributedByProperty {
        value: Option<ExpressionGroup>,
      },
      // SORT BY (col)
      SortByProperty {
        value: Option<ExpressionGroup>,
      },
      // STORED AS PARQUET
      StoredAsProperty {
        value: Option<ExpressionGroup>,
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
    // col ASC NULLS FIRST
    OrderByItem {
      value: Option<ExpressionGroup>,
      order: Option<OrderKeywordGroup>,
      nulls_order: Option<NullsOrderKeywordGroup>,
    },
    // DISTINCT / ALL modifier on function args
    SetQuantifier {
      quantifier: Option<SetQuantifierKeywordGroup>,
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
    builder.start_node(OreqlSyntaxKind::SelectStatement);
    builder.start_node(OreqlSyntaxKind::SelectClause);
    builder.push_token(
      OreqlSyntaxKind::KeywordSelect,
      TextRange {
        start_byte_offset: 0,
        end_byte_offset: 6,
      },
    );
    builder.finish_node(OreqlSyntaxKind::SelectClause);
    builder.start_node(OreqlSyntaxKind::FromClause);
    builder.push_token(
      OreqlSyntaxKind::KeywordFrom,
      TextRange {
        start_byte_offset: 7,
        end_byte_offset: 11,
      },
    );
    builder.finish_node(OreqlSyntaxKind::FromClause);
    builder.start_node(OreqlSyntaxKind::WhereClause);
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
    builder.start_node(OreqlSyntaxKind::InsertStatement);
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
    builder.start_node(OreqlSyntaxKind::SelectStatement);
    builder.finish_node(OreqlSyntaxKind::SelectStatement);
    let tree = builder.finish();

    let root = tree.root();
    assert!(StatementGroup::cast(root).is_some());
    assert!(DmlStatementGroup::cast(root).is_some());
    assert!(ExpressionGroup::cast(root).is_none());
  }
}
