mod db;

use db::Database;
use scraper::{Html, Selector};
use reqwest::header::USER_AGENT;
use tokio::sync::mpsc; 

struct ScrapedItem {
    title: String,
    url: String,
}

async fn page_scraper(
    url: &str, 
    client: reqwest::Client, 
    tx: mpsc::Sender<ScrapedItem>
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    println!("[FETCH] is started: {}", url);
    
    let response = client
        .get(url)
        .header(USER_AGENT, "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .send()
        .await?;

    if !response.status().is_success() {
        eprintln!("[ERROR] not accessed ({}): {}", response.status(), url);
        return Ok(());
    }

    let html_content = response.text().await?;

    let items: Vec<ScrapedItem> = {
        let document = Html::parse_document(&html_content);
        let entry_selector = Selector::parse(".titleline > a").unwrap();

        document
            .select(&entry_selector)
            .map(|element| {
                let title = element.text().collect::<Vec<_>>().join("");
                let link = element.attr("href").unwrap_or("#").to_string();
                ScrapedItem { title, url: link }
            })
            .collect()
    }; 


    for item in items {
        if let Err(_) = tx.send(item).await {
            break;
        }
    }

    println!("[SUCCESS] Finished: {}", url);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (tx, mut rx) = mpsc::channel::<ScrapedItem>(100);

    let client = reqwest::Client::builder().build()?;
    let urls = vec![
        "https://news.ycombinator.com/news?p=1".to_string(),
        "https://news.ycombinator.com/news?p=2".to_string(),
        "https://news.ycombinator.com/news?p=3".to_string(),
    ];

    let mut db = Database::new("products.db")?;
    println!("[INFO] SQLite database initialized on main thread.");

    let mut tasks = vec![];
    for url in urls {
        let current_client = client.clone();
        let current_tx = tx.clone(); 

        let handle = tokio::spawn(async move {
            if let Err(e) = page_scraper(&url, current_client, current_tx).await {
                eprintln!("[FATAL] Scraper failed: {}", e);
            }
        });
        tasks.push(handle);
    }


    drop(tx);

    let mut saved_count = 0;
    while let Some(item) = rx.recv().await {
        let dummy_price = "0.00 USD";
        if let Err(e) = db.insert_product(&item.title, dummy_price, &item.url) {
            if !e.to_string().contains("UNIQUE constraint failed") {
                eprintln!("[WARN] Data write error: {}", e);
            }
        } else {
            saved_count += 1;
        }
    }

    for task in tasks {
        task.await?;
    }

    println!("[MAIN] All parallel operations completed successfully! Total new records: {}", saved_count);
    Ok(())
}