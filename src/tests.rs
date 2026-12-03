use chrono::{TimeZone, Utc};

use crate::{
    Breadcrumb, Document, Error, Organization, Product, Robots, TwitterCard, score_document,
    score_html,
};

fn time() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 1, 15, 4, 5).unwrap()
}

fn titled(title: &str) -> Document {
    Document::new(title).unwrap()
}

#[test]
fn renders_meta_and_json_ld() {
    let mut document = titled("A practical guide to workshops & tools");
    document
        .set_description("A description that is long enough to sit inside the preferred range for search results and still stay readable.")
        .unwrap()
        .set_canonical("https://example.com/guide")
        .unwrap()
        .set_image("https://example.com/guide.jpg")
        .unwrap()
        .set_site_name("Example")
        .unwrap()
        .set_locale("en_US")
        .unwrap()
        .set_author("Ada")
        .unwrap()
        .set_dates(time(), Some(time()))
        .set_keywords(vec!["workshops".to_owned()])
        .unwrap()
        .set_robots(Robots {
            index: false,
            follow: false,
            archive: false,
        })
        .set_twitter_card(TwitterCard::Summary);
    let html = document.meta_html();
    assert!(html.contains("<title>A practical guide to workshops &amp; tools</title>"));
    assert!(html.contains("name=\"description\""));
    assert!(html.contains("rel=\"canonical\""));
    assert!(html.contains("noindex, nofollow, noarchive"));
    assert!(html.contains("og:type\" content=\"article\""));
    assert!(html.contains("twitter:card\" content=\"summary\""));
    assert!(html.contains("name=\"keywords\""));
    assert!(html.contains("name=\"author\""));
    assert_eq!(document.title(), "A practical guide to workshops & tools");
    assert_eq!(document.canonical(), Some("https://example.com/guide"));
    let article = document.article_json_ld().unwrap();
    assert!(article.contains("\"@type\":\"Article\""));
    assert!(article.contains("dateModified"));
    assert!(article.contains("2026-03-01T15:04:05Z"));
    let page = document.webpage_json_ld();
    assert!(page.contains("WebPage"));
    let mut organization = Organization::new("Example").unwrap();
    organization
        .set_url("https://example.com")
        .unwrap()
        .set_logo("http://example.com/logo.png")
        .unwrap();
    assert!(
        document
            .organization_json_ld(&organization)
            .unwrap()
            .contains("Organization")
    );
    let mut product = Product::new("Bench").unwrap();
    product
        .set_description("Oak")
        .unwrap()
        .set_url("https://example.com/bench")
        .unwrap()
        .set_image("https://example.com/bench.jpg")
        .unwrap();
    assert!(document.product_json_ld(&product).contains("Product"));
    let crumbs = vec![Breadcrumb::new("Home", "https://example.com").unwrap()];
    assert!(
        document
            .breadcrumb_json_ld(&crumbs)
            .unwrap()
            .contains("BreadcrumbList")
    );
}

#[test]
fn minimal_document_omits_optional_tags() {
    let document = titled("Only a title that is comfortably in range");
    let html = document.meta_html();
    assert!(html.contains("index, follow"));
    assert!(html.contains("summary_large_image"));
    assert!(html.contains("og:type\" content=\"website\""));
    assert!(!html.contains("name=\"description\""));
    assert!(!html.contains("canonical"));
    let mut product = Product::new("Plain").unwrap();
    let json = document.product_json_ld(&product);
    assert!(!json.contains("\"url\""));
    product.set_description("Short").unwrap();
    assert!(document.product_json_ld(&product).contains("Short"));
    let organization = Organization::new("Bare").unwrap();
    let org = document.organization_json_ld(&organization).unwrap();
    assert!(!org.contains("\"url\""));
    assert!(!org.contains("\"logo\""));
}

#[test]
fn article_and_breadcrumb_requirements() {
    let mut document = titled("Article title within the preferred length");
    assert_eq!(document.article_json_ld(), Err(Error::Required("author")));
    document.set_author("Ada").unwrap();
    assert_eq!(
        document.article_json_ld(),
        Err(Error::Required("published"))
    );
    document.set_dates(time(), None);
    assert!(!document.article_json_ld().unwrap().contains("dateModified"));
    assert_eq!(
        document.breadcrumb_json_ld(&[]),
        Err(Error::Required("breadcrumb"))
    );
}

#[test]
fn rejects_bad_inputs_and_escapes_json() {
    assert_eq!(Document::new(" "), Err(Error::Required("title")));
    let mut document = titled("Title <with> \"quotes\" \\\r\n\u{1}");
    assert_eq!(
        document.set_description(" "),
        Err(Error::Required("description"))
    );
    assert!(matches!(
        document.set_canonical("ftp://example.com"),
        Err(Error::InvalidUrl {
            context: "canonical URL",
            ..
        })
    ));
    assert!(matches!(
        document.set_image("image"),
        Err(Error::InvalidUrl {
            context: "image URL",
            ..
        })
    ));
    assert_eq!(
        document.set_site_name(" "),
        Err(Error::Required("site name"))
    );
    assert_eq!(document.set_locale(" "), Err(Error::Required("locale")));
    assert_eq!(document.set_author(" "), Err(Error::Required("author")));
    assert_eq!(
        document.set_keywords(vec![" ".to_owned()]),
        Err(Error::Required("keyword"))
    );
    assert_eq!(Organization::new(" "), Err(Error::Required("organization")));
    let mut organization = Organization::new("Example").unwrap();
    assert!(matches!(
        organization.set_url("notaurl"),
        Err(Error::InvalidUrl { .. })
    ));
    assert!(matches!(
        organization.set_logo("ftp://example.com/logo.png"),
        Err(Error::InvalidUrl {
            context: "logo URL",
            ..
        })
    ));
    assert_eq!(Product::new(" "), Err(Error::Required("product")));
    let mut product = Product::new("Bench").unwrap();
    assert_eq!(
        product.set_description(" "),
        Err(Error::Required("product description"))
    );
    assert!(matches!(
        product.set_url("ftp://example.com"),
        Err(Error::InvalidUrl {
            context: "product URL",
            ..
        })
    ));
    assert!(matches!(
        product.set_image("image"),
        Err(Error::InvalidUrl { .. })
    ));
    assert_eq!(
        Breadcrumb::new(" ", "https://example.com"),
        Err(Error::Required("breadcrumb name"))
    );
    assert!(matches!(
        Breadcrumb::new("Home", "home"),
        Err(Error::InvalidUrl {
            context: "breadcrumb URL",
            ..
        })
    ));
    let html = document.meta_html();
    assert!(html.contains("&lt;with&gt;"));
    assert!(html.contains("&quot;"));
    let json = document.webpage_json_ld();
    assert!(json.contains("\\n"));
    assert!(json.contains("\\u0001"));
    assert!(json.contains("\\\""));
    assert!(Error::Required("title").to_string().contains("title"));
}

#[test]
fn scores_field_lengths_and_html() {
    let mut perfect = titled(&"T".repeat(40));
    perfect
        .set_description(&"D".repeat(140))
        .unwrap()
        .set_canonical("https://example.com")
        .unwrap()
        .set_image("https://example.com/a.jpg")
        .unwrap();
    let full = score_document(&perfect);
    assert_eq!(full.value, 100);
    assert!(full.notes.is_empty());

    let short = score_document(&titled("Short title here"));
    assert!(short.notes.iter().any(|note| note.contains("title")));
    assert!(short.value < 100);

    let long = score_document(&titled(&"T".repeat(65)));
    assert!(long.value >= 15);
    let tiny = score_document(&titled("Tiny"));
    assert!(tiny.value < long.value);

    let mut described = titled(&"T".repeat(40));
    described.set_description(&"D".repeat(80)).unwrap();
    assert_eq!(score_document(&described).value, 30 + 12 + 20);
    described.set_description(&"D".repeat(200)).unwrap();
    assert!(score_document(&described).value >= 30 + 12);
    described.set_description("Too short").unwrap();
    assert!(
        score_document(&described)
            .notes
            .iter()
            .any(|note| note.contains("description length"))
    );

    let html = "<h1>Guide</h1><img alt=\"Bench\" src=\"a.jpg\"><imgimage>";
    let scored = score_html(&perfect, html);
    assert_eq!(scored.value, 100);
    let missing = score_html(&perfect, "<h1>One</h1><h1>Two</h1><img src=\"a.jpg\">");
    assert!(missing.notes.iter().any(|note| note.contains("h1")));
    assert!(missing.notes.iter().any(|note| note.contains("alt")));
    let open = score_html(&perfect, "<img alt=\"ok\"");
    assert_eq!(open.value, 90);
    assert!(open.notes.iter().any(|note| note.contains("h1")));
}
