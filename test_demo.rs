// Quick demo to show the password generator working
use entropy_pass_lib::*;

fn main() {
    println!("🔐 Entropy-Pass Demo\n");
    println!("=".repeat(60));
    
    // Test 1: Generate a random password
    println!("\n1️⃣  Generating Random Password...");
    let mut generator = generator::PasswordGenerator::new();
    let options = generator::PasswordOptions {
        length: 20,
        include_uppercase: true,
        include_lowercase: true,
        include_numbers: true,
        include_symbols: true,
        exclude_ambiguous: false,
    };
    
    match generator.generate(&options) {
        Ok(password) => {
            println!("   Password: {}", password);
            
            // Calculate strength
            let strength = strength::StrengthCalculator::calculate_strength(&password);
            println!("   Strength: {:?}", strength.rating);
            println!("   Entropy: {:.1} bits", strength.entropy);
            println!("   Score: {}/100", strength.score);
            println!("   Crack Time: {}", strength.crack_time.display);
        }
        Err(e) => println!("   Error: {}", e),
    }
    
    // Test 2: Generate a memorable password
    println!("\n2️⃣  Generating Memorable Password...");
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
            
            let strength = strength::StrengthCalculator::calculate_strength(&password);
            println!("   Strength: {:?}", strength.rating);
            println!("   Crack Time: {}", strength.crack_time.display);
        }
        Err(e) => println!("   Error: {}", e),
    }
    
    // Test 3: Show entropy collection
    println!("\n3️⃣  Collecting Entropy Sources...");
    let mut collector = entropy::EntropyCollector::new();
    let entropy_data = collector.collect_entropy();
    
    println!("   ✓ Crypto Random: {} bytes", entropy_data.crypto_random.len());
    if let Some(cpu) = &entropy_data.cpu_usage {
        println!("   ✓ CPU Usage: {} cores", cpu.len());
    }
    if let Some(mem) = &entropy_data.memory_state {
        println!("   ✓ Memory: {:.2} GB total", mem.total_memory as f64 / 1_000_000_000.0);
    }
    println!("   ✓ Timing: {} ns", entropy_data.timing.high_res_time);
    if let Some(load) = &entropy_data.load_average {
        println!("   ✓ Load Average: {:?}", load);
    }
    
    // Test 4: Generate multiple passwords to show randomness
    println!("\n4️⃣  Generating 5 Different Passwords...");
    for i in 1..=5 {
        let password = generator.generate(&options).unwrap();
        println!("   {}. {}", i, password);
    }
    
    println!("\n{}", "=".repeat(60));
    println!("✅ All systems operational! Ready to generate secure passwords.");
    println!("\n💡 Run 'npm run tauri dev' to launch the GUI!");
}
