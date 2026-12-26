use gray_matter::engine::YAML;
use gray_matter::Matter;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;

// * @see https://github.com/the-alchemists-of-arland/gray-matter-rs#basic-parsing
#[derive(Deserialize, Debug)]
struct FrontMatter {
    date: String,
    #[serde(default)]
    tags: Vec<String>,
}

fn main() {
    let weekly_articles = articles("./blog/esta_semana_en_rust");
    let mut articles = articles("./blog/articles");
    articles.extend(weekly_articles);

    // ? the comma is important in order to respect the comma separation
    // ? format: "date,path"
    let date = articles.iter().map(|article| &article.date).max().unwrap();
    println!("{date},blog/index");
    
    // ? 5 articles per page, without the 4 that the blog highlights in its home
    for page in 2..=(articles.len() - 4).div_ceil(5) {
        println!("{date},blog/pages/{page}");
    }

    for (tag, dates) in tags(&articles) {
        let date = dates.iter().max().unwrap();
        println!("{date},blog/tags/{tag}");
        // ? 10 articles per page
        // ? maybe in the future this should be change
        for page in 2..=dates.len().div_ceil(10) {
            println!("{date},blog/tags/{tag}/pages/{page}");
        }
    }
}

fn articles(path: &str) -> Vec<FrontMatter> {
    fs::read_dir(path)
        .expect("Failed to read /articles")
        .map(|path| match path {
            Ok(dir) => dir,
            Err(_) => panic!("some err!"),
        })
        .filter_map(|entry| {
            let matter: Matter<YAML> = Matter::new();
            let raw = fs::read_to_string(entry.path()).expect("{entry:?} fail");
            let result = matter.parse_with_struct::<FrontMatter>(&raw);
            if result.is_none() {
                eprintln!("invalid front matter: {:?}", entry.path());
            }
            result
        })
        .map(|result| result.data)
        .collect()
}

fn tags(articles: &[FrontMatter]) -> BTreeMap<String, Vec<&String>> {
    let mut result: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for article in articles {
        for tag in &article.tags {
            let tag = tag.to_lowercase().replace(' ', "-");
            result.entry(tag).or_default().push(&article.date);
        }
    }
    result
}
