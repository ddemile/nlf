use std::{
    collections::HashMap, fmt::Debug, rc::Rc, str::FromStr
};

use nlf_shared::indexmap::IndexMap;
use serde::Serialize;

use crate::{
    analysis::Span, errors::{LanguageError, LanguageErrorKind, RuntimeError}, lexer::{KeywordKind, TokenKind}
};

#[derive(Debug)]
pub enum ParserError {
    UnexpectedToken(String),
    InvalidType(String),
    UnexpectedEndOfInput,
    InvalidUsage(String)
}

impl LanguageErrorKind for ParserError {}

#[derive(Serialize, Debug, Clone)]
pub enum Literal {
    String(String),
    Number(f64),
    Bool(bool),
    Void
}

#[derive(Serialize, Debug, Clone)]
#[serde(tag = "type")] // "type" field will contain the variant name
pub struct Block<T> {
    pub statements: Rc<[T]>,
    pub start: usize,
    pub end: usize
}

pub type ASTBlock = Block<ASTStatement>;
pub type IRBlock = Block<IRStatement>;
pub type TypedBlock = Block<TypedStatement>;

impl<T> Block<T> {
    pub fn get_span(&self) -> Span {
        Span { start: self.start, end: self.end }
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum Iterable {
    Range(Option<Expression>, Option<Expression>),
    Array(Expression)
}

#[derive(Serialize, Debug, Clone)]
pub struct ImportSpecifier {
    pub local: Expression,
}

#[derive(Serialize, Debug, Clone)]
pub struct StringLiteral {
    pub value: String,
    pub start: usize,
    pub end: usize
}

#[derive(Serialize, Debug, Clone)]
pub struct Identifier {
    pub value: String,
    pub start: usize,
    pub end: usize
}

impl Identifier {
    pub fn get_span(&self) -> Span {
        Span { start: self.start, end: self.end }
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum VariableDescriptor {
    Identifier(Identifier),
    Object(Vec<VariableDescriptor>)
}

#[derive(Serialize, Debug, Clone)]
pub struct Argument<T, TypeFormat> {
    pub variable: T,
    pub type_ref: Option<TypeRef>,
    pub ty: TypeFormat
}

#[derive(Serialize, Debug, Clone)]
pub struct Statement<T> {
    pub kind: T,
    pub start: usize,
    pub end: usize,
}

pub type ASTStatement = Statement<ASTStatementKind>;
pub type IRStatement = Statement<IRStatementKind>;
pub type TypedStatement = Statement<TypedStatementKind>;
pub type TyStatement = Statement<TyStatementKind>;

pub trait SyntaxTree: Clone {
    type Variable: Serialize + Clone;
    type Descriptor: Serialize + Clone;
    type Type: Serialize + Clone;
    type Argument: Serialize + Clone;
    type Specifier: Serialize + Clone = Self::Variable;
    
    fn wrap_statement_kind_wrapper(statement_kind: StatementKind<Self>) -> StatementKindWrapper;

    fn unwrap_statement_kind_wrapper(statement_kind_wrapper: StatementKindWrapper) -> StatementKind<Self>;
}

#[derive(Serialize, Debug, Clone)]
pub enum StatementKind<A: SyntaxTree> {
    Expression {
        expression: Expression,
    },
    If {
        condition: Expression,
        block: Block<Statement<Self>>,
        alternate: Option<Box<Statement<Self>>>,
    },
    For {
        variable: A::Variable,
        iterable: Iterable,
        statements: Rc<[Statement<Self>]>,
    },
    Function {
        variable: A::Variable,
        arguments: Vec<A::Argument>,
        block: Block<Statement<Self>>,
        return_type_ref: Option<TypeRef>,
        return_ty: A::Type
    },
    While {
        condition: Expression,
        statements: Rc<[Statement<Self>]>,
    },
    Return {
        expression: Expression,
    },
    Break,
    Continue,
    Block(Block<Statement<Self>>),
    Import {
        specifiers: Vec<A::Specifier>,
        source: StringLiteral,
    },
    Export {
        declaration: Box<Statement<Self>>,
    },
    Class {
        variable: A::Variable,
        methods: Vec<Statement<Self>>,
        fields: Vec<ASTStatement>,
        body_start: usize,
        body_end: usize
    },
    Field {
        visibility: Visibility,
        name: String,
        value: Expression,
        type_ref: Option<TypeRef>,
        ty: TypeId
    },
    Method {
        name: String,
        arguments: Vec<VariableRef>,
        block: Block<IRStatement>
    },
    VariableDefinition {
        descriptor: A::Descriptor,
        expression: Expression,
        type_ref: Option<TypeRef>,
        ty: A::Type
    },
    TypeAlias {
        ident: Identifier,
        type_ref: TypeRef,
        ty: A::Type
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ASTSyntaxTree;

impl SyntaxTree for ASTSyntaxTree {
    type Argument = Argument<Self::Variable, Self::Type>;
    type Descriptor = VariableDescriptor;
    type Type = ();
    type Variable = Identifier;

    fn wrap_statement_kind_wrapper(statement_kind: StatementKind<Self>) -> StatementKindWrapper {
        StatementKindWrapper::AST(statement_kind)
    }

    fn unwrap_statement_kind_wrapper(statement_kind_wrapper: StatementKindWrapper) -> StatementKind<Self> {
        let StatementKindWrapper::AST(statement_kind) = statement_kind_wrapper else {
            unreachable!()
        };

        statement_kind
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct IRSyntaxTree;

impl SyntaxTree for IRSyntaxTree {
    type Argument = Self::Variable;
    type Descriptor = Vec<Self::Variable>;
    type Type = ();
    type Variable = VariableRef;

    fn wrap_statement_kind_wrapper(statement_kind: StatementKind<Self>) -> StatementKindWrapper {
        StatementKindWrapper::IR(statement_kind)
    }

    fn unwrap_statement_kind_wrapper(statement_kind_wrapper: StatementKindWrapper) -> StatementKind<Self> {
        let StatementKindWrapper::IR(statement_kind) = statement_kind_wrapper else {
            unreachable!()
        };

        statement_kind
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TypedSyntaxTree;

impl SyntaxTree for TypedSyntaxTree {
    type Argument = Argument<Identifier, TypeId>;
    type Descriptor = VariableDescriptor;
    type Type = TypeId;
    type Variable = Identifier;

    fn wrap_statement_kind_wrapper(statement_kind: StatementKind<Self>) -> StatementKindWrapper {
        StatementKindWrapper::Typed(statement_kind)
    }

    fn unwrap_statement_kind_wrapper(statement_kind_wrapper: StatementKindWrapper) -> StatementKind<Self> {
        let StatementKindWrapper::Typed(statement_kind) = statement_kind_wrapper else {
            unreachable!()
        };

        statement_kind
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TySyntaxTree;

impl SyntaxTree for TySyntaxTree {
    type Argument = Argument<Identifier, TypeId>;
    type Descriptor = VariableDescriptor;
    type Type = TypeId;
    type Variable = Identifier;
    type Specifier = (Identifier, TypeId);

    fn wrap_statement_kind_wrapper(statement_kind: StatementKind<Self>) -> StatementKindWrapper {
        StatementKindWrapper::Ty(statement_kind)
    }

    fn unwrap_statement_kind_wrapper(statement_kind_wrapper: StatementKindWrapper) -> StatementKind<Self> {
        let StatementKindWrapper::Ty(statement_kind) = statement_kind_wrapper else {
            unreachable!()
        };

        statement_kind
    }
}

pub type ASTStatementKind = StatementKind<ASTSyntaxTree>;
pub type IRStatementKind = StatementKind<IRSyntaxTree>; 
pub type TypedStatementKind = StatementKind<TypedSyntaxTree>;
pub type TyStatementKind = StatementKind<TySyntaxTree>; 

impl<A: SyntaxTree> StatementKind<A> {
    pub fn into_statement(self, start: usize, end: usize) -> Statement<Self> {
        Statement { kind: self, start, end }
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum StatementKindWrapper {
    AST(ASTStatementKind),
    Typed(TypedStatementKind),
    Ty(StatementKind<TySyntaxTree>),
    IR(IRStatementKind)
}

#[derive(Serialize, Debug, Clone)]
pub enum LiteralExpressionKind {
    Literal,
    Variable,
    Object(IndexMap<String, Expression>),
    Array(Vec<Expression>),
    Function(Box<StatementKindWrapper>)
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum VariableKind {
    Local,
    Upvalue,
    Global
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariableRef {
    pub kind: VariableKind,
    pub name: Option<String>,
    pub slot: usize,
    pub depth: usize,
    pub start: usize,
    pub end: usize
}

#[derive(Serialize, Debug, Clone)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub start: usize,
    pub end: usize
}

#[derive(Serialize, Debug, Clone)]
pub enum ExpressionKind {
    Literal {
        r#type: LiteralExpressionKind,
        value: Literal,
    },
    Unary {
        left: Box<Expression>,
        operator: TokenKind,
    },
    Variable(VariableRef),
    Member {
        object: Box<Expression>,
        property: Box<Expression>,
    },
    Binary {
        left: Box<Expression>,
        operator: TokenKind,
        right: Box<Expression>,
    },
    Relational {
        left: Box<Expression>,
        operator: TokenKind,
        right: Box<Expression>,
    },
    Logical {
        left: Box<Expression>,
        operator: TokenKind,
        right: Box<Expression>,
    },
    Equality {
        left: Box<Expression>,
        operator: TokenKind,
        right: Box<Expression>,
    },
    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
    },
    Assignment {
        left: Box<Expression>,
        operator: TokenKind,
        right: Box<Expression>
    },
}

impl ExpressionKind {
    pub fn into_expression(self, start: usize, end: usize) -> Expression {
        Expression { kind: self, start, end }
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum Visibility {
    Public,
    Protected,
    Private,
}

impl Visibility {
    pub fn from(kind: &TokenKind) -> Self {
        match kind {
            TokenKind::Keyword(KeywordKind::Public) => Visibility::Public,
            TokenKind::Keyword(KeywordKind::Protected) => Visibility::Protected,
            TokenKind::Keyword(KeywordKind::Private) => Visibility::Private,
            _ => panic!("Expected a valid visibility keyword"),
        }
    }
}

#[derive(Serialize, Debug, Clone)]
#[serde(tag = "type")] // "type" field will contain the variant name
pub struct Program<T> {
    pub body: Rc<[T]>,
}

pub type ASTProgram = Program<ASTStatement>;
pub type IRProgram = Program<IRStatement>;
pub type TypedProgram = Program<TypedStatement>;

// Typing
#[derive(Serialize, Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TypeId(pub i32, pub u32);

impl TypeId {
    pub fn unknown() -> Self {
        Self(-1, 0)
    }
}

#[derive(Serialize, Debug, Clone)]
pub enum TypeRef {
    Named(Identifier),
    Array {
        type_ref: Box<TypeRef>,
        span: Span
    },
    Object {
        entries: IndexMap<String, TypeRef>,
        span: Span
    }
}

impl TypeRef {
    pub fn get_span(&self) -> Span {
        match self {
            Self::Named(ident) => Span { start: ident.start, end: ident.end },
            Self::Array { span, .. } | Self::Object { span, .. } => *span,
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct FunctionType {
    pub arguments: Vec<Argument<Identifier, TypeId>>,
    pub return_ty: TypeId
}

#[derive(Serialize, Debug, Clone)]
pub struct FieldType {
    pub name: String,
    pub visibility: Visibility,
    pub ty: TypeId
}

#[derive(Serialize, Debug, Clone)]
pub struct ClassType {
    pub name: String,
    pub methods: HashMap<String, FunctionType>,
    pub fields: Vec<FieldType>
}

#[derive(Serialize, Debug, Clone)]
pub enum Type {
    String,
    Number,
    Bool,
    Function(Box<FunctionType>),
    Class(Box<ClassType>),
    Instance {
        class: Box<ClassType>
    },
    Array(Box<Type>),
    Object(IndexMap<String, Type>),
    Unknown,
    Any,
    Alias(TypeId)
}

impl ToString for Type {
    fn to_string(&self) -> String {
        match self {
            Self::String => "string".to_string(),
            Self::Number => "number".to_string(),
            Self::Bool => "bool".to_string(),
            Self::Function(_function_type) => {
                format!("({}) => {}",
                    // function_type.arguments
                    //     .iter()
                    //     .map(|argument| format!("{}: {}", argument.variable.value, argument.ty.to_string()))
                    //     .collect::<Vec<String>>()
                    //     .join(", "),
                    // function_type.return_ty.to_string()
                    "not implemened",
                    "still not implemented"
                )
            },
            Self::Class(ClassType { name, .. }) => format!("class {}", name),
            Self::Instance { class: ClassType { name, .. }, .. } => format!("{}", name),
            Self::Array(ty) => format!("{}[]", ty.to_string()),
            Self::Object(entries) => {
                format!("{{ {} }}", entries.iter().map(|(key, value)| format!("{}: {}", key, value.to_string())).collect::<Vec<String>>().join(", "))
            },
            Self::Unknown => "unknown".to_string(),
            Self::Any => "any".to_string(),
            Self::Alias(_) => "type TODO = something".to_string()
        }
    }
}

impl FromStr for DefaultType {
    type Err = LanguageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "string" => Ok(DefaultType::String),
            "number" => Ok(DefaultType::Number),
            "bool" => Ok(DefaultType::Bool),
            "unknown" => Ok(DefaultType::Unknown),
            "any" => Ok(DefaultType::Any),
            _ => Err(LanguageError::from(RuntimeError::Custom("Failed to convert str to DefaultType".to_string())))
        }
    }
}

#[derive(Debug)]
pub struct TypeArena<T = Type> where T: Debug {
    types: Vec<T>,
    defaults: HashMap<DefaultType, TypeId>
}

#[derive(Hash, PartialEq, Eq, Debug)]
pub enum DefaultType {
    String,
    Number,
    Bool,
    Any,
    Unknown
}

// impl TypeArena<Type> {
//     pub fn register_defaults(&mut self) {
//         let mut register = |default_ty: DefaultType, ty: Type| {
//             let type_id = self.alloc(ty);
//             self.defaults.insert(default_ty, type_id);
//         };

//         register(DefaultType::String, Type::String);
//         register(DefaultType::Number, Type::Number);
//         register(DefaultType::Bool, Type::Bool);
//         register(DefaultType::Any, Type::Any);
//         register(DefaultType::Unknown, Type::Unknown);
//     }

//     pub fn get_default(&self, ty: DefaultType) -> TypeId {
//         self.defaults.get(&ty).unwrap().clone()
//     }
// }

// impl<T: Debug> TypeArena<T> {
//     pub fn new() -> Self {
//         Self { types: vec![], defaults: HashMap::new() }
//     }

//     pub fn alloc(&mut self, ty: T) -> TypeId {
//         let id = self.types.len() as u32;
//         self.types.push(ty);
//         TypeId(id)
//     }

//     pub fn get(&self, id: TypeId) -> &T {
//         &self.types[id.0 as usize]
//     }
// }