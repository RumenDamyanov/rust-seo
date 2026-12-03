use crate::error::Error;
use crate::meta::{require, validate_http};

/// An organization used in JSON-LD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Organization {
    /// Organization name.
    pub name: String,
    /// Absolute home page.
    pub url: Option<String>,
    /// Absolute logo URL.
    pub logo: Option<String>,
}

impl Organization {
    /// Create an organization.
    pub fn new(name: &str) -> Result<Self, Error> {
        Ok(Self {
            name: require(name, "organization")?,
            url: None,
            logo: None,
        })
    }

    /// Set the home page.
    pub fn set_url(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "organization URL")?;
        self.url = Some(url.to_owned());
        Ok(self)
    }

    /// Set the logo URL.
    pub fn set_logo(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "logo URL")?;
        self.logo = Some(url.to_owned());
        Ok(self)
    }
}

/// A product used in JSON-LD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    /// Product name.
    pub name: String,
    /// Product description.
    pub description: Option<String>,
    /// Absolute product URL.
    pub url: Option<String>,
    /// Absolute image URL.
    pub image: Option<String>,
}

impl Product {
    /// Create a product.
    pub fn new(name: &str) -> Result<Self, Error> {
        Ok(Self {
            name: require(name, "product")?,
            description: None,
            url: None,
            image: None,
        })
    }

    /// Set the description.
    pub fn set_description(&mut self, description: &str) -> Result<&mut Self, Error> {
        self.description = Some(require(description, "product description")?);
        Ok(self)
    }

    /// Set the product URL.
    pub fn set_url(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "product URL")?;
        self.url = Some(url.to_owned());
        Ok(self)
    }

    /// Set the product image.
    pub fn set_image(&mut self, url: &str) -> Result<&mut Self, Error> {
        validate_http(url, "product image")?;
        self.image = Some(url.to_owned());
        Ok(self)
    }
}

/// One step in a breadcrumb list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breadcrumb {
    /// Step name.
    pub name: String,
    /// Absolute step URL.
    pub url: String,
}

impl Breadcrumb {
    /// Create a breadcrumb step.
    pub fn new(name: &str, url: &str) -> Result<Self, Error> {
        require(name, "breadcrumb name")?;
        validate_http(url, "breadcrumb URL")?;
        Ok(Self {
            name: name.to_owned(),
            url: url.to_owned(),
        })
    }
}

pub(crate) fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(ch))),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}
