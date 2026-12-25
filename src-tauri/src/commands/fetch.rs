//! Downloads for the web clipper. The address and everything that answers it are
//! untrusted: only public hosts, bounded in time, size and redirects.

use std::{
    net::{IpAddr, Ipv4Addr, ToSocketAddrs},
    time::Duration,
};

use reqwest::{Client, Url, header, redirect};

const MOST_REDIRECTS: usize = 5;
const PAGE_LIMIT: usize = 5 << 20;
const WAIT: Duration = Duration::from_secs(20);

pub struct Page {
    /// Where the page was found, after any redirects.
    pub address: String,
    pub html: String,
}

struct Rules {
    allowed: fn(IpAddr) -> bool,
    limit: usize,
    wait: Duration,
    /// Every step must be `https`: the address is a secret.
    encrypted: bool,
}

pub async fn page(address: &str) -> Result<Page, String> {
    let rules = Rules {
        allowed: public,
        limit: PAGE_LIMIT,
        wait: WAIT,
        encrypted: false,
    };
    read_page(address, &rules).await
}

/// A picture or other file of at most `limit` bytes.
pub async fn file(address: &str, limit: usize) -> Result<Vec<u8>, String> {
    let rules = Rules {
        allowed: public,
        limit,
        wait: WAIT,
        encrypted: false,
    };
    Ok(get(address, &rules).await?.body)
}

/// A file behind a private address, which is never sent unencrypted, also not
/// after a redirect.
pub async fn private_file(address: &str, limit: usize) -> Result<Vec<u8>, String> {
    let rules = Rules {
        allowed: public,
        limit,
        wait: WAIT,
        encrypted: true,
    };
    Ok(get(address, &rules).await?.body)
}

async fn read_page(address: &str, rules: &Rules) -> Result<Page, String> {
    let answer = get(address, rules).await?;
    let kind = answer.kind.to_ascii_lowercase();
    let essence = kind.split(';').next().unwrap_or_default().trim();
    if !matches!(essence, "text/html" | "application/xhtml+xml") {
        return Err("This address is not a web page.".into());
    }
    Ok(Page {
        html: decode(&answer.body, &kind),
        address: answer.address,
    })
}

struct Answer {
    address: String,
    kind: String,
    body: Vec<u8>,
}

async fn get(address: &str, rules: &Rules) -> Result<Answer, String> {
    let mut url = Url::parse(address.trim()).map_err(|_| "This is not a web address.")?;
    for _ in 0..=MOST_REDIRECTS {
        if rules.encrypted && url.scheme() != "https" {
            return Err("The site sent the private address on unencrypted.".into());
        }
        let mut response = client(&url, rules)
            .await?
            .get(url.clone())
            .header(header::ACCEPT, "text/html,application/xhtml+xml,image/*")
            .send()
            .await
            .map_err(failed)?;
        let text = |name| {
            let value = response.headers().get(name)?;
            Some(value.to_str().ok()?.to_owned())
        };
        if response.status().is_redirection() {
            let to = text(header::LOCATION).ok_or("The site sent a redirect to nowhere.")?;
            url = url
                .join(&to)
                .map_err(|_| "The site sent a redirect to nowhere.")?;
            continue;
        }
        if !response.status().is_success() {
            return Err(format!("The site answered {}.", response.status()));
        }
        let kind = text(header::CONTENT_TYPE).unwrap_or_default();
        let too_big = || format!("The answer is larger than {} MB.", rules.limit >> 20);
        let mut body = Vec::new();
        // Read piece by piece: the announced length may be missing or untrue.
        while let Some(piece) = response.chunk().await.map_err(failed)? {
            if body.len() + piece.len() > rules.limit {
                return Err(too_big());
            }
            body.extend_from_slice(&piece);
        }
        return Ok(Answer {
            address: url.into(),
            kind,
            body,
        });
    }
    Err("The site redirects too many times.".into())
}

/// A client for one request, tied to the addresses that were checked, so that a
/// name cannot point somewhere else by the time of the connection.
async fn client(url: &Url, rules: &Rules) -> Result<Client, String> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only http and https addresses can be clipped.".into());
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err("Addresses with a user name or password are not clipped.".into());
    }
    let host = url.host_str().ok_or("This is not a web address.")?;
    let name = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = url
        .port_or_known_default()
        .ok_or("This is not a web address.")?;
    let found = tauri::async_runtime::spawn_blocking(move || {
        (name.as_str(), port)
            .to_socket_addrs()
            .map(Iterator::collect::<Vec<_>>)
    })
    .await
    .map_err(|_| "The site could not be found.")?
    .map_err(|_| "The site could not be found.")?;
    if found.is_empty() {
        return Err("The site could not be found.".into());
    }
    if !found.iter().all(|at| (rules.allowed)(at.ip())) {
        return Err("Addresses on this computer or a local network are not clipped.".into());
    }
    Client::builder()
        // shortcut: no system proxy, which would look the name up again; add
        // one only if someone behind a proxy needs the clipper.
        .no_proxy()
        .redirect(redirect::Policy::none())
        .resolve_to_addrs(host, &found)
        .timeout(rules.wait)
        .user_agent("RNotes")
        .build()
        .map_err(failed)
}

/// Whether `ip` is out on the internet, not this computer or a network nearby.
fn public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => {
            if let Some(inner) = ip.to_ipv4_mapped() {
                return public_v4(inner);
            }
            let [a, b, c, ..] = ip.segments();
            // Global unicast only, without Teredo, documentation and 6to4, which
            // can carry a private IPv4 address.
            (0x2000..0x4000).contains(&a)
                && !(a == 0x2001 && (b == 0 || b == 0x0db8))
                && (a != 0x2002 || public_v4(Ipv4Addr::from((u32::from(b) << 16) | u32::from(c))))
        }
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || a >= 240
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b == 18 || b == 19)))
}

/// The page as text, by the encoding the answer or the page itself names.
fn decode(body: &[u8], kind: &str) -> String {
    let named = |text: &str| {
        let after = &text[text.find("charset=")? + 8..];
        let label = after
            .trim_start_matches(['"', '\''])
            .split(['"', '\'', ';', ' ', '/', '>'])
            .next()?;
        encoding_rs::Encoding::for_label(label.as_bytes())
    };
    let head = String::from_utf8_lossy(&body[..body.len().min(2048)]).to_ascii_lowercase();
    let encoding = named(kind)
        .or_else(|| named(&head))
        .unwrap_or(encoding_rs::UTF_8);
    encoding.decode(body).0.into_owned()
}

fn failed(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "The site took too long to answer.".into()
    } else {
        "The site could not be reached.".into()
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::TcpListener,
        thread,
    };

    use super::*;

    /// A server on this computer that answers each path with the bytes given.
    fn server(answer: fn(&str) -> Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                // Each on its own thread, so a slow answer holds up no other.
                thread::spawn(move || {
                    let mut request = [0; 4096];
                    let read = stream.read(&mut request).unwrap_or(0);
                    let request = String::from_utf8_lossy(&request[..read]).into_owned();
                    let path = request.split_whitespace().nth(1).unwrap_or("/");
                    if path == "/slow" {
                        thread::sleep(Duration::from_secs(2));
                    }
                    let _ = stream.write_all(&answer(path));
                });
            }
        });
        address
    }

    fn reply(status: &str, headers: &str, body: &[u8]) -> Vec<u8> {
        let mut all = format!(
            "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .into_bytes();
        all.extend_from_slice(body);
        all
    }

    fn site(path: &str) -> Vec<u8> {
        let html = "Content-Type: text/html\r\n";
        match path {
            "/moved" => reply("302 Found", "Location: /page\r\n", b""),
            "/loop" => reply("302 Found", "Location: /loop\r\n", b""),
            "/inside" => reply("302 Found", "Location: http://127.0.0.2/\r\n", b""),
            "/out" => reply("302 Found", "Location: file:///c:/windows\r\n", b""),
            "/big" => reply("200 OK", html, &[b'a'; 3000]),
            "/endless" => {
                let mut all =
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n"
                        .to_vec();
                all.extend_from_slice(&[b'a'; 3000]);
                all
            }
            "/text" => reply("200 OK", "Content-Type: application/pdf\r\n", b"%PDF"),
            "/latin" => reply(
                "200 OK",
                "Content-Type: text/html; charset=windows-1252\r\n",
                b"caf\xe9",
            ),
            "/meta" => reply("200 OK", html, b"<meta charset=\"iso-8859-1\">caf\xe9"),
            "/missing" => reply("404 Not Found", html, b""),
            _ => reply("200 OK", html, b"<p>hello</p>"),
        }
    }

    /// Only the test server's own address counts as public.
    fn rules() -> Rules {
        Rules {
            allowed: |ip| ip == IpAddr::V4(Ipv4Addr::LOCALHOST),
            limit: 2000,
            // Long, so a busy machine cannot fail a test about something else.
            wait: WAIT,
            encrypted: false,
        }
    }

    fn fetch(address: &str, rules: &Rules) -> Result<Page, String> {
        tauri::async_runtime::block_on(read_page(address, rules))
    }

    fn refusal(address: &str, rules: &Rules) -> String {
        match fetch(address, rules) {
            Ok(page) => panic!("{address} was read: {}", page.html),
            Err(message) => message,
        }
    }

    #[test]
    fn reads_a_page_and_follows_a_redirect() {
        let site = server(site);
        let page = fetch(&format!("{site}/moved"), &rules()).unwrap();
        assert_eq!(page.html, "<p>hello</p>");
        assert_eq!(page.address, format!("{site}/page"));
    }

    #[test]
    fn keeps_to_its_limits() {
        let site = server(site);
        for (path, part) in [
            ("/big", "larger than"),
            ("/endless", "larger than"),
            ("/loop", "too many times"),
            ("/text", "not a web page"),
            ("/missing", "404"),
        ] {
            let message = refusal(&format!("{site}{path}"), &rules());
            assert!(message.contains(part), "{path}: {message}");
        }
        let hurried = Rules {
            wait: Duration::from_millis(1000),
            ..rules()
        };
        let message = refusal(&format!("{site}/slow"), &hurried);
        assert!(message.contains("too long"), "{message}");
    }

    #[test]
    fn refuses_other_schemes_and_hidden_targets() {
        let site = server(site);
        let with_name = site.replace("//", "//user:word@");
        for (address, part) in [
            ("file:///c:/windows".to_owned(), "Only http"),
            ("ftp://example.org/".to_owned(), "Only http"),
            ("not an address".to_owned(), "not a web address"),
            (with_name, "user name"),
            (format!("{site}/inside"), "local network"),
            (format!("{site}/out"), "Only http"),
        ] {
            let message = refusal(&address, &rules());
            assert!(message.contains(part), "{address}: {message}");
        }
    }

    #[test]
    fn refuses_this_computer_and_local_networks() {
        let real = Rules {
            allowed: public,
            ..rules()
        };
        for address in [
            "http://127.0.0.1/",
            "http://localhost/",
            "http://2130706433/",
            "http://192.168.1.1/",
            "http://10.0.0.1/",
            "http://169.254.169.254/",
            "http://0.0.0.0/",
            "http://[::1]/",
            "http://[::ffff:127.0.0.1]/",
            "http://[fe80::1]/",
            "http://[fd00::1]/",
            "http://[2002:7f00:1::]/",
        ] {
            let message = refusal(address, &real);
            assert!(message.contains("local network"), "{address}: {message}");
        }
        for ip in ["93.184.216.34", "2606:4700::1111"] {
            assert!(public(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn a_private_address_is_never_read_unencrypted() {
        let site = server(site);
        let private = Rules {
            encrypted: true,
            ..rules()
        };
        let message = refusal(&format!("{site}/page"), &private);
        assert!(message.contains("unencrypted"), "{message}");
    }

    #[test]
    fn reads_the_encoding_the_page_names() {
        let site = server(site);
        for path in ["/latin", "/meta"] {
            let page = fetch(&format!("{site}{path}"), &rules()).unwrap();
            assert!(page.html.ends_with("café"), "{path}: {}", page.html);
        }
    }
}
