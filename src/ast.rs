// AST 类型定义 - Trade-Lang V5.2

use std::collections::HashMap;

// ========== 顶层结构 ==========

#[derive(Debug, Clone, PartialEq)]
pub struct Strategy {
    pub name: String,
    pub metadata: StrategyMeta,
    pub vars: VarsBlock,
    pub trigger: Trigger,
    pub buy: BuyConfig,
    pub sell: Vec<SellRule>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StrategyMeta {
    pub version: String,
    pub description: Option<String>,
}

// ========== 变量声明块 ==========

#[derive(Debug, Clone, PartialEq)]
pub struct VarsBlock {
    pub vars: Vec<VarDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarDecl {
    pub name: String,
    pub var_type: VarType,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VarType {
    Price,
    Amount,
    Duration,
    TimePoint,
    Percent,
    Count,
}

// ========== 触发器系统 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    AddressFollow(AddressFollowConfig),
    TokenCreate(TokenCreateConfig),
    SmartMoneyFollow(SmartMoneyFollowConfig),
    PriceChange(PriceChangeConfig),
    Composite(CompositeConfig),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AddressFollowConfig {
    pub addresses: Vec<String>,
    pub threshold: u32,
    pub in_create_slot: bool,
    pub program: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenCreateConfig {
    pub program: String,
    pub filters: HashMap<String, FilterValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SmartMoneyFollowConfig {
    pub smart_money_addresses: Vec<String>,
    pub threshold: u32,
    pub time_window: Duration,
    pub program: String,
    pub min_buy_amount: Option<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PriceChangeConfig {
    pub token_mint: String,
    pub conditions: HashMap<String, ConditionValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompositeConfig {
    pub mode: CompositeMode,
    pub triggers: Vec<Trigger>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompositeMode {
    And,
    Or,
}

// ========== 买入配置 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum BuyConfig {
    PumpBuy(PumpBuyConfig),
    JupiterBuy(JupiterBuyConfig),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PumpBuyConfig {
    pub amount: Value,
    pub slippage: Percent,
    pub max_retries: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct JupiterBuyConfig {
    pub amount: Value,
    pub slippage: Percent,
}

// ========== 卖出规则 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum SellRule {
    // 简单条件 => 操作符
    Simple {
        condition: Condition,
        operator: Operator,
    },
    // OneOf[condition1 => op1, condition2 => op2]
    OneOf {
        branches: Vec<(Condition, Operator)>,
    },
    // 变量赋值
    Assignment {
        var_name: String,
        value: DataExpr,
    },
}

// ========== 条件 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum Condition {
    // 比较运算
    Compare {
        left: DataExpr,
        op: CompareOp,
        right: DataExpr,
    },
    // timeout(duration)
    Timeout(Duration),
    // migrate
    Migrate,
    // WaitFor { condition, check_interval, max_checks }
    WaitFor {
        condition: Box<Condition>,
        check_interval: Duration,
        max_checks: u32,
    },
    // 默认条件 _
    Default,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CompareOp {
    Eq, // ==
    Ne, // !=
    Lt, // <
    Le, // <=
    Gt, // >
    Ge, // >=
}

// ========== 数据表达式 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum DataExpr {
    // 变量引用
    Var(String),
    // 字面量值
    Literal(Value),
    // 数据项（如 PumpPrice, TopPrice 等）
    DataItem(DataItem),
    // 二元运算
    BinOp {
        left: Box<DataExpr>,
        op: BinOp,
        right: Box<DataExpr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataItem {
    PumpPrice,
    PumpPoolSize,
    TopPrice,
    Entry,
    RemainingBalance,
    ElapsedTime,
    CurrentTime,
    BuyTime,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add, // +
    Sub, // -
    Mul, // *
    Div, // /
}

// ========== 操作符 ==========

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    // Done PumpSell { ... }
    Done {
        executor: SellExecutor,
    },
    // Next
    Next,
    // 直接执行卖出
    Sell {
        executor: SellExecutor,
    },
    // TrailStop
    TrailStop {
        trail_percent: Percent,
        activation_price: DataExpr,
        check_interval: Duration,
        executor: SellExecutor,
    },
    // DynamicBatchSell
    DynamicBatchSell {
        batches: DataExpr,
        interval: Duration,
        amount: DataExpr,
        executor: SellExecutor,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum SellExecutor {
    PumpSell {
        amount: AmountExpr,
        slippage: Option<Percent>,
    },
    PumpSwapSell {
        amount: AmountExpr,
    },
    JupiterSell {
        amount: AmountExpr,
        slippage: Option<Percent>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AmountExpr {
    Percent(Percent),
    DataExpr(DataExpr),
}

// ========== 基础类型 ==========

#[derive(Debug, Clone, PartialEq)]
pub struct Percent {
    pub value: f64, // 内部存储为 0-100 的值
}

impl Percent {
    pub fn new(value: f64) -> Self {
        Self { value }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Duration {
    pub seconds: u64,
}

impl Duration {
    pub fn from_seconds(seconds: u64) -> Self {
        Self { seconds }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Number(f64),
    String(String),
    Sol(f64), // SOL 数量
    Percent(Percent),
    Duration(Duration),
}

#[derive(Debug, Clone, PartialEq)]
pub enum FilterValue {
    Sol(f64),
    StringList(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConditionValue {
    Percent(Percent),
    Duration(Duration),
    Sol(f64),
}
