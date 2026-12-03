# Security Policy

## Reporting a vulnerability

Email security reports to **security@rumenx.com**. Please do not open a public GitHub issue for an unpublished vulnerability.

Include what you observed, how to reproduce it, and the version you used. You should receive a first reply within two business days.

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.0-beta.1 | Yes |

## What this crate does

`rumenx-seo` turns page fields and a fragment of HTML into tags, JSON-LD, and a score. It does not call an AI provider, fetch a URL, or serve HTTP.

HTML and JSON text are escaped. That does not replace checks in the application that prints the tags.

Keep dependencies current with `make audit` and the Dependabot pull requests.
