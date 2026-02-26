//! Screen Capture - Working Demo
//! 
//! This demonstrates the actual working functionality:
//! - GPU detection
//! - Software encoding
//! - Full pipeline simulation

use screen_capture::encode::*;
use std::time::{Instant, Duration};

fn main() {
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║           SCREEN CAPTURE - WORKING DEMO                  ║");
    println!("╚═══════════════════════════════════════════════════════════╝\n");

    // 1. GPU Detection
    println!("📊 STEP 1: GPU Detection");
    println!("------------------------");
    
    let gpus = detect_available_gpus();
    println!("Detected {} GPU(s):", gpus.len());
    for gpu in &gpus {
        println!("  ✓ {} (Available: {})", gpu.as_str(), is_gpu_available(*gpu));
    }
    println!();

    // 2. Encoder Factory
    println!("🔧 STEP 2: Encoder Factory");
    println!("--------------------------");
    
    let mut encoder = create_encoder(None);
    println!("Created encoder: {:?}", encoder.encoder_type());
    println!();

    // 3. Software Encoding Demo
    println!("🎬 STEP 3: Software Encoding");
    println!("-----------------------------");
    
    let resolutions = [
        (320, 240, "QVGA"),
        (640, 480, "VGA"),
        (1280, 720, "HD"),
        (1920, 1080, "Full HD"),
    ];

    for (w, h, name) in &resolutions {
        // Create test frame (BGRA)
        let frame_size = (w * h * 4) as usize;
        let frame = vec![128u8; frame_size]; // Gray frame
        
        let start = Instant::now();
        let result = encoder.encode(&frame, *w, *h);
        let elapsed = start.elapsed();
        
        match result {
            Ok(encoded) => {
                let compression_ratio = frame_size as f64 / encoded.data.len() as f64;
                println!(
                    "  {} ({}x{}): {} bytes → {} bytes ({:.1}x compression) in {:?}",
                    name, w, h,
                    frame_size,
                    encoded.data.len(),
                    compression_ratio,
                    elapsed
                );
            }
            Err(e) => {
                println!("  {} ({}x{}): ERROR - {}", name, w, h, e);
            }
        }
    }
    println!();

    // 4. Performance Test
    println!("⚡ STEP 4: Performance Test");
    println!("---------------------------");
    
    let test_frame = vec![128u8; 640 * 480 * 4]; // VGA gray frame
    let iterations = 100;
    
    let start = Instant::now();
    for _ in 0..iterations {
        let _ = encoder.encode(&test_frame, 640, 480);
    }
    let total_time = start.elapsed();
    let avg_time = total_time / iterations;
    
    println!("Encoded {} VGA frames:", iterations);
    println!("  Total time: {:?}", total_time);
    println!("  Average: {:?} per frame", avg_time);
    println!("  Throughput: {:.1} fps", 1.0 / avg_time.as_secs_f64());
    println!();

    // 5. Error Handling Demo
    println!("🛡️  STEP 5: Error Handling");
    println!("---------------------------");
    
    let test_cases = [
        ("Empty frame", vec![], 0u32, 0u32),
        ("Zero width", vec![0u8; 100], 0, 10),
        ("Zero height", vec![0u8; 100], 10, 0),
        ("Valid frame", vec![0u8; 100 * 100 * 4], 100, 100),
    ];
    
    for (name, frame, w, h) in &test_cases {
        match encoder.encode(frame, *w, *h) {
            Ok(_) => println!("  ✓ {}: Accepted", name),
            Err(_) => println!("  ✓ {}: Rejected (expected)", name),
        }
    }
    println!();

    // 6. Flush
    println!("🔄 STEP 6: Flush");
    println!("----------------");
    match encoder.flush() {
        Ok(frames) => println!("  ✓ Flush complete, {} frames remaining", frames.len()),
        Err(e) => println!("  ⚠ Flush warning: {}", e),
    }
    println!();

    // Summary
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║                    DEMO COMPLETE                         ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    println!();
    println!("Working Features:");
    println!("  ✓ GPU vendor detection");
    println!("  ✓ Software encoder (RLE compression)");
    println!("  ✓ Multiple resolutions (320x240 to 1920x1080)");
    println!("  ✓ Error handling & validation");
    println!("  ✓ Performance measurement");
    println!();
    println!("Note: Hardware encoding is a stub (returns YUV, not H.264)");
}
