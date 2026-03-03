// 从文件读取策略并解析
use std::env;
use std::fs;
use std::process;
use trade_lang::StrategyParser;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <strategy_file.trade>", args[0]);
        eprintln!("\nExample:");
        eprintln!("  {} examples/simple.trade", args[0]);
        process::exit(1);
    }

    let filename = &args[1];

    println!("📖 Reading strategy from: {}", filename);

    let code = match fs::read_to_string(filename) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("❌ Failed to read file: {}", e);
            process::exit(1);
        }
    };

    println!("🔍 Parsing strategy...\n");

    match StrategyParser::new().parse(&code) {
        Ok(strategy) => {
            println!("✅ Parse successful!\n");
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("📋 Strategy: {}", strategy.name);
            println!("   Version: {}", strategy.metadata.version);
            if let Some(desc) = &strategy.metadata.description {
                println!("   Description: {}", desc);
            }
            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

            println!("📦 Variables: {} declared", strategy.vars.vars.len());
            for var in &strategy.vars.vars {
                println!("   - {}: {:?}", var.name, var.var_type);
            }
            println!();

            println!("🎯 Trigger:");
            println!("   {:?}\n", strategy.trigger);

            println!("💰 Buy Config:");
            println!("   {:?}\n", strategy.buy);

            println!("💸 Sell Rules: {} rules", strategy.sell.len());
            for (i, rule) in strategy.sell.iter().enumerate() {
                println!("   [{}] {:?}", i + 1, rule);
            }
            println!();

            println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
            println!("🎉 Full AST:");
            println!("{:#?}", strategy);
        }
        Err(e) => {
            eprintln!("❌ Parse error: {:?}", e);
            process::exit(1);
        }
    }
}
