# tit-patterns

Secret detection patterns for TIT.

## Overview

Provides pattern matching for detecting and redacting secrets, API keys, tokens, and other sensitive data before sending to AI agents.

## Built-in Patterns

- AWS Access Key ID
- AWS Secret Access Key
- GitHub Personal Access Token
- Generic API Keys
- Private Keys (RSA, EC, DSA, OpenSSH)
- JWT Tokens

## Severity Levels

```rust
use tit_patterns::Severity;

Severity::Low       // May be false positive
Severity::Medium    // Possible secret
Severity::High      // Likely a real secret
Severity::Critical  // Definitely a secret
```

## Usage

### Scanning

```rust
use tit_patterns::SecretScanner;

let scanner = SecretScanner::new();
let content = "token: ghp_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx";

let secrets = scanner.scan(content);
for secret in secrets {
    println!(
        "Found {} (severity: {:?}) at offset {}",
        secret.pattern_name,
        secret.severity,
        secret.offset
    );
}
```

### Redaction

```rust
use tit_patterns::SecretScanner;

let scanner = SecretScanner::new();
let content = "my_key = AKIAIOSFODNN7EXAMPLE";

let redacted = scanner.redact(content);
// Result: "my_key = [REDACTED:aws_access_key]"
```

### Custom Patterns

```rust
use tit_patterns::{SecretScanner, SecretPattern, Severity};
use regex::Regex;

let mut scanner = SecretScanner::new();
scanner.add_pattern(SecretPattern {
    name: "my_service_key".to_string(),
    description: "My Service API Key".to_string(),
    pattern: Regex::new(r"myservice_[a-zA-Z0-9]{32}").unwrap(),
    severity: Severity::High,
});
```

## Security

This crate runs BEFORE any content is sent to AI agents. If secrets are detected:
1. Content is blocked from being sent
2. User is alerted to the presence of secrets
3. Location and type of secret is reported

## License

MIT OR Apache-2.0
