/// Trait for typed AST node wrappers
pub trait AstNode<'a>: Sized + Copy {
  /// Try to cast a syntax node to this typed node
  fn cast(node: crate::OreqlSyntaxNode, tree: &'a crate::SyntaxTree) -> Option<Self>;

  /// Underlying syntax node
  fn syntax(&self) -> crate::OreqlSyntaxNode;

  /// The syntax tree this node belongs to
  fn tree(&self) -> &'a crate::SyntaxTree;
}

// WARNING: variant fields are order-sensitive
// Duplicate kind or group fields use nth-based lookup by declaration order
// Vec<T> fields cannot be followed by scalar fields of the same kind
oreql_macros::define_syntax_variant! {
  #[derive(Debug, PartialOrd, Ord, Hash, enumset::EnumSetType)]
  #[repr(u16)]
  pub enum OreqlSyntaxKind {
    group TokenGroup {
      // Whitespace, newlines, comments
      group TriviaGroup {
        // ' ', '\t'
        Whitespace,
        group MaybeStatementDelimiterGroup {
          // '\n', '\r\n'
          Newline,
        }
        // -- line comment
        LineComment,
        // /* block comment */
        BlockComment,
        // DELIMITER //, SET SQLTERMINATOR !, --#SET TERMINATOR @
        DelimiterLine,
      }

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
        group MaybeStatementDelimiterGroup {
          // ;
          Semicolon,
          // Dynamic statement delimiter (e.g. `//` after `DELIMITER //`)
          CustomStatementDelimiter,
        }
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
        group ComparatorOperatorGroup {
          // =
          Eq,
          // != or <>
          Neq,
          // <
          Lt,
          // <=
          Lte,
          // >
          Gt,
          // >=
          Gte,
          // <=>
          NullSafeEq,
        }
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
        Identifier,
        // @param
        Parameter,
        // @@global_var
        SessionParameter,
        // unresolved name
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
        KeywordAgainst,
        group QuantifierKeywordGroup {
          group SetQuantifierKeywordGroup {
            // ALL
            KeywordAll,
          }
        }
        // ALTER
        group DdlKeywordGroup {
          KeywordAlter,
        }
        // ALWAYS
        KeywordAlways,
        // AND
        KeywordAnd,
        // ANTI
        KeywordAlways,
      KeywordAnti,
        group QuantifierKeywordGroup {
          // ANY
          KeywordAny,
        }
        // APPLY
        KeywordApply,
        // AS
        KeywordAs,
        // AT TIME ZONE
        KeywordAtTimeZone,
        group OrderKeywordGroup {
          // ASC
          KeywordAsc,
        }
        // ASOF
        KeywordAsof,
        // AUTO_INCREMENT
        KeywordAutoIncrement,
        // BEGIN
        group TclKeywordGroup {
          KeywordBegin,
        }
        // BETWEEN
        KeywordBetween,
        group TrimPositionKeywordGroup {
          // BOTH
          KeywordBoth,
        }
        // BY
        KeywordBy,
        // CACHE
        KeywordCache,
        // CASE
        KeywordCase,
        group ConflictHandlingKeywordGroup {
          // CASCADE
          KeywordCascade,
          // NO ACTION
          KeywordNoAction,
          // RESTRICT
          KeywordRestrict,
          // SET DEFAULT
          KeywordSetDefault,
          // SET NULL
          KeywordSetNull,
        }
        // CAST
        KeywordCast,
        // CHARACTER SET
        KeywordCharacterSet,
        // CHARACTER SET
        KeywordCharacterSet,
        // CHECK
        KeywordCheck,
        // CLUSTER BY
        KeywordClusterBy,
        // COLLATE
        KeywordCollate,
        // COLUMN
        KeywordColumn,
        // COMMENT
        KeywordComment,
        // COMMIT
        group TclKeywordGroup {
          KeywordCommit,
        }
        // CONFLICT
        KeywordConflict,
        // CONNECT BY
        KeywordConnectBy,
        // CONSTRAINT
        KeywordConstraint,
        // COPY
        KeywordCopy,
        // CREATE
        group DdlKeywordGroup {
          KeywordCreate,
        }
        // CROSS
        KeywordCross,
        // CUBE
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
        KeywordDefault,
        // DELETE
        group DmlKeywordGroup {
          KeywordDelete,
        }
        group OrderKeywordGroup {
          // DESC
          KeywordDesc,
        }
        // DESCRIBE
        KeywordDescribe,
        group SetQuantifierKeywordGroup {
          // DISTINCT
          KeywordDistinct,
        }
        // DISTRIBUTED BY
        KeywordDistributedBy,
        // DISTRIBUTE BY
        KeywordDistributeBy,
        // DIV
        KeywordDiv,
        // DROP
        group DdlKeywordGroup {
          KeywordDrop,
        }
        // DUPLICATE KEY
        KeywordDuplicateKey,
        // ELSE
        KeywordElse,
        // ENCODING
        KeywordEncoding,
        // END
        KeywordEnd,
        // ENGINE
        KeywordEngine,
        // ESCAPE
        KeywordEscape,
        // EXCEPT
        KeywordExcept,
        // EXCLUDE
        KeywordExclude,
        // EXECUTE
        group CommandKeywordGroup {
          KeywordExecute,
        }
        // EXISTS
        KeywordExists,
        // EXPLAIN
        KeywordExplain,
        // FALSE
        KeywordFalse,
        // FETCH
        group CommandKeywordGroup {
          KeywordFetch,
        }
        // FILE
        KeywordFile,
        // FILTER
        KeywordFilter,
        group NullsOrderKeywordGroup {
          // FIRST
          KeywordFirst,
        }
        // FOR
        KeywordFor,
        // FOREIGN KEY
        KeywordForeignKey,
        // FORMAT
        KeywordFormat,
        // FROM
        group DmlKeywordGroup {
          KeywordFrom,
        }
        // FULL
        KeywordFull,
        // FUNCTION
        KeywordFunction,
        // GLOB
        KeywordGlob,
        // GLOBAL
        KeywordGlobal,
        // GRANT
        group DclKeywordGroup {
          KeywordGrant,
        }
        // GENERATED
        KeywordGenerated,
        group GeneratedStorageKeywordGroup {
          // STORED
          KeywordStored,
          // VIRTUAL
          KeywordVirtual,
        }
        // GROUP BY
        KeywordGroupBy,
        // GROUPING SETS
        KeywordGroupingSets,
        // HAVING
        KeywordHaving,
        // IDENTITY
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
        KeywordIndex,
        // INNER
        KeywordInner,
        // INSERT
        group DmlKeywordGroup {
          KeywordInsert,
        }
        // INTERSECT
        KeywordIntersect,
        // INTO
        KeywordInto,
        group VisibilityKeywordGroup {
          // INVISIBLE
          KeywordInvisible,
        }
        // IS
        KeywordIs,
        // JOIN
        KeywordJoin,
        // KEEP
        KeywordKeep,
        group NullsOrderKeywordGroup {
          // LAST
          KeywordLast,
        }
        // KEY
        KeywordKey,
        // KILL
        KeywordKill,
        // LANGUAGE
        KeywordLanguage,
        // LATERAL
        KeywordLateral,
        group TrimPositionKeywordGroup {
          // LEADING
          KeywordLeading,
        }
        // LEFT
        KeywordLeft,
        // LIKE
        KeywordLike,
        // LIMIT
        KeywordLimit,
        // LOAD
        KeywordLoad,
        // LOCAL
        KeywordLocal,
        // LOCATION
        KeywordLocation,
        // LOCK
        KeywordLock,
        // MATCH
        KeywordMatch,
        // MATCHED
        KeywordMatched,
        // MATERIALIZED
        KeywordMaterialized,
        // MERGE
        group DmlKeywordGroup {
          KeywordMerge,
        }
        // MOD
        KeywordMod,
        // NATURAL
        KeywordNatural,
        // NEXT
        KeywordNext,
        // NOT
        KeywordNot,
        // NOWAIT
        KeywordNowait,
        // NOTNULL
        KeywordNotnull,
        // NULL
        KeywordNull,
        // NULLS
        KeywordNulls,
        // OF
        KeywordOf,
        // OFFSET
        KeywordOffset,
        // ON
        KeywordOn,
        // ONLY
        KeywordOnly,
        // OPERATOR
        KeywordOperator,
        // OR
        KeywordOr,
        // ORDER BY
        KeywordOrderBy,
        // ORDINALITY
        KeywordOrdinality,
        // OUT
        KeywordOut,
        // OUTER
        KeywordOuter,
        // OVER
        KeywordOver,
        // OVERLAPS
        KeywordOverlaps,
        // OVERWRITE
        KeywordOverwrite,
        // PARTITION
        KeywordPartition,
        // PARTITION BY
        KeywordPartitionBy,
        // PERCENT
        KeywordPercent,
        // PIVOT
        KeywordPivot,
        // PRAGMA
        KeywordPragma,
        // PRIMARY KEY
        KeywordPrimaryKey,
        // PRIOR
        KeywordPrior,
        // PROCEDURE
        KeywordProcedure,
        // QUALIFY
        KeywordQualify,
        // RANGE
        KeywordRange,
        // RECURSIVE
        KeywordRecursive,
        // REFERENCES
        KeywordReferences,
        // RENAME
        group DdlKeywordGroup {
          KeywordRename,
        }
        // REPLACE
        KeywordReplace,
        // RESPECT
        KeywordRespect,
        // RETURNING
        KeywordReturning,
        // REVOKE
        group DclKeywordGroup {
          KeywordRevoke,
        }
        // RIGHT
        KeywordRight,
        // RLIKE
        KeywordRlike,
        // ROLLBACK
        group TclKeywordGroup {
          KeywordRollback,
        }
        // ROLLUP
        KeywordRollup,
        // ROW
        KeywordRow,
        // ROWS
        KeywordRows,
        // ROW_FORMAT
        KeywordRowFormat,
        // SCHEMA
        KeywordSchema,
        // SELECT
        group DmlKeywordGroup {
          KeywordSelect,
        }
        // SEMI
        KeywordSemi,
        // SEPARATOR
        KeywordSeparator,
        // SEQUENCE
        KeywordSequence,
        // SESSION
        KeywordSession,
        // SESSION_USER
        KeywordSessionUser,
        // SET
        KeywordSet,
        // SHOW
        group CommandKeywordGroup {
          KeywordShow,
        }
        // SIMILAR TO
        KeywordSimilarTo,
        group QuantifierKeywordGroup {
          // SOME
          KeywordSome,
        }
        // SORT BY
        KeywordSortBy,
        // SORT BY
        KeywordSortBy,
        // START WITH
        KeywordStartWith,
        // STORED AS
        KeywordStoredAs,
        // STRAIGHT_JOIN
        KeywordStraightJoin,
        // TABLE
        KeywordTable,
        // TABLESAMPLE
        KeywordTableSample,
        // TABLESPACE
        KeywordTablespace,
        // TBLPROPERTIES
        KeywordTblproperties,
        // TEMPORARY, TEMP
        KeywordTemporary,
        // THEN
        KeywordThen,
        // TOP
        KeywordTop,
        group TrimPositionKeywordGroup {
          // TRAILING
          KeywordTrailing,
        }
        // TRIGGER
        KeywordTrigger,
        // TRUE
        KeywordTrue,
        // TRUNCATE
        group DdlKeywordGroup {
          KeywordTruncate,
        }
        // TYPE
        KeywordType,
        // UNCACHE
        KeywordUncache,
        group WindowExcludeKeywordGroup {
          // GROUP
          KeywordWindowGroup,
          // NO OTHERS
          KeywordNoOthers,
          // TIES
          KeywordTies,
        }
        group WindowFrameBoundKeywordGroup {
          // CURRENT ROW
          KeywordCurrentRow,
          // FOLLOWING
          KeywordFollowing,
          // PRECEDING
          KeywordPreceding,
        }
        // UNBOUNDED
        KeywordUnbounded,
        // UNION
        KeywordUnion,
        // UNIQUE
        KeywordUnique,
        // UNNEST
        KeywordUnnest,
        // UNPIVOT
        KeywordUnpivot,
        // UPDATE
        group DmlKeywordGroup {
          KeywordUpdate,
        }
        // USE
        KeywordUse,
        // USING
        KeywordUsing,
        // VALUES
        group DmlKeywordGroup {
          KeywordValues,
        }
        // VIEW
        KeywordView,
        group VisibilityKeywordGroup {
          // VISIBLE
          KeywordVisible,
        }
        // VOLATILE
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
        KeywordStorageIntegration,
        // STREAMLIT
        KeywordStreamlit,
        // TAG
        KeywordTag,
        // WAREHOUSE
        KeywordWarehouse,
        group CanBeIdentifierGroup {
          // ATTACH
          KeywordAttach,
          // COMMAND
          group CommandKeywordGroup {
            KeywordCommand,
          }
          // DETACH
          KeywordDetach,
          // EXPORT
          KeywordExport,
          // FINAL
          KeywordFinal,
          // GET
          KeywordGet,
          // INOUT
          KeywordInout,
          // PUT
          KeywordPut,
          // STREAM
          KeywordStream,
          // VAR
          KeywordVar,
        }
        // WINDOW
        KeywordWindow,
        // WITH
        group DmlKeywordGroup {
          KeywordWith,
        }
        // XOR
        KeywordXor,
        // ANALYZE
        KeywordAnalyze,
        // ISNULL
        KeywordIsnull,
        // SETTINGS
        KeywordSettings,
        // SHARE
        KeywordShare,
        // SQL SECURITY
        KeywordSqlSecurity,
        // CLUSTER BY
        KeywordClusterBy,
        // LOCALTIME
        KeywordLocaltime,
        // LOCALTIMESTAMP
        KeywordLocaltimestamp,
        // NAMESPACE
        KeywordNamespace,
        // CURRENT_SCHEMA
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
        KeywordRefresh,
        // VACUUM
        KeywordVacuum,
        // CALL
        KeywordCall,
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

    // Keywords that can be used as identifiers in non-keyword position
    group CanBeIdentifierGroup {
      KeywordFile,
      KeywordIsnull,
      KeywordKeep,
      KeywordKill,
      KeywordLock,
      KeywordOperator,
      KeywordOrdinality,
      KeywordOverwrite,
      KeywordRefresh,
      KeywordRename,
      KeywordSettings,
      KeywordVolatile,
      KeywordSeparator,
      KeywordRespect,
      KeywordConflict,
      KeywordShare,
      KeywordNowait,
      KeywordOf,
      KeywordLast,
      KeywordNulls,
      KeywordLocation,
      KeywordTblproperties,
      KeywordAutoIncrement,
      KeywordRowFormat,
      KeywordTablespace,
      KeywordEngine,
      KeywordEncoding,
      KeywordInvisible,
      KeywordVisible,
      KeywordAgainst,
      KeywordRefresh,
      KeywordVacuum,
      KeywordCall,
      KeywordPrior,
      KeywordAll,
      KeywordAnalyze,
      KeywordAlways,
      KeywordAnti,
      KeywordApply,
      KeywordAsc,
      KeywordAsof,
      KeywordBegin,
      KeywordBy,
      KeywordCache,
      KeywordCase,
      KeywordCollate,
      KeywordComment,
      KeywordCommit,
      KeywordConstraint,
      KeywordCopy,
      KeywordCube,
      KeywordCurrentSchema,
      KeywordDefault,
      KeywordDelete,
      KeywordDesc,
      KeywordDescribe,
      KeywordDiv,
      KeywordEnd,
      KeywordEscape,
      KeywordExecute,
      KeywordFalse,
      KeywordFile,
      KeywordFilter,
      KeywordFirst,
      KeywordFormat,
      KeywordFull,
      KeywordIsnull,
      KeywordKeep,
      KeywordKill,
      KeywordLeft,
      KeywordLimit,
      KeywordLoad,
      KeywordLock,
      KeywordMatch,
      KeywordMerge,
      KeywordNatural,
      KeywordNext,
      KeywordOffset,
      KeywordOperator,
      KeywordOrdinality,
      KeywordOver,
      KeywordOverlaps,
      KeywordOverwrite,
      KeywordPartition,
      KeywordPercent,
      KeywordPivot,
      KeywordPragma,
      KeywordRange,
      KeywordRecursive,
      KeywordReferences,
      KeywordRefresh,
      KeywordRename,
      KeywordReplace,
      KeywordRight,
      KeywordRollup,
      KeywordRow,
      KeywordRows,
      KeywordSemi,
      KeywordSet,
      KeywordSettings,
      KeywordShow,
      KeywordTemporary,
      KeywordTop,
      KeywordTrue,
      KeywordTruncate,
      KeywordUnique,
      KeywordUnnest,
      KeywordUnpivot,
      KeywordUpdate,
      KeywordUse,
      KeywordVolatile,
      KeywordWindow,
      KeywordVacuum,
      KeywordCall,
      Identifier,
      group JoinSideGroup {
        KeywordLeft,
        KeywordRight,
        KeywordFull,
      }
      group JoinKindGroup {
        KeywordAnti,
        KeywordCross,
        KeywordInner,
        KeywordOuter,
        KeywordSemi,
        KeywordStraightJoin,
      }
      group JoinMethodGroup {
        KeywordAsof,
        KeywordNatural,
      }
      Variable,
    }

    group NodeGroup {
      // top-level program
      Program {
        statements: Vec<StatementGroup>,
      },

      // Statements
      group StatementGroup {
        // Data manipulation: SELECT, INSERT, UPDATE, DELETE, MERGE
        group DmlStatementGroup {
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

        // Data definition: CREATE, ALTER, DROP, TRUNCATE
        group DdlStatementGroup {
          // CREATE TABLE/VIEW/INDEX ...
          group CreateStatementGroup {
            CreateTableStatement {
              with_clause: Option<WithClause>,
              table: Option<TableReference>,
              columns: Vec<ColumnDefinition>,
              constraints: Vec<ColumnConstraintGroup>,
              as_query: Option<SelectStatement>,
              partition_by_clause: Option<PartitionByClause>,
              settings_clause: Option<SettingsClause>,
              properties: Vec<TablePropertyGroup>,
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
          group AlterStatementGroup {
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
          group DropStatementGroup {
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
          TruncateTableStatement {
            tables: Vec<TableReference>,
          },
        }

        // Data control: GRANT, REVOKE
        group DclStatementGroup {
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

        // Transaction control: BEGIN, COMMIT, ROLLBACK
        group TclStatementGroup {
          // AUTO_INCREMENT
        KeywordAutoIncrement,
        // BEGIN ... END
          BeginStatement {
          },
          // COMMIT
          CommitStatement {
          },
          // ROLLBACK
          RollbackStatement {
          },
        }

        // Other statements
        // EXPLAIN SELECT ...
        ExplainStatement {
          statement: Option<StatementGroup>,
        },
        // DECLARE @x INT
        DeclareStatement {
          name: Option<CanBeIdentifierGroup>,
          data_type: Option<DataType>,
          default_value: Option<ExpressionGroup>,
        },
        // SET @x = 1
        SetStatement {
          name: Option<CanBeIdentifierGroup>,
          value: Option<ExpressionGroup>,
        },
        // SHOW TABLES
        ShowStatement {
          command_node: Option<CommandNode>,
          from_clause: Option<FromClause>,
          where_clause: Option<WhereClause>,
          limit_clause: Option<LimitClause>,
          offset_clause: Option<OffsetClause>,
        },
        // USE database
        UseStatement {
          database: Option<CanBeIdentifierGroup>,
        },
        // EXECUTE/EXEC proc
        ExecuteStatement {
          name: Option<CanBeIdentifierGroup>,
          arguments: Vec<ExpressionGroup>,
        },
        // CALL procedure(args)
        CallStatement {
          name: Option<CanBeIdentifierGroup>,
          arguments: Vec<ExpressionGroup>,
        },
        // COPY ... INTO ...
        CopyStatement {
          table: Option<TableReference>,
          from_clause: Option<FromClause>,
          into_clause: Option<IntoClause>,
        },
        // LOAD DATA ...
        LoadStatement {
          table: Option<TableReference>,
          into_clause: Option<IntoClause>,
        },
        // DESCRIBE/DESC table
        DescribeStatement {
          command_node: Option<CommandNode>,
          target: Option<TableReference>,
        },
        // PRAGMA ...
        PragmaStatement {
          command_node: Option<CommandNode>,
        },
        // ANALYZE [TABLE] t
        AnalyzeStatement {
          table: Option<TableReference>,
          partition_by_clause: Option<PartitionByClause>,
        },
        // COMMENT ON TABLE/COLUMN/VIEW/... IS 'text'
        group CommentStatementGroup {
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
        RefreshStatement {
          view: Option<TableReference>,
        },
        // LOCK TABLE t
        LockStatement {
          tables: Vec<TableReference>,
        },
        // VACUUM
        VacuumStatement {
          table: Option<TableReference>,
        },
        // KILL query_id
        KillStatement {
          target: Option<ExpressionGroup>,
        },
        // CACHE TABLE t
        CacheStatement {
          table: Option<TableReference>,
          as_query: Option<SelectStatement>,
        },
        // UNCACHE TABLE t
        UncacheStatement {
          table: Option<TableReference>,
        },
      }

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
        // OF
        KeywordOf,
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
        // WITH cte AS (...)
        WithClause {
          ctes: Vec<CommonTableExpressionClause>,
        },
        // PARTITION BY col
        PartitionByClause {
          expressions: Vec<ExpressionGroup>,
        },
        // WHEN cond THEN result
        WhenClause {
          condition: Option<ExpressionGroup>,
          result: Option<ExpressionGroup>,
        },
        group JoinClauseGroup {
          // ON condition
          JoinOnClause {
            condition: Option<ExpressionGroup>,
          },
          // USING (col)
          JoinUsingClause {
            columns: Vec<CanBeIdentifierGroup>,
          },
        }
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

      // Expressions: anything that produces a value
      group ExpressionGroup {
        // a + b, x AND y
        BinaryExpression {
          left: Option<ExpressionGroup>,
          operator: Option<OperatorGroup>,
          right: Option<ExpressionGroup>,
        },
        // -x, NOT y, PRIOR col
        UnaryExpression {
          operator: Option<OperatorGroup>,
          operand: Option<ExpressionGroup>,
        },
        // (expr)
        ParenExpression {
          inner: Option<ExpressionGroup>,
        },
        // col BETWEEN 1 AND 10
        BetweenExpression {
          operand: Option<ExpressionGroup>,
          low: Option<ExpressionGroup>,
          high: Option<ExpressionGroup>,
        },
        // col IN (1, 2, 3)
        InExpression {
          operand: Option<ExpressionGroup>,
          items: Vec<ExpressionGroup>,
          subquery: Option<SelectStatement>,
        },
        // col IS NULL, col IS DISTINCT FROM val
        IsExpression {
          operand: Option<ExpressionGroup>,
          right: Option<ExpressionGroup>,
        },
        // col LIKE 'pattern'
        LikeExpression {
          operand: Option<ExpressionGroup>,
          pattern: Option<ExpressionGroup>,
          escape: Option<ExpressionGroup>,
        },
        // col ILIKE 'pattern'
        IlikeExpression {
          operand: Option<ExpressionGroup>,
          pattern: Option<ExpressionGroup>,
          escape: Option<ExpressionGroup>,
        },
        // col RLIKE 'pattern'
        RlikeExpression {
          operand: Option<ExpressionGroup>,
          pattern: Option<ExpressionGroup>,
        },
        // col SIMILAR TO 'pattern'
        SimilarToExpression {
          operand: Option<ExpressionGroup>,
          pattern: Option<ExpressionGroup>,
          escape: Option<ExpressionGroup>,
        },
        // col GLOB 'pattern'
        GlobExpression {
          operand: Option<ExpressionGroup>,
          pattern: Option<ExpressionGroup>,
        },
        // (a, b) OVERLAPS (c, d)
        OverlapsExpression {
          left: Option<ExpressionGroup>,
          right: Option<ExpressionGroup>,
        },
        // CASE WHEN ... THEN ... END
        CaseExpression {
          operand: Option<ExpressionGroup>,
          when_clauses: Vec<WhenClause>,
          else_clause: Option<ElseClause>,
        },
        // CAST(x AS INT)
        CastExpression {
          operand: Option<ExpressionGroup>,
          data_type: DataType,
        },
        // TRY_CAST(x AS INT)
        TryCastExpression {
          operand: Option<ExpressionGroup>,
          data_type: DataType,
        },
        group QuantifiedExpressionGroup {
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
        SubqueryExpression {
          select_statement: Option<SelectStatement>,
        },
        // array[1]
        BracketExpression {
          operand: Option<ExpressionGroup>,
          index: Option<ExpressionGroup>,
        },
        // db.schema.table
        DotExpression {
          left: Option<ExpressionGroup>,
          right: Option<ExpressionGroup>,
        },
        // *
        StarExpression {
        },
        // table.*
        QualifiedStarExpression {
          qualifier: Option<TableReference>,
        },
        // :: type cast
        TypeCastExpression {
          operand: Option<ExpressionGroup>,
          data_type: DataType,
        },
        // placeholder: ?, $1, :name
        PlaceholderExpression {
          question: Option<Question>,
          parameter: Option<Parameter>,
        },
        // x -> x + 1
        LambdaExpression {
          parameters: Vec<CanBeIdentifierGroup>,
          body: Option<ExpressionGroup>,
        },
        // (1, 2, 3)
        TupleExpression {
          items: Vec<ExpressionGroup>,
        },
        // ROW(1, 2)
        RowExpression {
          items: Vec<ExpressionGroup>,
        },
        // ARRAY[1, 2, 3]
        ArrayExpression {
          items: Vec<ExpressionGroup>,
        },
        // MAP { 'a': 1, 'b': 2 }
        MapExpression {
          items: Vec<ExpressionGroup>,
        },
        // STRUCT(1 AS a, 2 AS b)
        StructExpression {
          items: Vec<ExpressionGroup>,
        },
        // JSON path expressions
        group JsonPathGroup {
          // Complete JSON path: $.store.book[0].title
          JsonPathExpression {
            operand: Option<ExpressionGroup>,
            segments: Vec<JsonPathGroup>,
          },
          // $ (root)
          JsonPathRoot {
            dollar: Dollar,
          },
          // .key
          JsonPathKey {
            key: Option<CanBeIdentifierGroup>,
          },
          // ..key (recursive descent)
          JsonPathRecursive {
            key: Option<CanBeIdentifierGroup>,
          },
          // [index]
          JsonPathSubscript {
            index: Option<ExpressionGroup>,
          },
          // [start:end]
          JsonPathSlice {
            start: Option<ExpressionGroup>,
            end: Option<ExpressionGroup>,
          },
          // [*] or .*
          JsonPathWildcard {
          },
          // [?(expr)]
          JsonPathFilter {
            question: Option<Question>,
            condition: Option<ExpressionGroup>,
          },
          // [expr1, expr2]
          JsonPathUnion {
            items: Vec<ExpressionGroup>,
          },
        }

        // Expressions modified by a qualifier (keyword syntax)
        group QualifiedExpressionGroup {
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
        group CallExpressionGroup {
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
        group LiteralNodeGroup {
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
        group ReferenceGroup {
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
      }

      // Table expressions: produce a table, not a scalar value
      group TableExpressionGroup {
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
      group SetOperationGroup {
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

      // DDL structural nodes
      group DdlNodeGroup {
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
          // CHARACTER SET
        KeywordCharacterSet,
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
            on_delete_action: Option<ConflictHandlingKeywordGroup>,
            on_update_action: Option<ConflictHandlingKeywordGroup>,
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
      group ErrorGroup {
        // error recovery node
        ErrorNode,
      }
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

    let root = tree.root;
    let select = SelectStatement::cast(root, &tree).unwrap();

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

    let root = tree.root;
    assert!(SelectStatement::cast(root, &tree).is_none());
    assert!(InsertStatement::cast(root, &tree).is_some());
  }

  /// Group node casts using predicate
  #[test]
  fn group_node_cast() {
    let mut builder = SyntaxTreeBuilder::new();
    builder.start_node(OreqlSyntaxKind::SelectStatement);
    builder.finish_node(OreqlSyntaxKind::SelectStatement);
    let tree = builder.finish();

    let root = tree.root;
    assert!(StatementGroup::cast(root, &tree).is_some());
    assert!(DmlStatementGroup::cast(root, &tree).is_some());
    assert!(ExpressionGroup::cast(root, &tree).is_none());
  }
}
