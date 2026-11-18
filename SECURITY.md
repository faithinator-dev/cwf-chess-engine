# Security Policy

## Scope
CWF Engine is currently a local chess-engine project. It does not provide a hosted service, account system, or network-facing API.

## Supported versions
Before the first stable release, security fixes target the latest development version on the default branch.

## Reporting
Do not publish sensitive vulnerability details in a public issue. Use GitHub private vulnerability reporting if enabled. Otherwise contact the repository owner through a private GitHub channel. Include a concise description, affected commit/version, safe reproduction steps, and potential impact. Never include passwords, tokens, or other secrets.

## Response
Reports will be reviewed as promptly as practical. Fixes and mitigations will be documented when appropriate.

## Secure development
Keep dependencies minimal and review their licenses. Never commit credentials. Avoid unsafe Rust unless justified and reviewed. Validate external protocol input and add regression tests for confirmed vulnerabilities.
