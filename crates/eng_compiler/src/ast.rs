use crate::parser::ParseContext;
use crate::source::SourceSpan;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScriptDecl {
    pub name: String,
    pub arg_name: Option<String>,
    pub arg_type: Option<String>,
    pub return_type: Option<String>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportDecl {
    pub target: String,
    pub target_span: SourceSpan,
    pub kind: String,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub parameters: Vec<FunctionParamDecl>,
    pub return_type: String,
    pub return_type_span: SourceSpan,
    pub return_unit: Option<String>,
    pub return_unit_span: Option<SourceSpan>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionParamDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArgsDecl {
    pub name: String,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub expression: String,
    pub expression_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReturnDecl {
    pub expression: String,
    pub expression_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassFieldDecl {
    pub name: String,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub default_value: Option<String>,
    pub default_value_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassValidationDecl {
    pub expression: String,
    pub expression_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassMethodDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub return_type: String,
    pub return_type_span: SourceSpan,
    pub return_unit: Option<String>,
    pub return_unit_span: Option<SourceSpan>,
    pub expression: String,
    pub expression_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassObjectDecl {
    pub name: String,
    pub class_name: String,
    pub class_name_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassObjectCopyDecl {
    pub name: String,
    pub source_name: String,
    pub source_name_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassObjectFieldDecl {
    pub owner_line: Option<usize>,
    pub name: String,
    pub expression: String,
    pub expression_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArgsFieldDecl {
    pub name: String,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub default_value: Option<String>,
    pub default_value_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateSpaceTypeBlockDecl {
    pub role: String,
    pub name: String,
    pub name_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateSpaceTypeMemberDecl {
    pub name: String,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DomainDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub type_parameters: Vec<DomainTypeParameterDecl>,
    pub package: Option<String>,
    pub version: Option<String>,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DomainTypeParameterDecl {
    pub kind: String,
    pub kind_span: SourceSpan,
    pub name: String,
    pub name_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DomainVariableDecl {
    pub role: String,
    pub name: String,
    pub name_span: SourceSpan,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConservationDecl {
    pub text: String,
    pub text_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComponentDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub domain: String,
    pub domain_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectDecl {
    pub left: String,
    pub left_span: SourceSpan,
    pub right: String,
    pub right_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemVariableDecl {
    pub role: String,
    pub name: String,
    pub name_span: SourceSpan,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub expression: Option<String>,
    pub expression_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateSpaceVectorDecl {
    pub role: String,
    pub name: String,
    pub name_span: SourceSpan,
    pub declared_type: Option<String>,
    pub type_span: Option<SourceSpan>,
    pub members: Vec<String>,
    pub expression_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EquationDecl {
    pub left: String,
    pub left_span: SourceSpan,
    pub right: String,
    pub right_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PromotionKind {
    Csv,
    Json,
    JsonRecords,
    Toml,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromotionDecl {
    pub kind: PromotionKind,
    pub promote_span: SourceSpan,
    pub format_span: SourceSpan,
    pub records_span: Option<SourceSpan>,
    pub source_expression: String,
    pub source_span: SourceSpan,
    pub source_binding: Option<String>,
    pub source_binding_span: Option<SourceSpan>,
    pub records_field: Option<String>,
    pub records_field_span: Option<SourceSpan>,
    pub as_span: SourceSpan,
    pub schema_name: String,
    pub schema_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FastBinding {
    pub name: String,
    pub expression: String,
    pub expression_span: SourceSpan,
    pub is_command_style: bool,
    pub promotion: Option<PromotionDecl>,
    pub db_read: Option<Box<DbReadDecl>>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstraintDecl {
    pub text: String,
    pub line: usize,
    pub span: SourceSpan,
    pub text_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MissingPolicyDecl {
    pub column: String,
    pub policy: String,
    pub line: usize,
    pub span: SourceSpan,
    pub policy_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SummaryDecl {
    pub source: String,
    pub statistics: Vec<String>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrintDecl {
    pub level: String,
    pub level_span: Option<SourceSpan>,
    pub template: String,
    pub template_span: SourceSpan,
    pub template_is_expression: bool,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CsvExportDecl {
    pub source: String,
    pub source_span: SourceSpan,
    pub format: String,
    pub format_span: SourceSpan,
    pub path: String,
    pub path_span: SourceSpan,
    pub to_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CsvExportFieldDecl {
    pub expression: String,
    pub expression_span: SourceSpan,
    pub display_unit: Option<String>,
    pub display_unit_span: Option<SourceSpan>,
    pub format: Option<String>,
    pub format_span: Option<SourceSpan>,
    pub as_span: SourceSpan,
    pub with_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DbTableTargetDecl {
    pub expression: String,
    pub expression_span: SourceSpan,
    pub connection: String,
    pub connection_span: SourceSpan,
    pub table: String,
    pub table_method_span: SourceSpan,
    pub table_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DbReadDecl {
    pub read_span: SourceSpan,
    pub sqlite_span: SourceSpan,
    pub target: DbTableTargetDecl,
    pub as_span: SourceSpan,
    pub schema_name: String,
    pub schema_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WriteDecl {
    pub format: String,
    pub format_span: Option<SourceSpan>,
    pub path: String,
    pub path_span: Option<SourceSpan>,
    pub db_target: Option<DbTableTargetDecl>,
    pub expression: String,
    pub expression_span: SourceSpan,
    pub to_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileOperationDecl {
    pub operation: String,
    pub source: String,
    pub source_span: SourceSpan,
    pub destination: Option<String>,
    pub destination_span: Option<SourceSpan>,
    pub to_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetDownloadDecl {
    pub url: String,
    pub url_span: SourceSpan,
    pub target: String,
    pub target_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessRunDecl {
    pub binding: Option<String>,
    pub binding_span: Option<SourceSpan>,
    pub command: String,
    pub command_span: Option<SourceSpan>,
    pub run_span: SourceSpan,
    pub command_keyword_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestDecl {
    pub name: String,
    pub name_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssertDecl {
    pub left: String,
    pub left_span: Option<SourceSpan>,
    pub operator: String,
    pub operator_span: Option<SourceSpan>,
    pub right: String,
    pub right_span: Option<SourceSpan>,
    pub tolerance: Option<String>,
    pub tolerance_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GoldenDecl {
    pub artifact: String,
    pub artifact_span: Option<SourceSpan>,
    pub expected: String,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandClauseDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub value: String,
    pub value_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandStyleDecl {
    pub verb: String,
    pub target: String,
    pub target_span: Option<SourceSpan>,
    pub clauses: Vec<CommandClauseDecl>,
    pub canonical: String,
    pub status: String,
    pub owner: Option<String>,
    pub line: usize,
    pub span: SourceSpan,
    pub expression_span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhereBlockDecl {
    pub owner_line: Option<usize>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WhereBindingDecl {
    pub owner_line: Option<usize>,
    pub name: String,
    pub expression: String,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WherePredicateDecl {
    pub owner_line: Option<usize>,
    pub expression: String,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OnBlockDecl {
    pub owner_line: Option<usize>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OnPredicateDecl {
    pub owner_line: Option<usize>,
    pub expression: String,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithBlockDecl {
    pub owner_line: Option<usize>,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WithOptionDecl {
    pub owner_line: Option<usize>,
    pub key: String,
    pub value: String,
    pub line: usize,
    pub span: SourceSpan,
    pub key_span: SourceSpan,
    pub value_span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectationSuiteDecl {
    pub target: String,
    pub target_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpectationDecl {
    pub suite_line: Option<usize>,
    pub text: String,
    pub text_span: SourceSpan,
    pub line: usize,
    pub span: SourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExplicitDecl {
    pub name: String,
    pub name_span: SourceSpan,
    pub type_name: String,
    pub type_span: SourceSpan,
    pub unit: Option<String>,
    pub unit_span: Option<SourceSpan>,
    pub expression: Option<String>,
    pub expression_span: Option<SourceSpan>,
    pub line: usize,
    pub span: SourceSpan,
    pub context: ParseContext,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AstItem {
    Schema(SchemaDecl),
    Script(ScriptDecl),
    Import(ImportDecl),
    Function(FunctionDecl),
    Args(ArgsDecl),
    Const(ConstDecl),
    Return(ReturnDecl),
    Struct(StructDecl),
    Class(ClassDecl),
    ClassField(ClassFieldDecl),
    ClassValidation(ClassValidationDecl),
    ClassMethod(ClassMethodDecl),
    ClassObject(ClassObjectDecl),
    ClassObjectCopy(ClassObjectCopyDecl),
    ClassObjectField(ClassObjectFieldDecl),
    ArgsField(ArgsFieldDecl),
    System(SystemDecl),
    StateSpaceTypeBlock(StateSpaceTypeBlockDecl),
    StateSpaceTypeMember(StateSpaceTypeMemberDecl),
    Domain(DomainDecl),
    DomainVariable(DomainVariableDecl),
    Conservation(ConservationDecl),
    Component(ComponentDecl),
    Port(PortDecl),
    Connect(ConnectDecl),
    SystemVariable(SystemVariableDecl),
    StateSpaceVector(StateSpaceVectorDecl),
    Equation(EquationDecl),
    Constraint(ConstraintDecl),
    FastBinding(FastBinding),
    ExplicitDecl(ExplicitDecl),
    MissingPolicy(MissingPolicyDecl),
    Summary(SummaryDecl),
    Print(PrintDecl),
    CsvExport(CsvExportDecl),
    CsvExportField(CsvExportFieldDecl),
    Write(WriteDecl),
    FileOperation(FileOperationDecl),
    NetDownload(NetDownloadDecl),
    ProcessRun(ProcessRunDecl),
    Test(TestDecl),
    Assert(AssertDecl),
    Golden(GoldenDecl),
    CommandStyle(CommandStyleDecl),
    WhereBlock(WhereBlockDecl),
    WhereBinding(WhereBindingDecl),
    WherePredicate(WherePredicateDecl),
    OnBlock(OnBlockDecl),
    OnPredicate(OnPredicateDecl),
    WithBlock(WithBlockDecl),
    WithOption(WithOptionDecl),
    ExpectationSuite(ExpectationSuiteDecl),
    Expectation(ExpectationDecl),
    ReservedKeywordUse { keyword: String, span: SourceSpan },
}

impl AstItem {
    /// Returns the parser-owned primary source occurrence for this item.
    ///
    /// This is the item's stable anchor, not necessarily its full syntactic
    /// extent. More specific ranges such as declaration names, types, units,
    /// expressions, and option values remain available on the variant data.
    pub fn primary_span(&self) -> SourceSpan {
        match self {
            Self::Schema(item) => item.span,
            Self::Script(item) => item.span,
            Self::Import(item) => item.span,
            Self::Function(item) => item.span,
            Self::Args(item) => item.span,
            Self::Const(item) => item.span,
            Self::Return(item) => item.span,
            Self::Struct(item) => item.span,
            Self::Class(item) => item.span,
            Self::ClassField(item) => item.span,
            Self::ClassValidation(item) => item.span,
            Self::ClassMethod(item) => item.span,
            Self::ClassObject(item) => item.span,
            Self::ClassObjectCopy(item) => item.span,
            Self::ClassObjectField(item) => item.span,
            Self::ArgsField(item) => item.span,
            Self::System(item) => item.span,
            Self::StateSpaceTypeBlock(item) => item.span,
            Self::StateSpaceTypeMember(item) => item.span,
            Self::Domain(item) => item.span,
            Self::DomainVariable(item) => item.span,
            Self::Conservation(item) => item.span,
            Self::Component(item) => item.span,
            Self::Port(item) => item.span,
            Self::Connect(item) => item.span,
            Self::SystemVariable(item) => item.span,
            Self::StateSpaceVector(item) => item.span,
            Self::Equation(item) => item.span,
            Self::Constraint(item) => item.span,
            Self::FastBinding(item) => item.span,
            Self::ExplicitDecl(item) => item.span,
            Self::MissingPolicy(item) => item.span,
            Self::Summary(item) => item.span,
            Self::Print(item) => item.span,
            Self::CsvExport(item) => item.span,
            Self::CsvExportField(item) => item.span,
            Self::Write(item) => item.span,
            Self::FileOperation(item) => item.span,
            Self::NetDownload(item) => item.span,
            Self::ProcessRun(item) => item.span,
            Self::Test(item) => item.span,
            Self::Assert(item) => item.span,
            Self::Golden(item) => item.span,
            Self::CommandStyle(item) => item.span,
            Self::WhereBlock(item) => item.span,
            Self::WhereBinding(item) => item.span,
            Self::WherePredicate(item) => item.span,
            Self::OnBlock(item) => item.span,
            Self::OnPredicate(item) => item.span,
            Self::WithBlock(item) => item.span,
            Self::WithOption(item) => item.span,
            Self::ExpectationSuite(item) => item.span,
            Self::Expectation(item) => item.span,
            Self::ReservedKeywordUse { span, .. } => *span,
        }
    }
}
