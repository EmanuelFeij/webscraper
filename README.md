# Web Scraper

A simple Rust-based web scraper that extracts product information from an e-commerce site using Selenium WebDriver (via thirtyfour).

## Features

- Scrapes product names, prices, and URLs from https://www.scrapingcourse.com/ecommerce/
- Handles pagination automatically
- Saves results to a CSV file (`products.csv`)
- Uses Firefox with geckodriver for headless browsing

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (latest stable version)
- [geckodriver](https://github.com/mozilla/geckodriver/releases) (ensure it's in your PATH and running)
- Firefox browser

## Installation

1. Clone the repository:
   ```bash
   git clone https://github.com/yourusername/web-scraper.git
   cd web-scraper
   ```

2. Install dependencies:
   ```bash
   cargo build
   ```

## Usage

1. Start geckodriver in a separate terminal:
   ```bash
   geckodriver
   ```

2. Run the scraper:
   ```bash
   cargo run
   ```

The program will:
- Launch a Firefox instance via geckodriver
- Navigate to the e-commerce site
- Scrape all products across pages
- Save the data to `products.csv`
- Close the browser

## Output

The CSV file (`products.csv`) contains columns: Name, Price, URL.

Example:
```
Name,Price,URL
Atlas Fitness Tank,$18.00,https://www.scrapingcourse.com/ecommerce/product/atlas-fitness-tank/
...
```

## Dependencies

- `thirtyfour`: For WebDriver automation
- `tokio`: Async runtime
- `anyhow`: Error handling
- `csv`: CSV writing

## License

MIT License