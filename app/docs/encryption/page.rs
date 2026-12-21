use coldforge::prelude::*;

use crate::Route;
use crate::_components::ui::*;
use crate::highlight::Lang;

const TOC: &[(&str, &str)] = &[
    ("at-a-glance", "At a glance"),
    ("why-now", "Why now"),
    ("hybrid", "Why a hybrid"),
    ("proxy", "Behind a proxy"),
    ("direct", "Directly, with tls"),
    ("check", "Check it"),
    ("not-yet", "Not post-quantum yet"),
    ("sources", "Sources"),
];

/// What Coldforge encrypts or signs, with what, and whether a quantum computer changes that.
const PARTS: [(&str, &str, &str); 4] = [
    (
        "Sessions",
        "XChaCha20-Poly1305, 256-bit key from COLDFORGE_SECRET",
        "Safe. Symmetric encryption.",
    ),
    (
        "CSRF tokens",
        "HMAC-SHA256, 256-bit key from COLDFORGE_SECRET",
        "Safe. Symmetric MAC.",
    ),
    (
        "HTTPS key exchange",
        "X25519MLKEM768: ML-KEM-768 and X25519 together",
        "Safe. Hybrid post-quantum.",
    ),
    (
        "HTTPS certificate",
        "Your certificate authority's RSA or ECDSA signature",
        "Not yet. See below.",
    ),
];

const CADDY: &str = "example.com {
    reverse_proxy 127.0.0.1:8080
}";

const NGINX: &str = "server {
    listen 443 ssl;
    server_name example.com;
    ssl_certificate     /etc/ssl/example.com/fullchain.pem;
    ssl_certificate_key /etc/ssl/example.com/privkey.pem;
    ssl_protocols TLSv1.3 TLSv1.2;
    ssl_ecdh_curve X25519MLKEM768:X25519:prime256v1:secp384r1;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}";

const FEATURE: &str = r#"[dependencies]
coldforge = { version = "0.1.0", features = ["tls"] }"#;

const RUN: &str = "COLDFORGE_TLS_CERT=fullchain.pem COLDFORGE_TLS_KEY=privkey.pem ./my_app";

const CHECK: &str = "# Needs OpenSSL 3.5 or later
openssl s_client -connect coldforge.app:443 -groups X25519MLKEM768 </dev/null | grep Negotiated
Negotiated TLS1.3 group: X25519MLKEM768";

#[page(static)]
fn page() -> View {
    view! {
        <DocPage section="Going to production" title="Post-quantum HTTPS" toc={TOC}
            prev={Some((Route::DocsDeploying, "Deploying"))}
            next={Some((Route::DocsCli, "CLI"))}>
            <p class="lede">
                "Coldforge's own cryptography is symmetric, which quantum computers do not break. "
                "The one public-key step is the HTTPS handshake, and there Coldforge uses hybrid "
                "post-quantum key exchange, the same one Chrome, Firefox and Safari choose. This "
                "site is served that way."
            </p>

            <h2 id="at-a-glance">"At a glance"</h2>
            <div class="table">
                <table>
                    <thead><tr><th>"Part"</th><th>"Algorithm"</th><th>"Against a quantum computer"</th></tr></thead>
                    <tbody>
                        {PARTS.iter().map(|(part, algorithm, verdict)| view! {
                            <tr><td>{*part}</td><td>{*algorithm}</td><td>{*verdict}</td></tr>
                        }).collect::<Vec<_>>()}
                    </tbody>
                </table>
            </div>
            <p>
                "A quantum computer at best halves the strength of a symmetric key (Grover's "
                "algorithm), so a 256-bit key keeps 128 bits. What it breaks outright is RSA and "
                "elliptic curves (Shor's algorithm), the public-key cryptography in a TLS "
                "handshake. Sessions and CSRF tokens never leave the server's own key, so they "
                "need no change."
            </p>

            <h2 id="why-now">"Why now"</h2>
            <p>
                "No quantum computer can break X25519 today. The risk is "
                <strong>"harvest now, decrypt later"</strong> ": traffic recorded today can be "
                "decrypted once one exists, and passwords, cookies and form posts in it are still "
                "worth reading then. Only the key exchange protects recorded traffic, which is "
                "why browsers moved it first."
            </p>
            <p>
                "The deadlines are set. NIST's final IR 8547 (October 2026) deprecates RSA and "
                "elliptic-curve cryptography at every strength after 2030 and disallows it after "
                "2035. By autumn 2026, about 70% of browser traffic reaching Cloudflare used "
                "post-quantum key exchange, while only about 15% of the origin servers it connects "
                "to supported it. Browsers are ready; servers are behind."
            </p>

            <h2 id="hybrid">"Why a hybrid"</h2>
            <p>
                <code>"X25519MLKEM768"</code> " runs two key exchanges in one handshake: ML-KEM-768, "
                "the lattice scheme NIST standardised as FIPS 203, and the classical X25519. The "
                "session key comes from both, so it stays secret unless both are broken. The IETF "
                "published it as RFC 10024 in August 2026, and it is the only post-quantum group "
                "the TLS registry marks as recommended."
            </p>
            <p>
                "The classical half is there because post-quantum schemes are young. SIKE, still "
                "in the fourth round of NIST's competition, was broken on an ordinary laptop in "
                "2022. On 30 "
                "November 2026 Anthropic published four papers with a quantum attack on the "
                "module lattices under ML-KEM. The independent Cryptography Incident Review Group "
                "judged it far too costly to threaten ML-KEM as standardised (\"galactic\"), and "
                "recommended continuing the move to post-quantum cryptography, choosing the "
                "highest security level available, and using hybrids. That is the setup this "
                "page describes."
            </p>
            <Note>
                <strong>"Pure ML-KEM is not offered."</strong>
                " The IETF is standardising ML-KEM without X25519 over sustained objection. "
                "Browsers offer only the hybrids, and a hybrid is never weaker than either half, "
                "so Coldforge leaves pure ML-KEM out."
            </Note>

            <h2 id="proxy">"Behind a proxy"</h2>
            <p>
                "Most deployments terminate TLS at a reverse proxy and run Coldforge on plain "
                "HTTP behind it, as in " <a href={format!("{}#https", Route::DocsDeploying)}>"Deploying"</a>
                ". The proxy then does the key exchange, so it is the proxy that has to support "
                "the hybrid."
            </p>
            <ul>
                <li>
                    <strong>"Caddy"</strong> " and " <strong>"Traefik"</strong> " built with Go "
                    "1.24 or later offer " <code>"X25519MLKEM768"</code> " by default. Caddy also "
                    "sets " <code>"X-Forwarded-Proto"</code> " for you. coldforge.app runs behind "
                    "Traefik."
                </li>
                <li>
                    <strong>"nginx"</strong> " needs to be built against OpenSSL 3.5 or later, and "
                    "the group listed in " <code>"ssl_ecdh_curve"</code> "."
                </li>
            </ul>
            <Code lang={Lang::Plain} file="Caddyfile" code={CADDY} />
            <Code lang={Lang::Plain} file="nginx" code={NGINX} />

            <h2 id="direct">"Directly, with tls"</h2>
            <p>
                "Without a proxy, Coldforge serves HTTPS itself. Turn on the " <code>"tls"</code>
                " feature and point two variables at your certificate and key, in PEM files."
            </p>
            <Code lang={Lang::Toml} file="Cargo.toml" code={FEATURE} />
            <Code lang={Lang::Shell} file="Terminal" code={RUN} />
            <ul>
                <li>
                    <code>"serve()"</code> " uses rustls with aws-lc-rs. It accepts "
                    <code>"X25519MLKEM768"</code> " and " <code>"SecP256r1MLKEM768"</code>
                    ", and falls back to X25519 and the NIST curves for older clients."
                </li>
                <li>
                    "The list of groups is pinned in Coldforge rather than taken from rustls's "
                    "defaults, so a dependency update cannot quietly drop the hybrids. A test "
                    "checks that a client offering only " <code>"X25519MLKEM768"</code> " connects."
                </li>
                <li>
                    "HTTP/2 and HTTP/1.1 are offered, and cookies get " <code>"Secure"</code>
                    ", with the " <code>"__Host-"</code> " prefix on the CSRF and session cookies. An HTTP/2 connection with no request in flight for 10 seconds is closed with a GOAWAY. Setting only one of the variables, or setting them in a build without the "
                    "feature, stops the server with an error instead of falling back to plain HTTP."
                </li>
                <li>
                    "The feature builds aws-lc, so it needs a C compiler. Certificates reload "
                    "without a restart: the files are checked every 60 seconds, and on "
                    <code>"SIGHUP"</code> ". A renewal whose key and certificate do not fit is "
                    "logged and the current pair kept. Open connections keep theirs."
                </li>
            </ul>

            <h2 id="check">"Check it"</h2>
            <p>
                "Ask OpenSSL to offer only the hybrid. If the server supports it, the handshake "
                "names it; if not, the connection fails."
            </p>
            <Code lang={Lang::Shell} file="Terminal" code={CHECK} />
            <p>
                "In Chrome, the Security panel of DevTools shows the key exchange of the open page "
                "under Connection."
            </p>

            <h2 id="not-yet">"Not post-quantum yet"</h2>
            <p>
                <strong>"Certificates."</strong> " The certificate that proves a server is "
                "who it says is still signed with RSA or ECDSA, by every public certificate "
                "authority. That matters less than the key exchange: a signature is checked "
                "during the handshake, so breaking it later does not unlock recorded traffic. "
                "Browsers plan to replace these with Merkle Tree Certificates, which keep "
                "post-quantum signatures small. Chrome plans a separate root store for them in "
                "2027, and Let's Encrypt aims to issue them in 2027. Your app needs no change: "
                "the proxy, or Coldforge with " <code>"tls"</code> ", serves whatever "
                "certificate it is given."
            </p>
            <p>
                <strong>"ML-KEM-1024."</strong> " The higher security level comes as the hybrid "
                <code>"SecP384r1MLKEM1024"</code> ", which rustls does not offer yet and browsers "
                "do not send. Coldforge will add it when rustls does."
            </p>
            <p>
                "This page was last reviewed in December 2026."
            </p>

            <h2 id="sources">"Sources"</h2>
            <ul>
                <li><a href="https://www.rfc-editor.org/info/rfc10024/">"RFC 10024: Post-Quantum Traditional Hybrid Key Agreement for TLS 1.3"</a></li>
                <li><a href="https://csrc.nist.gov/pubs/ir/8547/final">"NIST IR 8547: Transition to Post-Quantum Cryptography Standards"</a></li>
                <li><a href="https://cirg.org/statements/1/">"CIRG: Initial Assessment of Anthropic's Findings on Lattice Cryptography"</a></li>
                <li><a href="https://blog.cloudflare.com/post-quantum-visibility/">"Cloudflare: Is your domain using post-quantum encryption?"</a></li>
            </ul>
        </DocPage>
    }
}
