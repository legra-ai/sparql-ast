/// The four read-only forms of the SPARQL 1.2 Query Language.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum QueryForm {
    /// `SELECT`
    Select,
    /// `CONSTRUCT`
    Construct,
    /// `DESCRIBE`
    Describe,
    /// `ASK`
    Ask,
}

impl QueryForm {
    /// Every query form.
    pub const ALL: [Self; 4] = [Self::Select, Self::Construct, Self::Describe, Self::Ask];

    /// The keyword, in upper case. Keywords are matched in any case.
    #[must_use]
    pub const fn keyword(self) -> &'static str {
        match self {
            Self::Select => "SELECT",
            Self::Construct => "CONSTRUCT",
            Self::Describe => "DESCRIBE",
            Self::Ask => "ASK",
        }
    }

    /// Whether the form answers with RDF triples rather than a table or a
    /// boolean.
    #[must_use]
    pub const fn returns_graph(self) -> bool {
        matches!(self, Self::Construct | Self::Describe)
    }
}

/// The operations of SPARQL 1.2 Update.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum UpdateOperationKind {
    /// `LOAD`
    Load,
    /// `CLEAR`
    Clear,
    /// `DROP`
    Drop,
    /// `ADD`
    Add,
    /// `MOVE`
    Move,
    /// `COPY`
    Copy,
    /// `CREATE`
    Create,
    /// `INSERT DATA`
    InsertData,
    /// `DELETE DATA`
    DeleteData,
    /// `DELETE WHERE`
    DeleteWhere,
    /// The `DELETE`/`INSERT` operation with a `WHERE` clause. It starts with
    /// `WITH`, `DELETE` or `INSERT`.
    Modify,
}

impl UpdateOperationKind {
    /// Every update operation.
    pub const ALL: [Self; 11] = [
        Self::Load,
        Self::Clear,
        Self::Drop,
        Self::Add,
        Self::Move,
        Self::Copy,
        Self::Create,
        Self::InsertData,
        Self::DeleteData,
        Self::DeleteWhere,
        Self::Modify,
    ];

    /// The name the specification gives the operation.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Load => "LOAD",
            Self::Clear => "CLEAR",
            Self::Drop => "DROP",
            Self::Add => "ADD",
            Self::Move => "MOVE",
            Self::Copy => "COPY",
            Self::Create => "CREATE",
            Self::InsertData => "INSERT DATA",
            Self::DeleteData => "DELETE DATA",
            Self::DeleteWhere => "DELETE WHERE",
            Self::Modify => "DELETE/INSERT",
        }
    }

    /// Whether the specification lists the operation under graph management
    /// (section 3.2) rather than graph update (section 3.1).
    #[must_use]
    pub const fn is_graph_management(self) -> bool {
        matches!(
            self,
            Self::Create | Self::Drop | Self::Copy | Self::Move | Self::Add
        )
    }
}

/// What a statement does, as far as its first keywords tell.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum StatementKind {
    /// A read-only statement of the given form.
    Query(QueryForm),
    /// An update request whose first operation is of the given kind. Later
    /// operations, separated by `;`, may be of other kinds.
    Update(UpdateOperationKind),
    /// An update request with no operation: empty text, or a prologue alone.
    /// The grammar allows it.
    EmptyUpdate,
}

impl StatementKind {
    /// Whether the statement cannot change data: a query, or an update request
    /// with no operation.
    #[must_use]
    pub const fn is_read_only(self) -> bool {
        matches!(self, Self::Query(_) | Self::EmptyUpdate)
    }

    /// Whether the statement is an update request.
    #[must_use]
    pub const fn is_update_request(self) -> bool {
        matches!(self, Self::Update(_) | Self::EmptyUpdate)
    }
}

impl From<QueryForm> for StatementKind {
    fn from(form: QueryForm) -> Self {
        Self::Query(form)
    }
}

impl From<UpdateOperationKind> for StatementKind {
    fn from(operation: UpdateOperationKind) -> Self {
        Self::Update(operation)
    }
}
