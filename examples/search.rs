use std::{env, error::Error};

use desearch::{Client, SearchRequest};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let api_key = env::var("DESEARCH_API_KEY")
        .map_err(|_| "Set DESEARCH_API_KEY before running this example.")?;
    let client = Client::new(&api_key).map_err(|error| error.to_string())?;
    let response = client
        .search(&SearchRequest {
            count: Some(10),
            summary: Some(true),
            ..SearchRequest::new("Who won the 2024 Nobel Prize in Physics?")
        })
        .await
        .map_err(|error| error.to_string())?;

    println!("{}", serde_json::to_string_pretty(&response)?);
    Ok(())
}
