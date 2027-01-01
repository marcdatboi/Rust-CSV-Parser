



use std::collections::HashMap;
use std::fs;
use std::io;


// --- Helper Functions ---
fn is_valid_csv_path(file_path: &str, delimiter: &str) -> Result<(), io::Error> {
    // Verify the file path ends with .csv extension
    let path_lower = file_path.to_lowercase();
    if !path_lower.ends_with(".csv") {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "read_csv() >> File path does not lead to a .csv file"));
    }

    // Read the file contents
    let contents: String = fs::read_to_string(file_path)?;

    // Check if the CSV file is empty
    if contents.trim().is_empty() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "read_csv() >> CSV file is empty"));
    }

    // Read the first line and verify the delimiter matches the CSV file
    let first_line = contents.lines().next().ok_or_else(|| {
        // This line only runs if .ok_or_else() returns None or more simply, something bad happened
        io::Error::new(io::ErrorKind::InvalidInput, "read_csv() >> CSV file has no lines")
    })?;

    if !first_line.contains(delimiter) { // Checking whether the first line (column headers) contains ther delimeter
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("read_csv() >> Delimiter '{}' does not match any delimiter in the CSV file", delimiter),
        ));
    }

    Ok(())
}


// Reads, vaidates, and returns the contents of a CSV file with each column being a key and all of its columns as vector of values
pub fn parse_csv(file_path: &str, delimiter: &str) -> Result<HashMap<String, Vec<String>>, io::Error> {
    is_valid_csv_path(file_path, delimiter)?;

    let contents = fs::read_to_string(file_path)?;
    let mut lines = contents.lines();


    // --- Parsing the File's Contents ---

    // Parse the first line (header row) to get column titles
    let header_line = lines.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "read_csv() >> CSV file has no header row")
    })?;

    let column_titles: Vec<String> = header_line
        .split(delimiter)
        .map(|h| h.trim().to_string())
        .collect();

    // Insert column titles into hashmap as an empty K, V pair
    let mut columns_with_values: HashMap<String, Vec<String>> = HashMap::new();
    for title in &column_titles {
        columns_with_values.insert(title.clone(), Vec::new());
    }

    // Iterate through the remaining rows and sort each value into the correct key
    for line in lines {
        let fields: Vec<&str> = line.split(delimiter).collect();
        for (i, value) in fields.iter().enumerate() {
            if let Some(key) = column_titles.get(i) {
                columns_with_values
                    .entry(key.clone())
                    .or_insert_with(Vec::new)
                    .push(value.trim().to_string());
            }
        }
    }

    return Ok(columns_with_values);
}

