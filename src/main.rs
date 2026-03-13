use serde::Deserialize;
use std::io::{stdin};

#[derive(Deserialize)]
struct SearchResponse {
    results: Vec<SearchResult>,
}

#[derive(Deserialize)]
struct SearchResult {
    title: String,
    uri: String,
}
fn main() {
    let mut searchquery = String::new();

    println!("Enter the search query: ");
    stdin()
        .read_line(&mut searchquery)
        .expect("Did not enter a search query");

    let query = searchquery.trim();
    
    let url = format!("https://api.discogs.com/database/search?q={query}&type=master");

    println!("Releases Found\n");

    let client = reqwest::blocking::Client::builder()
        .user_agent("RustDiscogs/0.1 +https://hackclub.com")
        .build()
        .unwrap();

    let searchresults: SearchResponse = client
        .get(&url)
        .send()
        .expect("Request failed")
        .json()
        .expect("Failed to parse");

    let releaseurl = format!("https://discogs.com{}", searchresults.results[0].uri);
    
    println!("{} ({})", searchresults.results[0].title, releaseurl);
}