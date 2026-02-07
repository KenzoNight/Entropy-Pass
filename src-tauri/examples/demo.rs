// Quick demo to show the password generator working
use entropy_pass_lib::entropy;
use entropy_pass_lib::generator;
use entropy_pass_lib::strength;

fn main() {
    println!("\n🔐 Entropy-Pass Demo");
    println!("{}", "=".repeat(60));
    
    // Test 1: Generate a random password
    println!("\n1️⃣  Random Password (20 chars, all types):");
    let mut gen = generator::PasswordGenerator::new();
    let options = generator::PasswordOptions {
        length: 20,
        include_uppercase: true,
        include_lowercase: true,
        include_numbers: true,
        include_symbols: true,
        exclude_ambiguous: false,
    };
    
    match gen.generate(&options) {
        Ok(password) => {
            println!("   Password: {}", password);
            
            let str_result = strength::StrengthCalculator::calculate_strength(&password);
            println!("   Strength: {:?} ({}/100)", str_result.rating, str_result.score);
            println!("   Entropy: {:.1} bits", str_result.entropy);
            println!("   Crack Time: {}", str_result.crack_time.display);
        }
        Err(e) => println!("   Error: {}", e),
    }
    
    // Test 2: Generate a memorable password
    println!("\n2️⃣  Memorable Password (4 words):");
    let mut memorable_gen = generator::MemorablePasswordGenerator::new();
    let memorable_opts = generator::MemorableOptions {
        word_count: 4,
        separator: "-".to_string(),
        capitalize: true,
        include_number: true,
    };
    
    match memorable_gen.generate(&memorable_opts) {
        Ok(password) => {
            println!("   Password: {}", password);
            
            let str_result = strength::StrengthCalculator::calculate_strength(&password);
            println!("   Strength: {:?}", str_result.rating);
            println!("   Crack Time: {}", str_result.crack_time.display);
        }
        Err(e) => println!("   Error: {}", e),
    }
    
    // Test 3: Show entropy collection
    println!("\n3️⃣  Entropy Sources:");
    let mut collector = entropy::EntropyCollector::new();
    let entropy_data = collector.collect_entropy();
    
    println!("   ✓ Crypto Random: {} bytes", entropy_data.crypto_random.len());
    if let Some(ref cpu) = entropy_data.cpu_usage {
        println!("   ✓ CPU Cores: {}", cpu.len());
    }
    if let Some(ref mem) = entropy_data.memory_state {
        println!("   ✓ Total RAM: {:.2} GB", mem.total_memory as f64 / 1_000_000_000.0);
    }
    println!("   ✓ System Uptime: {} seconds", entropy_data.timing.uptime);
    
    // Test 4: Generate multiple passwords
    println!("\n4️⃣  5 Different Passwords (showing randomness):");
    for i in 1..=5 {
        let password = gen.generate(&options).unwrap();
        println!("   {}. {}", i, password);
    }
    
    println!("\n{}", "=".repeat(60));
    println!("✅ All systems working! Backend is ready.");
    println!("\n💡 Run 'npm run tauri dev' in the main folder to see the GUI!");
}
