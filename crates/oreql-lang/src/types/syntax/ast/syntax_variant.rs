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
  #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
        KeywordAlter,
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
        KeywordBegin,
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
        KeywordCommit,
        // CONFLICT
        KeywordConflict,
        // CONNECT BY
        KeywordConnectBy,
        // CONSTRAINT
        KeywordConstraint,
        // COPY
        KeywordCopy,
        // CREATE
        KeywordCreate,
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
        KeywordDelete,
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
        KeywordDrop,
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
        KeywordExecute,
        // EXISTS
        KeywordExists,
        // EXPLAIN
        KeywordExplain,
        // FALSE
        KeywordFalse,
        // FETCH
        KeywordFetch,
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
        KeywordFrom,
        // FULL
        KeywordFull,
        // FUNCTION
        KeywordFunction,
        // GLOB
        KeywordGlob,
        // GLOBAL
        KeywordGlobal,
        // GRANT
        KeywordGrant,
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
        KeywordInsert,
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
        KeywordMerge,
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
        KeywordRename,
        // REPLACE
        KeywordReplace,
        // RESPECT
        KeywordRespect,
        // RETURNING
        KeywordReturning,
        // REVOKE
        KeywordRevoke,
        // RIGHT
        KeywordRight,
        // RLIKE
        KeywordRlike,
        // ROLLBACK
        KeywordRollback,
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
        KeywordSelect,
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
        KeywordShow,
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
        KeywordTruncate,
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
        KeywordUpdate,
        // USE
        KeywordUse,
        // USING
        KeywordUsing,
        // VALUES
        KeywordValues,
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
          KeywordCommand,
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
        KeywordWith,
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
            keyword_insert: KeywordInsert,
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
            keyword_update: KeywordUpdate,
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
            keyword_delete: KeywordDelete,
            from_clause: Option<FromClause>,
            where_clause: Option<WhereClause>,
            order_by_clause: Option<OrderByClause>,
            limit_clause: Option<LimitClause>,
            returning_clause: Option<ReturningClause>,
          },
          // MERGE INTO ...
          MergeStatement {
            with_clause: Option<WithClause>,
            keyword_merge: KeywordMerge,
            keyword_into: Option<KeywordInto>,
            target: Option<TableReference>,
            keyword_using: Option<KeywordUsing>,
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
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_temporary: Option<KeywordTemporary>,
              keyword_table: KeywordTable,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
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
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_temporary: Option<KeywordTemporary>,
              keyword_view: KeywordView,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              view: Option<TableReference>,
              as_query: Option<SelectStatement>,
              properties: Vec<TablePropertyGroup>,
            },
            CreateIndexStatement {
              keyword_create: KeywordCreate,
              keyword_unique: Option<KeywordUnique>,
              keyword_index: KeywordIndex,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              index: Option<CanBeIdentifierGroup>,
              table: Option<TableReference>,
              columns: Vec<OrderByItem>,
            },
            CreateSchemaStatement {
              keyword_create: KeywordCreate,
              keyword_schema: KeywordSchema,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            CreateDatabaseStatement {
              keyword_create: KeywordCreate,
              keyword_database: KeywordDatabase,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            CreateFunctionStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_function: KeywordFunction,
              name: Option<CanBeIdentifierGroup>,
              parameters: Vec<ColumnDefinition>,
              return_type: Option<DataType>,
              body: Option<StatementGroup>,
            },
            CreateProcedureStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_procedure: KeywordProcedure,
              name: Option<CanBeIdentifierGroup>,
              parameters: Vec<ColumnDefinition>,
              body: Option<StatementGroup>,
            },
            CreateTriggerStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_trigger: KeywordTrigger,
              name: Option<CanBeIdentifierGroup>,
              table: Option<TableReference>,
              body: Option<StatementGroup>,
            },
            CreateSequenceStatement {
              keyword_create: KeywordCreate,
              keyword_sequence: KeywordSequence,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            CreateTypeStatement {
              keyword_create: KeywordCreate,
              keyword_type: KeywordType,
              name: Option<CanBeIdentifierGroup>,
              data_type: Option<DataType>,
              columns: Vec<ColumnDefinition>,
            },
            // CREATE DICTIONARY ...
            CreateDictionaryStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_dictionary: KeywordDictionary,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE FILE FORMAT ...
            CreateFileFormatStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_file_format: KeywordFileFormat,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE MODEL ...
            CreateModelStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_model: KeywordModel,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
              select_statement: Option<SelectStatement>,
            },
            // CREATE NAMESPACE ...
            CreateNamespaceStatement {
              keyword_create: KeywordCreate,
              keyword_namespace: KeywordNamespace,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE SEMANTIC VIEW ...
            CreateSemanticViewStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_semantic_view: KeywordSemanticView,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE SINK ...
            CreateSinkStatement {
              keyword_create: KeywordCreate,
              keyword_sink: KeywordSink,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              select_statement: Option<SelectStatement>,
            },
            // CREATE SOURCE ...
            CreateSourceStatement {
              keyword_create: KeywordCreate,
              keyword_source: KeywordSource,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              columns: Vec<ColumnDefinition>,
            },
            // CREATE STAGE ...
            CreateStageStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_stage: KeywordStage,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE STORAGE INTEGRATION ...
            CreateStorageIntegrationStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_storage_integration: KeywordStorageIntegration,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE STREAMLIT ...
            CreateStreamlitStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_streamlit: KeywordStreamlit,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            // CREATE TAG ...
            CreateTagStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_tag: KeywordTag,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            // CREATE WAREHOUSE ...
            CreateWarehouseStatement {
              keyword_create: KeywordCreate,
              keyword_or: Option<KeywordOr>,
              keyword_replace: Option<KeywordReplace>,
              keyword_warehouse: KeywordWarehouse,
              keyword_if: Option<KeywordIf>,
              keyword_not: Option<KeywordNot>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
          }
          // ALTER TABLE/VIEW ...
          group AlterStatementGroup {
            AlterTableStatement {
              with_clause: Option<WithClause>,
              keyword_alter: KeywordAlter,
              keyword_table: KeywordTable,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              keyword_only: Option<KeywordOnly>,
              table: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterViewStatement {
              with_clause: Option<WithClause>,
              keyword_alter: KeywordAlter,
              keyword_view: KeywordView,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              view: Option<TableReference>,
              as_query: Option<SelectStatement>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterIndexStatement {
              keyword_alter: KeywordAlter,
              keyword_index: KeywordIndex,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              index: Option<CanBeIdentifierGroup>,
            },
            AlterSchemaStatement {
              keyword_alter: KeywordAlter,
              keyword_schema: KeywordSchema,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterDatabaseStatement {
              keyword_alter: KeywordAlter,
              keyword_database: KeywordDatabase,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterFunctionStatement {
              keyword_alter: KeywordAlter,
              keyword_function: KeywordFunction,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            AlterProcedureStatement {
              keyword_alter: KeywordAlter,
              keyword_procedure: KeywordProcedure,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            AlterTriggerStatement {
              keyword_alter: KeywordAlter,
              keyword_trigger: KeywordTrigger,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            AlterSequenceStatement {
              keyword_alter: KeywordAlter,
              keyword_sequence: KeywordSequence,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterTypeStatement {
              keyword_alter: KeywordAlter,
              keyword_type: KeywordType,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              data_type: Option<DataType>,
              columns: Vec<ColumnDefinition>,
            },
            AlterDictionaryStatement {
              keyword_alter: KeywordAlter,
              keyword_dictionary: KeywordDictionary,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterFileFormatStatement {
              keyword_alter: KeywordAlter,
              keyword_file_format: KeywordFileFormat,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterModelStatement {
              keyword_alter: KeywordAlter,
              keyword_model: KeywordModel,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterNamespaceStatement {
              keyword_alter: KeywordAlter,
              keyword_namespace: KeywordNamespace,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterSemanticViewStatement {
              keyword_alter: KeywordAlter,
              keyword_semantic_view: KeywordSemanticView,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            AlterSinkStatement {
              keyword_alter: KeywordAlter,
              keyword_sink: KeywordSink,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterSourceStatement {
              keyword_alter: KeywordAlter,
              keyword_source: KeywordSource,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterStageStatement {
              keyword_alter: KeywordAlter,
              keyword_stage: KeywordStage,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterStorageIntegrationStatement {
              keyword_alter: KeywordAlter,
              keyword_storage_integration: KeywordStorageIntegration,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterStreamlitStatement {
              keyword_alter: KeywordAlter,
              keyword_streamlit: KeywordStreamlit,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterTagStatement {
              keyword_alter: KeywordAlter,
              keyword_tag: KeywordTag,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
              properties: Vec<TablePropertyGroup>,
            },
            AlterWarehouseStatement {
              keyword_alter: KeywordAlter,
              keyword_warehouse: KeywordWarehouse,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
              properties: Vec<TablePropertyGroup>,
            },
          }
          // DROP TABLE/VIEW/INDEX ...
          group DropStatementGroup {
            DropTableStatement {
              keyword_drop: KeywordDrop,
              keyword_temporary: Option<KeywordTemporary>,
              keyword_table: KeywordTable,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              tables: Vec<TableReference>,
            },
            DropViewStatement {
              keyword_drop: KeywordDrop,
              keyword_temporary: Option<KeywordTemporary>,
              keyword_view: KeywordView,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              views: Vec<TableReference>,
            },
            DropIndexStatement {
              keyword_drop: KeywordDrop,
              keyword_index: KeywordIndex,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              index: Option<CanBeIdentifierGroup>,
            },
            DropSchemaStatement {
              keyword_drop: KeywordDrop,
              keyword_schema: KeywordSchema,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropDatabaseStatement {
              keyword_drop: KeywordDrop,
              keyword_database: KeywordDatabase,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropFunctionStatement {
              keyword_drop: KeywordDrop,
              keyword_function: KeywordFunction,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropProcedureStatement {
              keyword_drop: KeywordDrop,
              keyword_procedure: KeywordProcedure,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropTriggerStatement {
              keyword_drop: KeywordDrop,
              keyword_trigger: KeywordTrigger,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropSequenceStatement {
              keyword_drop: KeywordDrop,
              keyword_sequence: KeywordSequence,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropTypeStatement {
              keyword_drop: KeywordDrop,
              keyword_type: KeywordType,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropDictionaryStatement {
              keyword_drop: KeywordDrop,
              keyword_dictionary: KeywordDictionary,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropFileFormatStatement {
              keyword_drop: KeywordDrop,
              keyword_file_format: KeywordFileFormat,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropModelStatement {
              keyword_drop: KeywordDrop,
              keyword_model: KeywordModel,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropNamespaceStatement {
              keyword_drop: KeywordDrop,
              keyword_namespace: KeywordNamespace,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropSemanticViewStatement {
              keyword_drop: KeywordDrop,
              keyword_semantic_view: KeywordSemanticView,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropSinkStatement {
              keyword_drop: KeywordDrop,
              keyword_sink: KeywordSink,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropSourceStatement {
              keyword_drop: KeywordDrop,
              keyword_source: KeywordSource,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropStageStatement {
              keyword_drop: KeywordDrop,
              keyword_stage: KeywordStage,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropStorageIntegrationStatement {
              keyword_drop: KeywordDrop,
              keyword_storage_integration: KeywordStorageIntegration,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
            DropStreamlitStatement {
              keyword_drop: KeywordDrop,
              keyword_streamlit: KeywordStreamlit,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropTagStatement {
              keyword_drop: KeywordDrop,
              keyword_tag: KeywordTag,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<TableReference>,
            },
            DropWarehouseStatement {
              keyword_drop: KeywordDrop,
              keyword_warehouse: KeywordWarehouse,
              keyword_if: Option<KeywordIf>,
              keyword_exists: Option<KeywordExists>,
              name: Option<CanBeIdentifierGroup>,
            },
          }
          // TRUNCATE [TABLE] [ONLY] ...
          TruncateTableStatement {
            keyword_truncate: KeywordTruncate,
            keyword_table: Option<KeywordTable>,
            keyword_only: Option<KeywordOnly>,
            tables: Vec<TableReference>,
          },
        }

        // Data control: GRANT, REVOKE
        group DclStatementGroup {
          // GRANT ... TO ...
          GrantStatement {
            keyword_grant: KeywordGrant,
            privileges: Vec<CanBeIdentifierGroup>,
            on_target: Option<TableReference>,
            to_principals: Vec<CanBeIdentifierGroup>,
          },
          // REVOKE ... FROM ...
          RevokeStatement {
            keyword_revoke: KeywordRevoke,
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
            keyword_begin: KeywordBegin,
          },
          // COMMIT
          CommitStatement {
            keyword_commit: KeywordCommit,
          },
          // ROLLBACK
          RollbackStatement {
            keyword_rollback: KeywordRollback,
          },
        }

        // Other statements
        // EXPLAIN SELECT ...
        ExplainStatement {
          keyword_explain: KeywordExplain,
          statement: Option<StatementGroup>,
        },
        // DECLARE @x INT
        DeclareStatement {
          keyword_declare: KeywordDeclare,
          name: Option<CanBeIdentifierGroup>,
          data_type: Option<DataType>,
          default_value: Option<ExpressionGroup>,
        },
        // SET @x = 1
        SetStatement {
          keyword_set: KeywordSet,
          name: Option<CanBeIdentifierGroup>,
          value: Option<ExpressionGroup>,
        },
        // SHOW TABLES
        ShowStatement {
          keyword_show: KeywordShow,
          command_node: Option<CommandNode>,
          from_clause: Option<FromClause>,
          where_clause: Option<WhereClause>,
          limit_clause: Option<LimitClause>,
          offset_clause: Option<OffsetClause>,
        },
        // USE database
        UseStatement {
          keyword_use: KeywordUse,
          database: Option<CanBeIdentifierGroup>,
        },
        // EXECUTE/EXEC proc
        ExecuteStatement {
          keyword_execute: KeywordExecute,
          name: Option<CanBeIdentifierGroup>,
          arguments: Vec<ExpressionGroup>,
        },
        // CALL procedure(args)
        CallStatement {
          keyword_call: KeywordCall,
          name: Option<CanBeIdentifierGroup>,
          arguments: Vec<ExpressionGroup>,
        },
        // COPY ... INTO ...
        CopyStatement {
          keyword_copy: KeywordCopy,
          table: Option<TableReference>,
          from_clause: Option<FromClause>,
          into_clause: Option<IntoClause>,
        },
        // LOAD DATA ...
        LoadStatement {
          keyword_load: KeywordLoad,
          table: Option<TableReference>,
          into_clause: Option<IntoClause>,
        },
        // DESCRIBE/DESC table
        DescribeStatement {
          keyword_describe: Option<KeywordDescribe>,
          keyword_desc: Option<KeywordDesc>,
          command_node: Option<CommandNode>,
          target: Option<TableReference>,
        },
        // PRAGMA ...
        PragmaStatement {
          keyword_pragma: KeywordPragma,
          command_node: Option<CommandNode>,
        },
        // ANALYZE [TABLE] t
        AnalyzeStatement {
          keyword_analyze: KeywordAnalyze,
          keyword_table: Option<KeywordTable>,
          table: Option<TableReference>,
          partition_by_clause: Option<PartitionByClause>,
        },
        // COMMENT ON TABLE/COLUMN/VIEW/... IS 'text'
        group CommentStatementGroup {
          CommentTableStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_table: KeywordTable,
            target: Option<TableReference>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentColumnStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_column: KeywordColumn,
            target: Option<ColumnReference>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentViewStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_view: KeywordView,
            target: Option<TableReference>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentIndexStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_index: KeywordIndex,
            target: Option<CanBeIdentifierGroup>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentSchemaStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_schema: KeywordSchema,
            target: Option<CanBeIdentifierGroup>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentDatabaseStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_database: KeywordDatabase,
            target: Option<CanBeIdentifierGroup>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
          CommentFunctionStatement {
            keyword_comment: KeywordComment,
            keyword_on: KeywordOn,
            keyword_function: KeywordFunction,
            target: Option<CanBeIdentifierGroup>,
            keyword_is: KeywordIs,
            value: Option<ExpressionGroup>,
          },
        }
        // REFRESH MATERIALIZED VIEW
        RefreshStatement {
          keyword_refresh: KeywordRefresh,
          keyword_materialized: Option<KeywordMaterialized>,
          keyword_view: Option<KeywordView>,
          view: Option<TableReference>,
        },
        // LOCK TABLE t
        LockStatement {
          keyword_lock: KeywordLock,
          tables: Vec<TableReference>,
        },
        // VACUUM
        VacuumStatement {
          keyword_vacuum: KeywordVacuum,
          table: Option<TableReference>,
        },
        // KILL query_id
        KillStatement {
          keyword_kill: KeywordKill,
          target: Option<ExpressionGroup>,
        },
        // CACHE TABLE t
        CacheStatement {
          keyword_cache: KeywordCache,
          keyword_table: Option<KeywordTable>,
          table: Option<TableReference>,
          as_query: Option<SelectStatement>,
        },
        // UNCACHE TABLE t
        UncacheStatement {
          keyword_uncache: KeywordUncache,
          keyword_table: Option<KeywordTable>,
          table: Option<TableReference>,
        },
      }

      // Clauses: structural parts of statements
      group ClauseGroup {
        // SELECT a, b
        SelectClause {
          keyword_select: KeywordSelect,
          set_quantifier: Option<SetQuantifier>,
          expressions: Vec<ExpressionGroup>,
        },
        // FROM table
        FromClause {
          keyword_from: KeywordFrom,
          table_expression: Option<TableExpressionGroup>,
          tables: Vec<TableExpressionGroup>,
        },
        // WHERE cond
        WhereClause {
          keyword_where: KeywordWhere,
          condition: Option<ExpressionGroup>,
        },
        // GROUP BY col
        GroupByClause {
          keyword_group_by: KeywordGroupBy,
          grouping_modifier: Option<GroupingModifierGroup>,
          expressions: Vec<ExpressionGroup>,
        },
        // HAVING cond
        HavingClause {
          keyword_having: KeywordHaving,
          condition: Option<ExpressionGroup>,
        },
        // ORDER BY col ASC
        OrderByClause {
          keyword_order_by: KeywordOrderBy,
          order_by_item: Option<OrderByItem>,
          items: Vec<OrderByItem>,
        },
        // LIMIT 10
        LimitClause {
          keyword_limit: KeywordLimit,
          count: Option<ExpressionGroup>,
        },
        // OF
        KeywordOf,
        // OFFSET 5
        OffsetClause {
          keyword_offset: KeywordOffset,
          count: Option<ExpressionGroup>,
        },
        // FETCH FIRST 10 ROWS ONLY
        FetchClause {
          keyword_fetch: KeywordFetch,
          keyword_first: Option<KeywordFirst>,
          keyword_next: Option<KeywordNext>,
          count: Option<ExpressionGroup>,
          keyword_row: Option<KeywordRow>,
          keyword_rows: Option<KeywordRows>,
          keyword_only: Option<KeywordOnly>,
        },
        // WINDOW w AS (...)
        WindowClause {
          keyword_window: KeywordWindow,
          name: Option<CanBeIdentifierGroup>,
          keyword_as: Option<KeywordAs>,
          window_specification: Option<WindowSpecification>,
        },
        // QUALIFY row_number() > 1
        QualifyClause {
          keyword_qualify: KeywordQualify,
          condition: Option<ExpressionGroup>,
        },
        // INTO target
        IntoClause {
          keyword_into: KeywordInto,
          table: Option<TableReference>,
        },
        // SET col = val
        SetClause {
          keyword_set: KeywordSet,
          assignments: Vec<ExpressionGroup>,
        },
        // VALUES (1, 2), (3, 4)
        ValuesClause {
          keyword_values: KeywordValues,
          rows: Vec<ExpressionGroup>,
        },
        // RETURNING *
        ReturningClause {
          keyword_returning: KeywordReturning,
          expressions: Vec<ExpressionGroup>,
        },
        // WITH cte AS (...)
        WithClause {
          keyword_with: KeywordWith,
          keyword_recursive: Option<KeywordRecursive>,
          ctes: Vec<CommonTableExpressionClause>,
        },
        // PARTITION BY col
        PartitionByClause {
          keyword_partition_by: KeywordPartitionBy,
          expressions: Vec<ExpressionGroup>,
        },
        // WHEN cond THEN result
        WhenClause {
          keyword_when: KeywordWhen,
          condition: Option<ExpressionGroup>,
          keyword_then: Option<KeywordThen>,
          result: Option<ExpressionGroup>,
        },
        group JoinClauseGroup {
          // ON condition
          JoinOnClause {
            condition: Option<ExpressionGroup>,
          },
          // USING (col)
          JoinUsingClause {
            keyword_using: KeywordUsing,
            left_paren: Option<LParen>,
            columns: Vec<CanBeIdentifierGroup>,
            right_paren: Option<RParen>,
          },
        }
        // WHEN MATCHED THEN UPDATE ...
        MergeWhenClause {
          keyword_when: KeywordWhen,
          keyword_matched: Option<KeywordMatched>,
          condition: Option<ExpressionGroup>,
          keyword_then: Option<KeywordThen>,
          keyword_update: Option<KeywordUpdate>,
          set_clause: Option<SetClause>,
        },
        // WHEN NOT MATCHED THEN INSERT ...
        MergeInsertClause {
          keyword_when: KeywordWhen,
          keyword_not: Option<KeywordNot>,
          keyword_matched: Option<KeywordMatched>,
          condition: Option<ExpressionGroup>,
          keyword_then: Option<KeywordThen>,
          keyword_insert: Option<KeywordInsert>,
          values_clause: Option<ValuesClause>,
        },
        // name AS (SELECT ...) inside WITH
        CommonTableExpressionClause {
          name: Option<CanBeIdentifierGroup>,
          columns: Vec<CanBeIdentifierGroup>,
          keyword_as: Option<KeywordAs>,
          left_paren: Option<LParen>,
          select_statement: Option<SelectStatement>,
          right_paren: Option<RParen>,
        },
        // FOR UPDATE / FOR SHARE / FOR NO KEY UPDATE
        ForUpdateClause {
          keyword_for: KeywordFor,
          keyword_update: Option<KeywordUpdate>,
          keyword_share: Option<KeywordShare>,
          keyword_of: Option<KeywordOf>,
          of_tables: Vec<TableReference>,
          keyword_nowait: Option<KeywordNowait>,
        },
        // CONNECT BY PRIOR parent_id = id (Oracle)
        ConnectByClause {
          keyword_connect_by: KeywordConnectBy,
          keyword_prior: Option<KeywordPrior>,
          condition: Option<ExpressionGroup>,
        },
        // START WITH id = 1 (Oracle)
        StartWithClause {
          keyword_start_with: KeywordStartWith,
          condition: Option<ExpressionGroup>,
        },
        // ON CONFLICT (col) DO UPDATE SET ...
        OnConflictClause {
          keyword_on: KeywordOn,
          keyword_conflict: Option<KeywordConflict>,
          left_paren: Option<LParen>,
          columns: Vec<CanBeIdentifierGroup>,
          right_paren: Option<RParen>,
          set_clause: Option<SetClause>,
          where_clause: Option<WhereClause>,
        },
        // ON DUPLICATE KEY UPDATE col = val (MySQL)
        OnDuplicateKeyClause {
          keyword_on: KeywordOn,
          keyword_duplicate_key: Option<KeywordDuplicateKey>,
          keyword_update: Option<KeywordUpdate>,
          set_clause: Option<SetClause>,
        },
        // SELECT * EXCEPT(col) (BigQuery)
        SelectExceptClause {
          expression: Option<ExpressionGroup>,
          keyword_except: KeywordExcept,
          left_paren: Option<LParen>,
          columns: Vec<CanBeIdentifierGroup>,
          right_paren: Option<RParen>,
        },
        // SELECT * REPLACE(expr AS col) (BigQuery)
        SelectReplaceClause {
          expression: Option<ExpressionGroup>,
          keyword_replace: KeywordReplace,
          left_paren: Option<LParen>,
          expressions: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // MATCH_RECOGNIZE (...)
        MatchRecognizeClause {
          left_paren: Option<LParen>,
          partition_by_clause: Option<PartitionByClause>,
          order_by_clause: Option<OrderByClause>,
          right_paren: Option<RParen>,
        },
        // SETTINGS key = val (ClickHouse)
        SettingsClause {
          keyword_settings: KeywordSettings,
          settings: Vec<ExpressionGroup>,
        },
        // ELSE expr in CASE
        ElseClause {
          keyword_else: KeywordElse,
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
          left_paren: Option<LParen>,
          inner: Option<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // col BETWEEN 1 AND 10
        BetweenExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_between: KeywordBetween,
          low: Option<ExpressionGroup>,
          keyword_and: KeywordAnd,
          high: Option<ExpressionGroup>,
        },
        // col IN (1, 2, 3)
        InExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_in: KeywordIn,
          left_paren: Option<LParen>,
          items: Vec<ExpressionGroup>,
          subquery: Option<SelectStatement>,
          right_paren: Option<RParen>,
        },
        // col IS NULL, col IS DISTINCT FROM val
        IsExpression {
          operand: Option<ExpressionGroup>,
          keyword_is: KeywordIs,
          keyword_not: Option<KeywordNot>,
          right: Option<ExpressionGroup>,
        },
        // col LIKE 'pattern'
        LikeExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_like: KeywordLike,
          pattern: Option<ExpressionGroup>,
          keyword_escape: Option<KeywordEscape>,
          escape: Option<ExpressionGroup>,
        },
        // col ILIKE 'pattern'
        IlikeExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_ilike: KeywordIlike,
          pattern: Option<ExpressionGroup>,
          keyword_escape: Option<KeywordEscape>,
          escape: Option<ExpressionGroup>,
        },
        // col RLIKE 'pattern'
        RlikeExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_rlike: KeywordRlike,
          pattern: Option<ExpressionGroup>,
        },
        // col SIMILAR TO 'pattern'
        SimilarToExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_similar_to: KeywordSimilarTo,
          pattern: Option<ExpressionGroup>,
          keyword_escape: Option<KeywordEscape>,
          escape: Option<ExpressionGroup>,
        },
        // col GLOB 'pattern'
        GlobExpression {
          operand: Option<ExpressionGroup>,
          keyword_not: Option<KeywordNot>,
          keyword_glob: KeywordGlob,
          pattern: Option<ExpressionGroup>,
        },
        // (a, b) OVERLAPS (c, d)
        OverlapsExpression {
          left: Option<ExpressionGroup>,
          keyword_overlaps: KeywordOverlaps,
          right: Option<ExpressionGroup>,
        },
        // CASE WHEN ... THEN ... END
        CaseExpression {
          keyword_case: KeywordCase,
          operand: Option<ExpressionGroup>,
          when_clauses: Vec<WhenClause>,
          else_clause: Option<ElseClause>,
          keyword_end: KeywordEnd,
        },
        // CAST(x AS INT)
        CastExpression {
          keyword_cast: KeywordCast,
          left_paren: Option<LParen>,
          operand: Option<ExpressionGroup>,
          keyword_as: KeywordAs,
          data_type: DataType,
          right_paren: Option<RParen>,
        },
        // TRY_CAST(x AS INT)
        TryCastExpression {
          left_paren: Option<LParen>,
          operand: Option<ExpressionGroup>,
          keyword_as: KeywordAs,
          data_type: DataType,
          right_paren: Option<RParen>,
        },
        group QuantifiedExpressionGroup {
          // EXISTS (SELECT ...)
          ExistsExpression {
            keyword_exists: KeywordExists,
            subquery: Option<SubqueryExpression>,
          },
          // ANY (SELECT ...)
          AnyExpression {
            keyword_any: KeywordAny,
            subquery: Option<SubqueryExpression>,
          },
          // SOME (SELECT ...)
          SomeExpression {
            keyword_some: KeywordSome,
            subquery: Option<SubqueryExpression>,
          },
          // ALL (SELECT ...)
          AllExpression {
            keyword_all: KeywordAll,
            subquery: Option<SubqueryExpression>,
          },
        }
        // (SELECT ...)
        SubqueryExpression {
          left_paren: Option<LParen>,
          select_statement: Option<SelectStatement>,
          right_paren: Option<RParen>,
        },
        // array[1]
        BracketExpression {
          operand: Option<ExpressionGroup>,
          left_bracket: Option<LBracket>,
          index: Option<ExpressionGroup>,
          right_bracket: Option<RBracket>,
        },
        // db.schema.table
        DotExpression {
          left: Option<ExpressionGroup>,
          dot: Option<Dot>,
          right: Option<ExpressionGroup>,
        },
        // *
        StarExpression {
          star: Star,
        },
        // table.*
        QualifiedStarExpression {
          qualifier: Option<TableReference>,
          dot: Option<Dot>,
          star: Star,
        },
        // :: type cast
        TypeCastExpression {
          operand: Option<ExpressionGroup>,
          dcolon: Option<DColon>,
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
          arrow: Option<Arrow>,
          body: Option<ExpressionGroup>,
        },
        // (1, 2, 3)
        TupleExpression {
          l_paren: LParen,
          items: Vec<ExpressionGroup>,
          r_paren: RParen,
        },
        // ROW(1, 2)
        RowExpression {
          keyword_row: KeywordRow,
          left_paren: Option<LParen>,
          items: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // ARRAY[1, 2, 3]
        ArrayExpression {
          keyword_array: KeywordArray,
          left_bracket: Option<LBracket>,
          items: Vec<ExpressionGroup>,
          right_bracket: Option<RBracket>,
        },
        // MAP { 'a': 1, 'b': 2 }
        MapExpression {
          keyword_map: KeywordMap,
          items: Vec<ExpressionGroup>,
        },
        // STRUCT(1 AS a, 2 AS b)
        StructExpression {
          keyword_struct: KeywordStruct,
          left_paren: Option<LParen>,
          items: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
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
            dot: Option<Dot>,
            key: Option<CanBeIdentifierGroup>,
          },
          // ..key (recursive descent)
          JsonPathRecursive {
            dot_first: Option<Dot>,
            dot_second: Option<Dot>,
            key: Option<CanBeIdentifierGroup>,
          },
          // [index]
          JsonPathSubscript {
            left_bracket: Option<LBracket>,
            index: Option<ExpressionGroup>,
            right_bracket: Option<RBracket>,
          },
          // [start:end]
          JsonPathSlice {
            left_bracket: Option<LBracket>,
            start: Option<ExpressionGroup>,
            colon: Option<Colon>,
            end: Option<ExpressionGroup>,
            right_bracket: Option<RBracket>,
          },
          // [*] or .*
          JsonPathWildcard {
            left_bracket: Option<LBracket>,
            dot: Option<Dot>,
            star: Star,
            right_bracket: Option<RBracket>,
          },
          // [?(expr)]
          JsonPathFilter {
            left_bracket: Option<LBracket>,
            question: Option<Question>,
            left_paren: Option<LParen>,
            condition: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
            right_bracket: Option<RBracket>,
          },
          // [expr1, expr2]
          JsonPathUnion {
            left_bracket: Option<LBracket>,
            items: Vec<ExpressionGroup>,
            right_bracket: Option<RBracket>,
          },
        }

        // Expressions modified by a qualifier (keyword syntax)
        group QualifiedExpressionGroup {
          // expr AS name
          AliasExpression {
            expression: Option<ExpressionGroup>,
            keyword_as: Option<KeywordAs>,
            alias: Option<CanBeIdentifierGroup>,
          },
          // fn() FILTER (WHERE ...)
          FilterExpression {
            operand: Option<ExpressionGroup>,
            keyword_filter: Option<KeywordFilter>,
            left_paren: Option<LParen>,
            where_clause: Option<WhereClause>,
            right_paren: Option<RParen>,
          },
          // fn() WITHIN GROUP (ORDER BY ...)
          WithinGroupExpression {
            operand: Option<ExpressionGroup>,
            left_paren: Option<LParen>,
            order_by_clause: Option<OrderByClause>,
            right_paren: Option<RParen>,
          },
          // _utf8 'hello' (charset introducer)
          IntroducerExpression {
            charset: Option<CanBeIdentifierGroup>,
            operand: Option<ExpressionGroup>,
          },
          // expr COLLATE utf8mb4
          CollateExpression {
            operand: Option<ExpressionGroup>,
            keyword_collate: Option<KeywordCollate>,
            collation: Option<CanBeIdentifierGroup>,
          },
          // expr AT TIME ZONE 'UTC'
          AtTimeZoneExpression {
            operand: Option<ExpressionGroup>,
            keyword_at_time_zone: Option<KeywordAtTimeZone>,
            time_zone: Option<ExpressionGroup>,
          },
          // fn() IGNORE NULLS
          IgnoreNullsExpression {
            operand: Option<ExpressionGroup>,
            keyword_ignore: Option<KeywordIgnore>,
            keyword_nulls: Option<KeywordNulls>,
          },
          // fn() RESPECT NULLS
          RespectNullsExpression {
            operand: Option<ExpressionGroup>,
            keyword_respect: Option<KeywordRespect>,
            keyword_nulls: Option<KeywordNulls>,
          },
          // expr FORMAT JSON
          FormatExpression {
            operand: Option<ExpressionGroup>,
            keyword_format: Option<KeywordFormat>,
            format: Option<CanBeIdentifierGroup>,
          },
          // IF(cond, true, false)
          IfExpression {
            keyword_if: Option<KeywordIf>,
            left_paren: Option<LParen>,
            condition: Option<ExpressionGroup>,
            true_expr: Option<ExpressionGroup>,
            false_expr: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // CONVERT(expr, type) or CONVERT(expr USING charset)
          ConvertExpression {
            left_paren: Option<LParen>,
            operand: Option<ExpressionGroup>,
            keyword_using: Option<KeywordUsing>,
            data_type: Option<DataType>,
            right_paren: Option<RParen>,
          },
          // EXTRACT(YEAR FROM date)
          ExtractExpression {
            left_paren: Option<LParen>,
            field: Option<CanBeIdentifierGroup>,
            keyword_from: Option<KeywordFrom>,
            operand: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // SUBSTRING(str FROM 1 FOR 3)
          SubstringExpression {
            left_paren: Option<LParen>,
            operand: Option<ExpressionGroup>,
            keyword_from: Option<KeywordFrom>,
            from_expr: Option<ExpressionGroup>,
            keyword_for: Option<KeywordFor>,
            for_expr: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // TRIM(BOTH ' ' FROM str)
          TrimExpression {
            left_paren: Option<LParen>,
            trim_char: Option<ExpressionGroup>,
            keyword_from: Option<KeywordFrom>,
            operand: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // OVERLAY(str PLACING repl FROM pos FOR len)
          OverlayExpression {
            left_paren: Option<LParen>,
            operand: Option<ExpressionGroup>,
            placing: Option<ExpressionGroup>,
            keyword_from: Option<KeywordFrom>,
            from_expr: Option<ExpressionGroup>,
            keyword_for: Option<KeywordFor>,
            for_expr: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // POSITION(substr IN str)
          PositionExpression {
            left_paren: Option<LParen>,
            substr: Option<ExpressionGroup>,
            keyword_in: Option<KeywordIn>,
            operand: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // MATCH(col) AGAINST('text' IN BOOLEAN MODE)
          MatchAgainstExpression {
            keyword_match: Option<KeywordMatch>,
            columns: Vec<ExpressionGroup>,
            keyword_against: Option<KeywordAgainst>,
            against: Option<ExpressionGroup>,
          },
          // DISTINCT expr, ALL expr
          SetQuantifiedExpression {
            set_quantifier: SetQuantifier,
            operand: Option<ExpressionGroup>,
          },
          // GROUP_CONCAT(col SEPARATOR ',')
          GroupConcatExpression {
            left_paren: Option<LParen>,
            expressions: Vec<ExpressionGroup>,
            order_by_clause: Option<OrderByClause>,
            keyword_separator: Option<KeywordSeparator>,
            separator: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
        }

        // Function invocations
        group CallExpressionGroup {
          // fn(args)
          FunctionCall {
            function_reference: Option<FunctionReference>,
            left_paren: Option<LParen>,
            arguments: Vec<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // COUNT(DISTINCT x)
          AggregateFunctionCall {
            function_reference: Option<FunctionReference>,
            left_paren: Option<LParen>,
            arguments: Vec<ExpressionGroup>,
            order_by_clause: Option<OrderByClause>,
            right_paren: Option<RParen>,
          },
          // ROW_NUMBER() OVER (...)
          WindowFunctionCall {
            function_reference: Option<FunctionReference>,
            left_paren: Option<LParen>,
            arguments: Vec<ExpressionGroup>,
            right_paren: Option<RParen>,
            keyword_over: Option<KeywordOver>,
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
            keyword_true: Option<KeywordTrue>,
            keyword_false: Option<KeywordFalse>,
          },
          // NULL
          NullLiteral {
            keyword_null: KeywordNull,
          },
          // INTERVAL '1' DAY
          IntervalLiteral {
            keyword_interval: KeywordInterval,
            value: Option<ExpressionGroup>,
            unit: Option<CanBeIdentifierGroup>,
          },
          // DATE '2024-01-01'
          DateLiteral {
            keyword_date: KeywordDate,
            value: Option<StringLiteral>,
          },
          // TIME '12:30:00'
          TimeLiteral {
            keyword_time: KeywordTime,
            value: Option<StringLiteral>,
          },
          // TIMESTAMP '2024-01-01 00:00:00'
          TimestampLiteral {
            keyword_timestamp: KeywordTimestamp,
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
          join_clause: Option<JoinClauseGroup>,
        },
        // LATERAL (...)
        LateralExpression {
          keyword_lateral: KeywordLateral,
          subquery: Option<SubqueryExpression>,
        },
        // UNNEST(array)
        UnnestExpression {
          keyword_unnest: KeywordUnnest,
          left_paren: Option<LParen>,
          operand: Option<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // PIVOT (...)
        PivotExpression {
          table: Option<TableExpressionGroup>,
          keyword_pivot: KeywordPivot,
          operand: Option<ExpressionGroup>,
        },
        // UNPIVOT (...)
        UnpivotExpression {
          table: Option<TableExpressionGroup>,
          keyword_unpivot: KeywordUnpivot,
          left_paren: Option<LParen>,
          operand: Option<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // TABLESAMPLE (10 PERCENT)
        TableSampleExpression {
          table: Option<TableExpressionGroup>,
          keyword_table_sample: KeywordTableSample,
          left_paren: Option<LParen>,
          operand: Option<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // CROSS APPLY / OUTER APPLY (SQL Server)
        ApplyExpression {
          left: Option<TableExpressionGroup>,
          keyword_cross: Option<KeywordCross>,
          keyword_outer: Option<KeywordOuter>,
          keyword_apply: KeywordApply,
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
          keyword_table: KeywordTable,
          left_paren: Option<LParen>,
          call: Option<CallExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // MATCH_RECOGNIZE (...) (Oracle)
        MatchRecognizeExpression {
          table: Option<TableExpressionGroup>,
          match_recognize_clause: Option<MatchRecognizeClause>,
        },
        // table AS alias
        TableAliasExpression {
          table: Option<TableExpressionGroup>,
          keyword_as: Option<KeywordAs>,
          alias: Option<CanBeIdentifierGroup>,
          columns: Vec<CanBeIdentifierGroup>,
        },
      }

      // Set operations: combine query results
      group SetOperationGroup {
        // SELECT ... UNION SELECT ...
        UnionExpression {
          left: Option<DmlStatementGroup>,
          keyword_union: KeywordUnion,
          set_quantifier: Option<SetQuantifier>,
          right: Option<DmlStatementGroup>,
        },
        // SELECT ... INTERSECT SELECT ...
        IntersectExpression {
          left: Option<DmlStatementGroup>,
          keyword_intersect: KeywordIntersect,
          set_quantifier: Option<SetQuantifier>,
          right: Option<DmlStatementGroup>,
        },
        // SELECT ... EXCEPT SELECT ...
        ExceptExpression {
          left: Option<DmlStatementGroup>,
          keyword_except: KeywordExcept,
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
          left_paren: Option<LParen>,
          parameters: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // INDEX idx_name (col1, col2)
        IndexDefinition {
          keyword_index: Option<KeywordIndex>,
          name: Option<CanBeIdentifierGroup>,
          left_paren: Option<LParen>,
          columns: Vec<OrderByItem>,
          right_paren: Option<RParen>,
        },
        // PARTITION BY RANGE (col) (...)
        PartitionDefinition {
          keyword_partition_by: Option<KeywordPartitionBy>,
          expressions: Vec<ExpressionGroup>,
        },

        // Column-level constraints
        group ColumnConstraintGroup {
          // PRIMARY KEY (id)
          PrimaryKeyConstraint {
            keyword_primary_key: KeywordPrimaryKey,
            columns: Vec<CanBeIdentifierGroup>,
          },
          // FOREIGN KEY (col) REFERENCES ...
          ForeignKeyConstraint {
            keyword_foreign_key: KeywordForeignKey,
            columns: Vec<CanBeIdentifierGroup>,
            references_constraint: Option<ReferencesConstraint>,
          },
          // UNIQUE (col)
          UniqueConstraint {
            keyword_unique: KeywordUnique,
            left_paren: Option<LParen>,
            columns: Vec<CanBeIdentifierGroup>,
            right_paren: Option<RParen>,
          },
          // CHARACTER SET
        KeywordCharacterSet,
        // CHECK (expr)
          CheckConstraint {
            keyword_check: KeywordCheck,
            left_paren: Option<LParen>,
            condition: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // NOT NULL
          NotNullConstraint {
            keyword_not: KeywordNot,
            keyword_null: KeywordNull,
          },
          // NULL
          NullConstraint {
            keyword_null: KeywordNull,
          },
          // DEFAULT expr
          DefaultConstraint {
            keyword_default: KeywordDefault,
            value: Option<ExpressionGroup>,
          },
          // AUTO_INCREMENT / AUTOINCREMENT / SERIAL
          AutoIncrementConstraint {
            keyword_auto_increment: Option<KeywordAutoIncrement>,
            token: Option<CanBeIdentifierGroup>,
          },
          // GENERATED ALWAYS AS (expr) STORED/VIRTUAL
          GeneratedConstraint {
            keyword_generated: Option<KeywordGenerated>,
            keyword_always: Option<KeywordAlways>,
            keyword_as: Option<KeywordAs>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
            storage: Option<GeneratedStorageKeywordGroup>,
          },
          // GENERATED ALWAYS AS IDENTITY
          IdentityConstraint {
            keyword_generated: Option<KeywordGenerated>,
            keyword_always: Option<KeywordAlways>,
            keyword_as: Option<KeywordAs>,
            keyword_identity: Option<KeywordIdentity>,
            token: Option<CanBeIdentifierGroup>,
          },
          // COMMENT 'text'
          CommentConstraint {
            keyword_comment: KeywordComment,
            value: Option<StringLiteral>,
          },
          // COLLATE utf8
          CollateConstraint {
            keyword_collate: KeywordCollate,
            collation: Option<CanBeIdentifierGroup>,
          },
          // REFERENCES table(col) ON DELETE CASCADE
          ReferencesConstraint {
            keyword_references: KeywordReferences,
            table: Option<TableReference>,
            left_paren: Option<LParen>,
            columns: Vec<CanBeIdentifierGroup>,
            right_paren: Option<RParen>,
            keyword_on_delete: Option<KeywordOn>,
            keyword_delete: Option<KeywordDelete>,
            on_delete_action: Option<ConflictHandlingKeywordGroup>,
            keyword_on_update: Option<KeywordOn>,
            keyword_update: Option<KeywordUpdate>,
            on_update_action: Option<ConflictHandlingKeywordGroup>,
          },
          // CONSTRAINT name ...
          NamedConstraint {
            keyword_constraint: KeywordConstraint,
            name: Option<CanBeIdentifierGroup>,
            constraint: Option<ColumnConstraintGroup>,
          },
          // ON UPDATE CURRENT_TIMESTAMP
          OnUpdateConstraint {
            keyword_on: KeywordOn,
            keyword_update: KeywordUpdate,
            value: Option<ExpressionGroup>,
          },
          // CHARACTER SET utf8
          CharacterSetConstraint {
            keyword_character_set: KeywordCharacterSet,
            charset: Option<CanBeIdentifierGroup>,
          },
          // ENCODING AUTO
          EncodingConstraint {
            keyword_encoding: KeywordEncoding,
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
            keyword_engine: Option<KeywordEngine>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
          // CHARACTER SET = utf8mb4
          CharacterSetProperty {
            keyword_character_set: Option<KeywordCharacterSet>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
        // COLLATE = utf8mb4_unicode_ci
          CollateProperty {
            keyword_collate: Option<KeywordCollate>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
          // AUTO_INCREMENT = 1000
          AutoIncrementProperty {
            keyword_auto_increment: Option<KeywordAutoIncrement>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
          // COMMENT = 'text'
          CommentProperty {
            keyword_comment: Option<KeywordComment>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
          // ROW_FORMAT = DYNAMIC
          RowFormatProperty {
            keyword_row_format: Option<KeywordRowFormat>,
            eq: Option<Eq>,
            value: Option<ExpressionGroup>,
          },
          // TABLESPACE ts_name
          TablespaceProperty {
            keyword_tablespace: Option<KeywordTablespace>,
            value: Option<ExpressionGroup>,
          },
          // PARTITION BY ...
          PartitionByProperty {
            keyword_partition_by: Option<KeywordPartitionBy>,
            value: Option<ExpressionGroup>,
          },
          // CLUSTER BY (col)
          ClusterByProperty {
            keyword_cluster_by: Option<KeywordClusterBy>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // DISTRIBUTED BY (col)
          DistributedByProperty {
            keyword_distributed_by: Option<KeywordDistributedBy>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // SORT BY (col)
          SortByProperty {
            keyword_sort_by: Option<KeywordSortBy>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // STORED AS PARQUET
          StoredAsProperty {
            keyword_stored_as: Option<KeywordStoredAs>,
            value: Option<ExpressionGroup>,
          },
          // LOCATION '/path'
          LocationProperty {
            keyword_location: Option<KeywordLocation>,
            value: Option<ExpressionGroup>,
          },
          // TBLPROPERTIES ('key'='val')
          TablePropertiesProperty {
            keyword_tblproperties: Option<KeywordTblproperties>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
          // WITH (option = val)
          WithProperty {
            keyword_with: Option<KeywordWith>,
            left_paren: Option<LParen>,
            value: Option<ExpressionGroup>,
            right_paren: Option<RParen>,
          },
        }
      }

      // Grouping modifiers for GROUP BY
      group GroupingModifierGroup {
        // GROUPING SETS ((a), (b))
        GroupingSets {
          keyword_grouping_sets: KeywordGroupingSets,
          left_paren: Option<LParen>,
          sets: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // CUBE(a, b)
        Cube {
          keyword_cube: KeywordCube,
          left_paren: Option<LParen>,
          expressions: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
        // ROLLUP(a, b)
        Rollup {
          keyword_rollup: KeywordRollup,
          left_paren: Option<LParen>,
          expressions: Vec<ExpressionGroup>,
          right_paren: Option<RParen>,
        },
      }

      // Structural modifiers attached to expressions
      group QualifierGroup {
        // OVER (PARTITION BY a ORDER BY b ...)
        WindowSpecification {
          left_paren: Option<LParen>,
          window_name: Option<CanBeIdentifierGroup>,
          partition_by_clause: Option<PartitionByClause>,
          order_by_clause: Option<OrderByClause>,
          window_frame: Option<WindowFrame>,
          right_paren: Option<RParen>,
        },
        // ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
        WindowFrame {
          unit: Option<CanBeIdentifierGroup>,
          keyword_between: Option<KeywordBetween>,
          start_bound: Option<WindowFrameBound>,
          keyword_and: Option<KeywordAnd>,
          end_bound: Option<WindowFrameBound>,
          window_exclude: Option<WindowExclude>,
        },
        // UNBOUNDED PRECEDING, CURRENT ROW, 5 FOLLOWING
        WindowFrameBound {
          keyword_unbounded: Option<KeywordUnbounded>,
          value: Option<ExpressionGroup>,
          keyword: Option<WindowFrameBoundKeywordGroup>,
        },
        // EXCLUDE CURRENT ROW / EXCLUDE GROUP / EXCLUDE TIES / EXCLUDE NO OTHERS
        WindowExclude {
          keyword_exclude: KeywordExclude,
          keyword_current_row: Option<KeywordCurrentRow>,
          keyword: Option<WindowExcludeKeywordGroup>,
        },
        // col ASC NULLS FIRST
        OrderByItem {
          value: Option<ExpressionGroup>,
          order: Option<OrderKeywordGroup>,
          keyword_nulls: Option<KeywordNulls>,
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
