// Trade-Lang Parser Library
// 提供 AST 和解析器供外部使用

pub mod ast;

// lalrpop 会生成这个模块
#[allow(clippy::all)]
pub mod trade {
    include!(concat!(env!("OUT_DIR"), "/trade.rs"));
}

// Re-export 主要类型
pub use ast::*;
pub use trade::StrategyParser;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_strategy() {
        let code = r#"
strategy "test" {
    version = "1.0.0"
    
    vars {
        count: Count;
    }
    
    trigger: AddressFollow {
        addresses = ["addr1", "addr2"]
        threshold = 2
        in_create_slot = true
    }
    
    buy: PumpBuy {
        amount = 0.1 SOL
        slippage = 10%
    }
    
    sell: [
        PumpPrice >= entry * 2.0 => PumpSell { amount = 100% }
    ]
}
"#;

        let result = StrategyParser::new().parse(code);
        assert!(result.is_ok());
        let strategy = result.unwrap();
        assert_eq!(strategy.name, "test");
        assert_eq!(strategy.metadata.version, "1.0.0");
    }

    #[test]
    fn test_expression_parsing() {
        let code = r#"
strategy "expr_test" {
    version = "1.0.0"
    vars {}
    
    trigger: TokenCreate {
        program = "Test"
    }
    
    buy: PumpBuy {
        amount = 0.1 SOL
        slippage = 10%
    }
    
    sell: [
        PumpPrice >= entry * 2.0 + 1.5 => PumpSell { amount = 50% }
    ]
}
"#;

        let result = StrategyParser::new().parse(code);
        assert!(result.is_ok());
    }

    #[test]
    fn test_one_of() {
        let code = r#"
strategy "oneof_test" {
    version = "1.0.0"
    vars {}
    
    trigger: TokenCreate {
        program = "Test"
    }
    
    buy: PumpBuy {
        amount = 0.1 SOL
        slippage = 10%
    }
    
    sell: [
        OneOf[
            PumpPrice >= entry * 3.0 => PumpSell { amount = 100% },
            timeout(60s) => PumpSell { amount = 50% }
        ]
    ]
}
"#;

        let result = StrategyParser::new().parse(code);
        assert!(result.is_ok());
        let strategy = result.unwrap();

        // 检查 OneOf 结构
        assert_eq!(strategy.sell.len(), 1);
        match &strategy.sell[0] {
            SellRule::OneOf { branches } => {
                assert_eq!(branches.len(), 2);
            }
            _ => panic!("Expected OneOf"),
        }
    }

    #[test]
    fn test_variable_assignment() {
        let code = r#"
strategy "var_test" {
    version = "1.0.0"
    
    vars {
        my_var: Count;
        peak: Price;
    }
    
    trigger: TokenCreate {
        program = "Test"
    }
    
    buy: PumpBuy {
        amount = 0.1 SOL
        slippage = 10%
    }
    
    sell: [
        my_var = TopPrice,
        peak = entry * 2.0,
        PumpPrice >= peak => PumpSell { amount = 100% }
    ]
}
"#;

        let result = StrategyParser::new().parse(code);
        assert!(result.is_ok());
        let strategy = result.unwrap();

        assert_eq!(strategy.vars.vars.len(), 2);
        assert_eq!(strategy.sell.len(), 3);
    }
}
