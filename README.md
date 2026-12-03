# rumenx-seo

[![CI](https://github.com/RumenDamyanov/rust-seo/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-seo/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-seo/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-seo/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-seo/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-seo/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-seo/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-seo)
[![crates.io](https://img.shields.io/crates/v/rumenx-seo.svg)](https://crates.io/crates/rumenx-seo)
[![docs.rs](https://docs.rs/rumenx-seo/badge.svg)](https://docs.rs/rumenx-seo)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

`rumenx-seo` builds meta tags, Open Graph tags, Twitter cards, and JSON-LD from values you already have. It also scores those fields, and it can check a fragment of HTML for one `h1` and image `alt` text. It does not call an AI provider, fetch a page, or depend on a web framework.

This is a beta. The deterministic half is here. The plan for the rest is below and in the [project wiki](https://github.com/RumenDamyanov/rust-seo/wiki). The crate targets Rust 1.85.

## SEO family

These packages analyze and generate SEO output. Their call shapes differ, and this README says where.

- [php-seo](https://github.com/RumenDamyanov/php-seo) — PHP 8.3+, with AI providers and Laravel and Symfony adapters
- [npm-seo](https://github.com/RumenDamyanov/npm-seo) — TypeScript, with AI providers and Node.js adapters
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — this crate

## Rust crates

These crates build documents. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — vCard 3.0 and 4.0
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

## What this beta does

- Title, description, canonical link, robots, keywords, and author meta tags
- Open Graph and Twitter card tags from the same fields
- JSON-LD for WebPage, Article, Organization, Product, and BreadcrumbList
- A score from 0 through 100 for title length, description length, canonical URL, image, one `h1`, and image `alt` text

`Some` lengths are preferred: a title of 30 to 60 characters and a description of 120 to 160 characters receive full points. The score does not call a model.

## Later betas

These stay out until they can be tested against the PHP and TypeScript packages:

- AI title, description, and alt text through provider clients
- HTML analysis beyond one heading and image alternatives
- Caching and rate limits
- Framework adapters
- A bridge that fills Laravel Rust `with_head` from a `Document`

Laravel Rust already renders page titles with `with_head`. This crate does not replace that. A later beta can map a `Document` onto those head tags. The application would still own the framework dependency.

## Install

```toml
[dependencies]
rumenx-seo = "0.1.0-beta.1"
```

`cargo add` skips prereleases, so pin the beta.

## Meta tags

```rust
use rumenx_seo::Document;

let mut document = Document::new("Workshop notes").unwrap();
document
    .set_description("How the bench was leveled, with measurements and photographs from the first week.")
    .unwrap()
    .set_canonical("https://example.com/notes")
    .unwrap()
    .set_image("https://example.com/notes.jpg")
    .unwrap();

let html = document.meta_html();
let webpage = document.webpage_json_ld();
let score = rumenx_seo::score_document(&document);
```

Put `html` in the document head. Put `webpage` in a `<script type="application/ld+json">` element.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
