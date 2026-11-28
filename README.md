
# kickass

Lightweight asynchronous HTTP Fuzzer written in Rust.

`kickass` is a command-line HTTP fuzzing tool designed to discover hidden resources, test HTTP headers, fuzz request parameters, and analyze HTTP responses.

---

## Features

- Asynchronous HTTP fuzzing powered by Tokio
- Multi-threaded request execution
- Multiple wordlist support
- Custom HTTP methods
- Custom HTTP headers
- Header name fuzzing
- Header value fuzzing
- Cookie fuzzing
- POST body fuzzing
- URL keyword replacement
- HTTP and HTTPS support
- HTTP/2 support
- HTTP proxy support
- SOCKS proxy support
- Custom request timeout
- Request rate limiting
- Request delay
- Redirect control
- Response matching and filtering
- Status code matching and filtering
- Response size matching and filtering
- Word count matching and filtering
- Line count matching and filtering
- Regular expression matching and filtering
- Response time matching and filtering
- JSON output
- Verbose and silent modes
- Custom TLS certificate and private key
- Optional TLS certificate verification bypass

---

## Installation

### Requirements

- Rust
- Cargo

### Build from source

Clone the repository:

    git clone https://github.com/G01d3nW01f/kickass.git

Enter the project directory:

    cd kickass

Build the release version:

    cargo build --release

The compiled binary will be available at:

    target/release/kickass

---

## Usage

    kickass [OPTIONS]

### Basic fuzzing

    kickass -u https://example.com/FUZZ -w wordlist.txt

### Multiple wordlists

    kickass -u https://example.com/FUZZ -w wordlist1.txt -w wordlist2.txt

### Custom HTTP method

    kickass -u https://example.com/FUZZ -w wordlist.txt -X POST

### Custom headers

    kickass -u https://example.com/FUZZ -w wordlist.txt -H "X-Test: FUZZ"

### Header name fuzzing

    kickass -u https://example.com/FUZZ -w headers.txt -H "FUZZ: value"

### Header name and value fuzzing

    kickass -u https://example.com/FUZZ -w wordlist.txt -H "FUZZ: FUZZ"

### Cookie fuzzing

    kickass -u https://example.com/FUZZ -w wordlist.txt -b "session=FUZZ"

### POST body fuzzing

    kickass -u https://example.com/FUZZ -w wordlist.txt -X POST -d '{"id":"FUZZ"}'

### Using a proxy

    kickass -u https://example.com/FUZZ -w wordlist.txt -x http://127.0.0.1:8080

### HTTP/2

    kickass -u https://example.com/FUZZ -w wordlist.txt --http2

### Follow redirects

    kickass -u https://example.com/FUZZ -w wordlist.txt -r

### Ignore TLS certificate errors

    kickass -u https://example.com/FUZZ -w wordlist.txt -k

**Warning:** The `-k` option disables TLS certificate verification. Use it only in controlled testing environments.

### Limit request rate

    kickass -u https://example.com/FUZZ -w wordlist.txt --rate 50

### Set thread count

    kickass -u https://example.com/FUZZ -w wordlist.txt -t 100

### Set request timeout

    kickass -u https://example.com/FUZZ -w wordlist.txt --timeout 15

---

## Matching and Filtering

`kickass` supports response matching and filtering.

| Option | Description |
|---|---|
| `--match-code` | Match HTTP status codes |
| `--filter-code` | Filter HTTP status codes |
| `--match-size` | Match response sizes |
| `--filter-size` | Filter response sizes |
| `--match-words` | Match response word counts |
| `--filter-words` | Filter response word counts |
| `--match-lines` | Match response line counts |
| `--filter-lines` | Filter response line counts |
| `--match-regex` | Match response body using regular expressions |
| `--filter-regex` | Filter response body using regular expressions |
| `--match-time` | Match response time |
| `--filter-time` | Filter response time |
| `--mmode` | Match condition mode (`and` / `or`) |
| `--fmode` | Filter condition mode (`and` / `or`) |

### Examples

Match HTTP status code 200:

    kickass -u https://example.com/FUZZ -w wordlist.txt --match-code 200

Filter HTTP status code 404:

    kickass -u https://example.com/FUZZ -w wordlist.txt --filter-code 404

Match multiple status codes:

    kickass -u https://example.com/FUZZ -w wordlist.txt --match-code 200,301,302

---

## Output

### JSON output

    kickass -u https://example.com/FUZZ -w wordlist.txt --json

### Save results

    kickass -u https://example.com/FUZZ -w wordlist.txt -o results.json

### Verbose mode

    kickass -u https://example.com/FUZZ -w wordlist.txt -v

### Silent mode

    kickass -u https://example.com/FUZZ -w wordlist.txt -s

### Color output

    kickass -u https://example.com/FUZZ -w wordlist.txt -c

---

## Command-line Options

| Option | Description |
|---|---|
| `-u, --url` | Target URL |
| `-w, --wordlist` | Wordlist file |
| `-H, --header` | Custom HTTP header |
| `-X, --method` | HTTP method |
| `-b, --cookie` | Cookie header |
| `-d, --data` | HTTP request body |
| `-x, --proxy` | Proxy URL |
| `--http2` | Enable HTTP/2 prior knowledge |
| `--ignore-body` | Ignore response body |
| `-r, --follow-redirects` | Follow HTTP redirects |
| `--raw` | Raw request mode |
| `--timeout` | Request timeout |
| `--rate` | Maximum request rate |
| `-t, --threads` | Number of concurrent threads |
| `-p, --delay` | Delay between requests |
| `--match-code` | Match HTTP status codes |
| `--filter-code` | Filter HTTP status codes |
| `--match-size` | Match response sizes |
| `--filter-size` | Filter response sizes |
| `--match-words` | Match response word counts |
| `--filter-words` | Filter response word counts |
| `--match-lines` | Match response line counts |
| `--filter-lines` | Filter response line counts |
| `--match-regex` | Match response body regex |
| `--filter-regex` | Filter response body regex |
| `--match-time` | Match response time |
| `--filter-time` | Filter response time |
| `--mmode` | Matcher mode |
| `--fmode` | Filter mode |
| `-e, --extensions` | File extensions |
| `--encoders` | Input encoders |
| `--ignore-comments` | Ignore wordlist comments |
| `--input-num` | Number of generated inputs |
| `--input-cmd` | Input command |
| `--input-shell` | Input shell |
| `--output-format` | Output format |
| `-o, --output` | Output file |
| `-v, --verbose` | Verbose output |
| `-s, --silent` | Silent mode |
| `-c, --color` | Enable colored output |
| `--json` | JSON output |
| `--maxtime` | Maximum fuzzing duration |
| `--max-results` | Maximum number of matches |
| `--recursion` | Enable recursion |
| `--recursion-depth` | Maximum recursion depth |
| `--recursion-strategy` | Recursion strategy |
| `--sni` | TLS Server Name Indication |
| `--client-cert` | Client certificate |
| `--client-key` | Client private key |
| `--config` | Configuration file |
| `-k, --insecure` | Disable TLS certificate verification |
| `--version` | Show version |
| `-h, --help` | Show help |

---

## Security

`kickass` is intended for authorized security testing, penetration testing, and development environments.

- Only test systems you own or have explicit permission to assess.
- Use TLS certificate verification by default.
- Use `-k` only when testing environments require invalid or self-signed certificates.
- Be aware that disabling certificate verification makes connections vulnerable to man-in-the-middle attacks.
- Avoid excessive request rates against production systems.

---

## Development Status

`kickass` is under active development.

Some command-line options may not yet be fully implemented or may have limitations.

Features and compatibility are subject to change.

---

## Disclaimer

This tool is provided for educational purposes and authorized security testing only.

The author is not responsible for any misuse or damage caused by this software.

Use responsibly.
