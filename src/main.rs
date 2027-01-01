



use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Index;

use crate::csv_parser::parse_csv;

mod csv_parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let data: HashMap<String, Vec<String>> = parse_csv("/Users/notaferret/DevFolder/Projects/Rust-CSV-Parser/dummy_test_data.csv", "|")?;
    print_csv_map(&data);

    Ok(())
}


// Prints a hashmap as a row
fn print_csv_map(input_map: &HashMap<String, Vec<String>>) -> Option<()> {
    if input_map.is_empty() {
        return None;
    }

    // Custom Formatting
    let mut result: String = String::from("");
    for (key, value) in input_map {
        result.push_str(format!("{key}: [").as_str());
        
        for (index, val) in value.iter().enumerate() {
            if index == value.len() - 1 { // If index is last
                result.push_str(format!("{val}]").as_str());
                continue;
            }
            result.push_str(format!("{val}, ").as_str());
        }
        result.push('\n');
    }

    // Print the text
    for char in result.chars() {
        print!("{}", char);
    }
    print!("\n");

    return Some(());
}
