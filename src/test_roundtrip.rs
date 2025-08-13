use slpz::*;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() != 2 {
        eprintln!("Usage: {} <slp_file_path>", args[0]);
        process::exit(1);
    }
    
    let file_path = &args[1];
    
    // Read original file
    let original_data = match fs::read(file_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error reading {}: {}", file_path, e);
            process::exit(1);
        }
    };
    
    println!("Testing roundtrip for: {}", file_path);
    println!("Original size: {} bytes", original_data.len());
    
    // Compress
    let mut compressor = match Compressor::new(3) {
        Some(c) => c,
        None => {
            eprintln!("Failed to create compressor");
            process::exit(1);
        }
    };
    
    let compressed_data = match compress(&mut compressor, &original_data) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Compression failed: {}", e);
            process::exit(1);
        }
    };
    
    println!("Compressed size: {} bytes ({}% of original)", 
        compressed_data.len(), 
        (compressed_data.len() * 100) / original_data.len());
    
    // Decompress
    let mut decompressor = match Decompressor::new() {
        Some(d) => d,
        None => {
            eprintln!("Failed to create decompressor");
            process::exit(1);
        }
    };
    
    let decompressed_data = match decompress(&mut decompressor, &compressed_data) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Decompression failed: {}", e);
            process::exit(1);
        }
    };
    
    println!("Decompressed size: {} bytes", decompressed_data.len());
    
    // Verify roundtrip
    if original_data == decompressed_data {
        println!("✓ Roundtrip test PASSED - data matches exactly");
    } else {
        eprintln!("✗ Roundtrip test FAILED - data mismatch!");
        eprintln!("  Original size: {} bytes", original_data.len());
        eprintln!("  Decompressed size: {} bytes", decompressed_data.len());
        
        // Find first difference
        for (i, (a, b)) in original_data.iter().zip(decompressed_data.iter()).enumerate() {
            if a != b {
                eprintln!("  First difference at byte {}: original={:02x}, decompressed={:02x}", i, a, b);
                break;
            }
        }
        
        process::exit(1);
    }
}