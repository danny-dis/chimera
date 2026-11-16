fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", ghost_api::console::console_schema_json()?);
    Ok(())
}
