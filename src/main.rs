mod ast;

// lalrpop 会生成这个模块
#[allow(clippy::all)]
mod trade {
    include!(concat!(env!("OUT_DIR"), "/trade.rs"));
}

fn main() -> Result<(), Box<dyn std::error::Error>> { // 改为返回 Result 统一处理错误
    // ========== 核心修改：从文件读取 DSL 代码 ==========
    // 定义文件路径（相对路径，基于当前工作目录）
    let file_path = "./examples/advanced.trade";
    println!("🚀 Trade-Lang Parser Test\n");
    println!("📖 Reading test case from: {}", file_path);

    // 读取文件内容（处理文件读取错误）
    let test_code = std::fs::read_to_string(file_path).map_err(|e| {
        format!("Failed to read file '{}': {}", file_path, e)
    })?;

    println!("\nParsing strategy...\n");

    // 原有解析逻辑保持不变
    match trade::StrategyParser::new().parse(&test_code) { // 注意这里传引用 &test_code
        Ok(strategy) => {
            println!("✅ Parse successful!");
            println!("\n📋 Strategy: {}", strategy.name);
            println!("   Version: {}", strategy.metadata.version);
            println!("   Variables: {} declared", strategy.vars.vars.len());
            println!("   Trigger: {:?}", strategy.trigger);
            println!("   Buy config: {:?}", strategy.buy);
            println!("   Sell rules: {} rules", strategy.sell.len());
            println!("\n🎉 AST:");
            println!("{:#?}", strategy);
        }
        Err(e) => {
            eprintln!("❌ Parse error: {:?}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}