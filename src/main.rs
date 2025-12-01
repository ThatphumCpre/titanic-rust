use csv::ReaderBuilder;
use serde::Deserialize; // If you're using Serde for deserialization
use std::error::Error;
use std::fs::File;

#[derive(Debug, Deserialize)]
struct Record {
    #[serde(rename = "Survived")]
    survived: u8,
    #[serde(rename = "Pclass")]
    pclass: u8,
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Sex")]
    sex: String,
    #[serde(rename = "Age")]
    age: Option<f32>, // Changed to f32 to handle missing/decimal values
    #[serde(rename = "Siblings/Spouses Aboard")]
    siblings_spouses_aboard: Option<u32>,
    #[serde(rename = "Parents/Children Aboard")]
    parents_children_aboard: Option<u32>,
    #[serde(rename = "Fare")]
    fare: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rdr = ReaderBuilder::new()
        .has_headers(true) // Set to false if your CSV doesn't have headers
        .from_path("dataset/Titanic-Dataset.csv")?;

    // Iterate over records
    for result in rdr.deserialize() {
        let record: Record = result?;
        println!("{:?}", record);
        // Process the record as needed
    }
    Ok(())
}
