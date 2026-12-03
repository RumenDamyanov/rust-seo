use url::Url;

use crate::error::Error;
use crate::schema::{Breadcrumb, Organization, Product, json_string};

/// Robots directives written into a meta tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Robots {
    /// Whether crawlers may index the page.
    pub index: bool,
    /// Whether crawlers may follow links.
    pub follow: bool,
    /// Whether crawlers may archive the page.
    pub archive: bool,
}

impl Default for Robots {
    fn default() -> Self {
        Self {
            index: true,
            follow: true,
            archive: true,
        }
    }
}

impl Robots {
    fn as_str(self) -> String {
        let mut parts = Vec::new();
        parts.push(if self.index { "index" } else { "noindex" });
        parts.push(if self.follow { "follow" } else { "nofollow" });
        if !self.archive {
            parts.push("noarchive");
        }
        parts.join(", ")
    }
}

/// Twitter card style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TwitterCard {
    /// `summary`.
    Summary,
    /// `summary_large_image`.
    SummaryLargeImage,
}

impl TwitterCard {
    fn as_str(self) -> &'static str {
        match self {
            Self::Summary => "summary",
            Self::SummaryLargeImage => "summary_large_image",
        }
    }
}

/// The values needed to render meta tags for one page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    title: String,
    description: Option<String>,
    canonical: Option<String>,
    image: Option<String>,
    site_name: Option<String>,
    locale: Option<String>,
    author: Option<String>,
    published: Option<chrono::DateTime<chrono::Utc>>,
    modified: Option<chrono::DateTime<chrono::Utc>>,
    keywords: Vec<String>,
    robots: Robots,
    twitter: TwitterCard,
}

impl Document {
    /// Start a document with a title.
    ///
    /// # Examples
    ///
    /// ```
    /// use rumenx_seo::Document;
    ///
    /// let document = Document::new("Launch").unwrap();
    /// assert!(document.meta_html().contains("<title>Launch</title>"));
    /// ```
    pub fn new(title: &str) -> Result<Self, Error> {
        Ok(Self {
            title: require(title, "title")?,
            description: None,
            canonical: None,
            image: None,
            site_name: None,
            locale: None,
            author: None,
            published: None,
            modified: None,
            keywords: Vec::new(),
            robots: Robots::default(),
            twitter: TwitterCard::SummaryLargeImage,
        })
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// The canonical URL, when set.
    pub fn canonical(&self) -> Option<&str> {
        self.canonical.as_deref()
    }

    /// The image URL, when set.
    pub fn image(&self) -> Option<&str> {
        self.image.as_deref()
    }

    /// Set the description.
    pub fn set_description(&mut self, description: &str) -> Result<&mut Self, Error> {
        self.description = Some(require(description, "description")?);
        Ok(self)
    }

    /// Set the canonical URL.
    pub fn set_canonical(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "canonical URL")?;
        self.canonical = Some(url.to_owned());
        Ok(self)
    }

    /// Set the social image URL.
    pub fn set_image(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "image URL")?;
        self.image = Some(url.to_owned());
        Ok(self)
    }

    /// Set the site name.
    pub fn set_site_name(&mut self, name: &str) -> Result<&mut Self, Error> {
        self.site_name = Some(require(name, "site name")?);
        Ok(self)
    }

    /// Set the Open Graph locale, such as `en_US`.
    pub fn set_locale(&mut self, locale: &str) -> Result<&mut Self, Error> {
        self.locale = Some(require(locale, "locale")?);
        Ok(self)
    }

    /// Set the author name.
    pub fn set_author(&mut self, author: &str) -> Result<&mut Self, Error> {
        self.author = Some(require(author, "author")?);
        Ok(self)
    }

    /// Set the publication and modification times.
    pub fn set_dates(
        &mut self,
        published: chrono::DateTime<chrono::Utc>,
        modified: Option<chrono::DateTime<chrono::Utc>>,
    ) -> &mut Self {
        self.published = Some(published);
        self.modified = modified;
        self
    }

    /// Replace the keyword list. Blank keywords are rejected.
    pub fn set_keywords(&mut self, keywords: Vec<String>) -> Result<&mut Self, Error> {
        for keyword in &keywords {
            require(keyword, "keyword")?;
        }
        self.keywords = keywords;
        Ok(self)
    }

    /// Set the robots directives.
    pub fn set_robots(&mut self, robots: Robots) -> &mut Self {
        self.robots = robots;
        self
    }

    /// Set the Twitter card style.
    pub fn set_twitter_card(&mut self, card: TwitterCard) -> &mut Self {
        self.twitter = card;
        self
    }

    /// Render the title and meta tags.
    pub fn meta_html(&self) -> String {
        let mut out = format!("<title>{}</title>\n", escape_html(&self.title));
        meta(&mut out, "description", self.description.as_deref());
        if let Some(url) = &self.canonical {
            out.push_str("<link rel=\"canonical\" href=\"");
            out.push_str(&escape_html(url));
            out.push_str("\">\n");
        }
        out.push_str("<meta name=\"robots\" content=\"");
        out.push_str(&self.robots.as_str());
        out.push_str("\">\n");
        if !self.keywords.is_empty() {
            meta(&mut out, "keywords", Some(&self.keywords.join(", ")));
        }
        property(&mut out, "og:title", Some(&self.title));
        property(&mut out, "og:description", self.description.as_deref());
        property(&mut out, "og:url", self.canonical.as_deref());
        property(&mut out, "og:image", self.image.as_deref());
        property(&mut out, "og:site_name", self.site_name.as_deref());
        property(&mut out, "og:locale", self.locale.as_deref());
        property(
            &mut out,
            "og:type",
            Some(if self.published.is_some() {
                "article"
            } else {
                "website"
            }),
        );
        name_meta(&mut out, "twitter:card", Some(self.twitter.as_str()));
        name_meta(&mut out, "twitter:title", Some(&self.title));
        name_meta(&mut out, "twitter:description", self.description.as_deref());
        name_meta(&mut out, "twitter:image", self.image.as_deref());
        if let Some(author) = &self.author {
            name_meta(&mut out, "author", Some(author));
        }
        out
    }

    /// Render a WebPage JSON-LD object.
    pub fn webpage_json_ld(&self) -> String {
        self.typed_json_ld("WebPage")
    }

    /// Render an Article JSON-LD object.
    ///
    /// An article needs an author and a publication time.
    pub fn article_json_ld(&self) -> Result<String, Error> {
        let author = self.author.as_deref().ok_or(Error::Required("author"))?;
        let published = self.published.ok_or(Error::Required("published"))?;
        let mut fields = base_fields(self, "Article");
        fields.push(("headline", json_string(&self.title)));
        fields.push((
            "author",
            format!("{{\"@type\":\"Person\",\"name\":{}}}", json_string(author)),
        ));
        fields.push(("datePublished", json_string(&rfc3339(published))));
        if let Some(modified) = self.modified {
            fields.push(("dateModified", json_string(&rfc3339(modified))));
        }
        Ok(object(&fields))
    }

    /// Render an Organization JSON-LD object.
    pub fn organization_json_ld(&self, organization: &Organization) -> Result<String, Error> {
        let mut fields = vec![
            ("@context", json_string("https://schema.org")),
            ("@type", json_string("Organization")),
            ("name", json_string(&organization.name)),
        ];
        if let Some(url) = &organization.url {
            fields.push(("url", json_string(url)));
        }
        if let Some(logo) = &organization.logo {
            fields.push(("logo", json_string(logo)));
        }
        let _ = self;
        Ok(object(&fields))
    }

    /// Render a Product JSON-LD object.
    pub fn product_json_ld(&self, product: &Product) -> String {
        let mut fields = vec![
            ("@context", json_string("https://schema.org")),
            ("@type", json_string("Product")),
            ("name", json_string(&product.name)),
        ];
        if let Some(description) = &product.description {
            fields.push(("description", json_string(description)));
        }
        if let Some(url) = product.url.as_ref().or(self.canonical.as_ref()) {
            fields.push(("url", json_string(url)));
        }
        if let Some(image) = product.image.as_ref().or(self.image.as_ref()) {
            fields.push(("image", json_string(image)));
        }
        object(&fields)
    }

    /// Render a BreadcrumbList JSON-LD object.
    pub fn breadcrumb_json_ld(&self, crumbs: &[Breadcrumb]) -> Result<String, Error> {
        if crumbs.is_empty() {
            return Err(Error::Required("breadcrumb"));
        }
        let mut items = Vec::new();
        for (index, crumb) in crumbs.iter().enumerate() {
            items.push(format!(
                "{{\"@type\":\"ListItem\",\"position\":{},\"name\":{},\"item\":{}}}",
                index + 1,
                json_string(&crumb.name),
                json_string(&crumb.url)
            ));
        }
        let _ = self;
        Ok(format!(
            "{{\"@context\":{},\"@type\":{},\"itemListElement\":[{}]}}\n",
            json_string("https://schema.org"),
            json_string("BreadcrumbList"),
            items.join(",")
        ))
    }

    fn typed_json_ld(&self, kind: &str) -> String {
        object(&base_fields(self, kind))
    }
}

fn base_fields(document: &Document, kind: &str) -> Vec<(&'static str, String)> {
    let mut fields = vec![
        ("@context", json_string("https://schema.org")),
        ("@type", json_string(kind)),
        ("name", json_string(&document.title)),
    ];
    if let Some(description) = &document.description {
        fields.push(("description", json_string(description)));
    }
    if let Some(url) = &document.canonical {
        fields.push(("url", json_string(url)));
    }
    if let Some(image) = &document.image {
        fields.push(("image", json_string(image)));
    }
    fields
}

fn object(fields: &[(&str, String)]) -> String {
    let body = fields
        .iter()
        .map(|(key, value)| format!("{}:{value}", json_string(key)))
        .collect::<Vec<_>>()
        .join(",");
    format!("{{{body}}}\n")
}

fn meta(out: &mut String, name: &str, value: Option<&str>) {
    name_meta(out, name, value);
}

fn name_meta(out: &mut String, name: &str, value: Option<&str>) {
    let Some(value) = value else {
        return;
    };
    out.push_str("<meta name=\"");
    out.push_str(name);
    out.push_str("\" content=\"");
    out.push_str(&escape_html(value));
    out.push_str("\">\n");
}

fn property(out: &mut String, name: &str, value: Option<&str>) {
    let Some(value) = value else {
        return;
    };
    out.push_str("<meta property=\"");
    out.push_str(name);
    out.push_str("\" content=\"");
    out.push_str(&escape_html(value));
    out.push_str("\">\n");
}

pub(crate) fn escape_html(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn rfc3339(value: chrono::DateTime<chrono::Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

pub(crate) fn require(value: &str, context: &'static str) -> Result<String, Error> {
    if value.trim().is_empty() {
        Err(Error::Required(context))
    } else {
        Ok(value.to_owned())
    }
}

pub(crate) fn validate_http(value: &str, context: &'static str) -> Result<(), Error> {
    let url = Url::parse(value).map_err(|_| Error::InvalidUrl {
        context,
        value: value.to_owned(),
    })?;
    if url.scheme() == "http" || url.scheme() == "https" {
        Ok(())
    } else {
        Err(Error::InvalidUrl {
            context,
            value: value.to_owned(),
        })
    }
}
