use anyhow::Result;
use csv::Writer;
use thirtyfour::prelude::*;

const INITIAL_URL: &str = "https://www.scrapingcourse.com/ecommerce/";
const GECKODRIVER_URL: &str = "http://localhost:4444";
const NEXT_PAGE_TAG: &str = "a.next.page-numbers";
const OUTPUT_CSV_PATH: &str = "products.csv";

#[tokio::main]
async fn main() -> Result<()> {
    run().await
}

async fn run() -> Result<()> {
    let driver = WebDriver::new(GECKODRIVER_URL, DesiredCapabilities::firefox()).await?;

    println!("Starting scraping process...");
    let products = scrape_all_pages(&driver).await?;
    println!(
        "Scraping process completed. Total products found: {}",
        products.len()
    );
    driver.quit().await?;

    println!("Persisting products to CSV file: {}", OUTPUT_CSV_PATH);
    persist_products(OUTPUT_CSV_PATH, products)?;
    println!("Products successfully saved to {}", OUTPUT_CSV_PATH);
    Ok(())
}

async fn scrape_all_pages(driver: &WebDriver) -> Result<Vec<Product>, WebDriverError> {
    // Navigate to the initial page.
    driver.goto(INITIAL_URL).await?;

    let mut all_items: Vec<Product> = Vec::new();

    loop {
        println!("Current URL: {}", driver.current_url().await?);

        let mut items = scrape_page(&driver).await?;
        println!("Found {} items in this page", items.len());
        all_items.append(&mut items);

        // Look for the "next page" link to implicitly wait for the page to load.
        let elem_tag = driver.find(By::Css(NEXT_PAGE_TAG)).await;
        match elem_tag {
            Ok(f) => {
                f.click().await?;
            }
            Err(_) => {
                println!("No more pages to load",);
                break;
            }
        }
    }

    Ok(all_items)
}

// <li data-products="item" itemscope="" itemtype="http://schema.org/Product" class="product type-product post-1364 status-publish first outofstock product_cat-eco-friendlyclothing-collections-tanksclothing has-post-thumbnail shipping-taxable purchasable product-type-variable">
// 	<a href="https://www.scrapingcourse.com/ecommerce/product/atlas-fitness-tank/" class="woocommerce-LoopProduct-link woocommerce-loop-product__link"><img width="1274" height="1580" src="https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main.jpg" class="attachment-woocommerce_thumbnail product-image size-woocommerce_thumbnail product-image" alt="" decoding="async" fetchpriority="high" srcset="https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main.jpg 1274w, https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main-242x300.jpg 242w, https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main-826x1024.jpg 826w, https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main-768x952.jpg 768w, https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main-1239x1536.jpg 1239w, https://www.scrapingcourse.com/ecommerce/wp-content/uploads/2024/03/mt11-blue_main-416x516.jpg 416w" sizes="(max-width: 1274px) 100vw, 1274px"><h2 class="product-name woocommerce-loop-product__title">Atlas Fitness Tank</h2>
// 	<span class="price" data-testid="product-price" data-products="price"><span class="product-price woocommerce-Price-amount amount"><bdi><span class="woocommerce-Price-currencySymbol">$</span>18.00</bdi></span></span>
// </a><a href="https://www.scrapingcourse.com/ecommerce/product/atlas-fitness-tank/" data-quantity="1" class="button product_type_variable" data-product_id="1364" data-product_sku="MT11" aria-label="Select options for “Atlas Fitness Tank”" aria-describedby="This product has multiple variants. The options may be chosen on the product page" rel="nofollow">Select options</a></li>
async fn scrape_page(driver: &WebDriver) -> Result<Vec<Product>, WebDriverError> {
    let items = driver.find_all(By::Css("li[data-products='item']")).await?;
    if items.is_empty() {
        println!("No items found in this page");
        return Ok(vec![]);
    }

    let mut products = Vec::with_capacity(items.len());
    for item in &items {
        let name_elem = item.find(By::Css("h2.product-name")).await?;
        let name = name_elem.text().await?;

        let price_elem = item.find(By::Css("span[data-products='price']")).await?;
        let price = price_elem.text().await?;

        let url_elem = item.find(By::Css("a.woocommerce-LoopProduct-link")).await?;
        let url = url_elem.attr("href").await?.unwrap_or_default();

        products.push(Product::new(name, price, url));
    }
    Ok(products)
}

#[derive(Debug)]
struct Product {
    name: String,
    price: String,
    url: String,
}
impl Product {
    fn new(name: String, price: String, url: String) -> Self {
        Product {
            name: name,
            price: price,
            url: url,
        }
    }
}

fn persist_products(path: &str, products: Vec<Product>) -> Result<()> {
    let mut wtr = Writer::from_path(path)?;

    for product in products {
        wtr.write_record(&[&product.name, &product.price, &product.url])?;
    }

    wtr.flush()?;
    Ok(())
}
