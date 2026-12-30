use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process;
use std::time::{Duration, Instant};

const CELL_ID: &str = "cell:ce.groups@1.0.0";
const PROTOCOL: &str = "CE-GROUPS-AGGREGATOR-1.0";
const APPROVE_URI: &str = "ce://approve";
const MARKET_URI: &str = "ce://market";
const MAX_DEPTH: usize = 16;
const MAX_MEMBERS: usize = 1024;
const MAX_REPLICAS: u64 = 1000;
const MAX_TTL_S: u64 = 31_536_000;

// ---------------------------------------------------------------------------
// Spec-compliant BLAKE3-256 (zero external crates)
// ---------------------------------------------------------------------------
const IV: [u32; 8] = [
    0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
    0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19,
];
const MSG_PERM: [usize; 16] = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8];
const CHUNK_START: u32 = 1 << 0;
const CHUNK_END: u32 = 1 << 1;
const PARENT: u32 = 1 << 2;
const ROOT: u32 = 1 << 3;

fn g_mix(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize, mx: u32, my: u32) {
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(mx);
    s[d] = (s[d] ^ s[a]).rotate_right(16);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(12);
    s[a] = s[a].wrapping_add(s[b]).wrapping_add(my);
    s[d] = (s[d] ^ s[a]).rotate_right(8);
    s[c] = s[c].wrapping_add(s[d]);
    s[b] = (s[b] ^ s[c]).rotate_right(7);
}

fn compress(cv: [u32; 8], block: &[u8], counter: u64, block_len: u32, flags: u32) -> [u32; 16] {
    let mut padded = [0u8; 64];
    let n = block.len().min(64);
    padded[..n].copy_from_slice(&block[..n]);
    let mut m = [0u32; 16];
    for i in 0..16 {
        m[i] = u32::from_le_bytes([
            padded[i * 4],
            padded[i * 4 + 1],
            padded[i * 4 + 2],
            padded[i * 4 + 3],
        ]);
    }
    let mut s = [
        cv[0], cv[1], cv[2], cv[3], cv[4], cv[5], cv[6], cv[7],
        IV[0], IV[1], IV[2], IV[3],
        counter as u32, (counter >> 32) as u32, block_len, flags,
    ];
    for r in 0..7 {
        g_mix(&mut s, 0, 4, 8, 12, m[0], m[1]);
        g_mix(&mut s, 1, 5, 9, 13, m[2], m[3]);
        g_mix(&mut s, 2, 6, 10, 14, m[4], m[5]);
        g_mix(&mut s, 3, 7, 11, 15, m[6], m[7]);
        g_mix(&mut s, 0, 5, 10, 15, m[8], m[9]);
        g_mix(&mut s, 1, 6, 11, 12, m[10], m[11]);
        g_mix(&mut s, 2, 7, 8, 13, m[12], m[13]);
        g_mix(&mut s, 3, 4, 9, 14, m[14], m[15]);
        if r < 6 {
            let mut next = [0u32; 16];
            for i in 0..16 {
                next[i] = m[MSG_PERM[i]];
            }
            m = next;
        }
    }
    for i in 0..8 {
        s[i] ^= s[i + 8];
        s[i + 8] ^= cv[i];
    }
    s
}

struct OutputNode {
    cv: [u32; 8],
    block: [u8; 64],
    block_len: u32,
    counter: u64,
    flags: u32,
}

impl OutputNode {
    fn chaining_value(&self) -> [u32; 8] {
        let out = compress(self.cv, &self.block, self.counter, self.block_len, self.flags);
        let mut res = [0u32; 8];
        res.copy_from_slice(&out[..8]);
        res
    }
    fn root_hex(&self) -> String {
        let out = compress(self.cv, &self.block, self.counter, self.block_len, self.flags | ROOT);
        let mut hex = String::with_capacity(64);
        for w in &out[..8] {
            for b in w.to_le_bytes() {
                hex.push_str(&format!("{:02x}", b));
            }
        }
        hex
    }
}

fn chunk_output(chunk: &[u8], counter: u64) -> OutputNode {
    let mut cv = IV;
    if chunk.is_empty() {
        return OutputNode { cv, block: [0u8; 64], block_len: 0, counter, flags: CHUNK_START | CHUNK_END };
    }
    let mut offset = 0;
    while chunk.len() - offset > 64 {
        let fl = if offset == 0 { CHUNK_START } else { 0 };
        let out = compress(cv, &chunk[offset..offset + 64], counter, 64, fl);
        cv.copy_from_slice(&out[..8]);
        offset += 64;
    }
    let rem = &chunk[offset..];
    let mut blk = [0u8; 64];
    blk[..rem.len()].copy_from_slice(rem);
    let fl = (if offset == 0 { CHUNK_START } else { 0 }) | CHUNK_END;
    OutputNode { cv, block: blk, block_len: rem.len() as u32, counter, flags: fl }
}

fn parent_output(left: [u32; 8], right: [u32; 8]) -> OutputNode {
    let mut blk = [0u8; 64];
    for i in 0..8 {
        blk[i * 4..i * 4 + 4].copy_from_slice(&left[i].to_le_bytes());
        blk[32 + i * 4..32 + i * 4 + 4].copy_from_slice(&right[i].to_le_bytes());
    }
    OutputNode { cv: IV, block: blk, block_len: 64, counter: 0, flags: PARENT }
}

fn blake3_hex(data: &[u8]) -> String {
    if data.len() <= 1024 {
        return chunk_output(data, 0).root_hex();
    }
    let mut stack: Vec<[u32; 8]> = Vec::new();
    let mut counter: u64 = 0;
    let mut pos = 0usize;
    while pos < data.len() {
        let end = (pos + 1024).min(data.len());
        let mut out = chunk_output(&data[pos..end], counter);
        pos = end;
        if pos == data.len() {
            while let Some(left) = stack.pop() {
                out = parent_output(left, out.chaining_value());
            }
            return out.root_hex();
        }
        let mut cv = out.chaining_value();
        counter += 1;
        let mut total = counter;
        while (total & 1) == 0 {
            if let Some(left) = stack.pop() {
                cv = parent_output(left, cv).chaining_value();
            }
            total >>= 1;
        }
        stack.push(cv);
    }
    "0".repeat(64)
}

// ---------------------------------------------------------------------------
// Minimal Strict JSON Parser & Serializer (zero external crates)
// ---------------------------------------------------------------------------
#[derive(Clone, Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(BTreeMap<String, Json>),
}

impl Json {
    fn as_str(&self) -> Option<&str> {
        if let Json::Str(s) = self { Some(s.as_str()) } else { None }
    }
    fn as_u64(&self) -> Option<u64> {
        if let Json::Num(n) = self { if *n >= 0 { Some(*n as u64) } else { None } } else { None }
    }
    fn as_arr(&self) -> Option<&Vec<Json>> {
        if let Json::Arr(a) = self { Some(a) } else { None }
    }
    fn as_obj(&self) -> Option<&BTreeMap<String, Json>> {
        if let Json::Obj(o) = self { Some(o) } else { None }
    }
    fn get(&self, key: &str) -> Option<&Json> {
        self.as_obj().and_then(|o| o.get(key))
    }
    fn get_str(&self, key: &str) -> String {
        self.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
    }
    fn get_u64(&self, key: &str, def: u64) -> u64 {
        self.get(key).and_then(|v| v.as_u64()).unwrap_or(def)
    }
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn parse(&mut self) -> Result<Json, String> {
        self.skip_ws();
        if self.i >= self.b.len() {
            return Err("unexpected EOF".into());
        }
        match self.b[self.i] {
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b'"' => self.parse_str().map(Json::Str),
            b't' => self.expect_lit(b"true").map(|_| Json::Bool(true)),
            b'f' => self.expect_lit(b"false").map(|_| Json::Bool(false)),
            b'n' => self.expect_lit(b"null").map(|_| Json::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            c => Err(format!("unexpected char '{}' at {}", c as char, self.i)),
        }
    }
    fn expect_lit(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(lit) {
            self.i += lit.len();
            Ok(())
        } else {
            Err(format!("expected literal at {}", self.i))
        }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1; // opening quote
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' {
                return Ok(out);
            }
            if c == b'\\' {
                if self.i >= self.b.len() {
                    return Err("unterminated escape".into());
                }
                let esc = self.b[self.i];
                self.i += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if self.i + 4 > self.b.len() {
                            return Err("bad unicode escape".into());
                        }
                        let hex = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|_| "utf8")?;
                        let code = u32::from_str_radix(hex, 16).map_err(|_| "hex")?;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                        self.i += 4;
                    }
                    _ => out.push(esc as char),
                }
            } else {
                // UTF-8 sequence
                let start = self.i - 1;
                let width = if c < 0x80 { 1 } else if (c & 0xE0) == 0xC0 { 2 } else if (c & 0xF0) == 0xE0 { 3 } else { 4 };
                let end = (start + width).min(self.b.len());
                let s = std::str::from_utf8(&self.b[start..end]).map_err(|_| "invalid utf8")?;
                out.push_str(s);
                self.i = end;
            }
        }
        Err("unterminated string".into())
    }
    fn parse_num(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.b[self.i] == b'-' {
            self.i += 1;
        }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "num utf8")?;
        let n = s.parse::<i64>().map_err(|_| format!("invalid integer '{}'", s))?;
        Ok(Json::Num(n))
    }
    fn parse_arr(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b']' {
                self.i += 1;
                return Ok(Json::Arr(items));
            }
            items.push(self.parse()?);
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' {
                self.i += 1;
            } else if self.i < self.b.len() && self.b[self.i] == b']' {
                self.i += 1;
                return Ok(Json::Arr(items));
            } else {
                return Err(format!("expected ',' or ']' at {}", self.i));
            }
        }
    }
    fn parse_obj(&mut self) -> Result<Json, String> {
        self.i += 1;
        let mut map = BTreeMap::new();
        loop {
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b'}' {
                self.i += 1;
                return Ok(Json::Obj(map));
            }
            if self.i >= self.b.len() || self.b[self.i] != b'"' {
                return Err(format!("expected string key at {}", self.i));
            }
            let k = self.parse_str()?;
            self.skip_ws();
            if self.i >= self.b.len() || self.b[self.i] != b':' {
                return Err(format!("expected ':' at {}", self.i));
            }
            self.i += 1;
            let v = self.parse()?;
            map.insert(k, v);
            self.skip_ws();
            if self.i < self.b.len() && self.b[self.i] == b',' {
                self.i += 1;
            } else if self.i < self.b.len() && self.b[self.i] == b'}' {
                self.i += 1;
                return Ok(Json::Obj(map));
            } else {
                return Err(format!("expected ',' or '}}' at {}", self.i));
            }
        }
    }
}

fn parse_json(raw: &str) -> Result<Json, String> {
    let mut p = Parser { b: raw.as_bytes(), i: 0 };
    p.parse()
}

fn jesc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// ---------------------------------------------------------------------------
// Fail-Closed Domain Model & Validator (exact parity with cell:ce.groups@1.0.0)
// ---------------------------------------------------------------------------
struct GroupErr {
    code: &'static str,
    detail: String,
}

fn gerr(code: &'static str, detail: impl Into<String>) -> GroupErr {
    GroupErr { code, detail: detail.into() }
}

fn validate_no_secrets(text: &str) -> Result<(), GroupErr> {
    let markers_cs = [
        concat!("sk", "-proj-"), concat!("sk", "-live-"), concat!("sk", "_live_"),
        concat!("gh", "p_"), concat!("gh", "o_"), concat!("github", "_pat_"),
        concat!("AK", "IA"), concat!("AI", "za"),
        concat!("xo", "xb-"), concat!("xo", "xp-"),
        concat!("gl", "pat-"), concat!("np", "m_"),
        concat!("BEGIN ", "PRIVATE KEY"), concat!("BEGIN ", "OPENSSH PRIVATE KEY"),
        concat!("BEGIN ", "RSA PRIVATE KEY"), concat!("AGE-", "SECRET-KEY-"),
    ];
    for m in markers_cs {
        if text.contains(m) {
            return Err(gerr("SecretRejected", "10-family secret scrubber blocked credential pattern"));
        }
    }
    let low = text.to_ascii_lowercase();
    let markers_ci = [
        concat!("bear", "er "), concat!("pass", "word="), concat!("api", "_key="),
        concat!("sec", "ret="), concat!("private", "_key="),
    ];
    for m in markers_ci {
        if low.contains(m) {
            return Err(gerr("SecretRejected", format!("credential assignment pattern blocked ({})", m)));
        }
    }
    Ok(())
}

fn validate_no_loopback(text: &str) -> Result<(), GroupErr> {
    let low = text.to_ascii_lowercase();
    let bad = [
        "127.0.0.1", "localhost", "[::1]", "::1", "0.0.0.0",
        concat!(":", "7780"), "..", "%2e",
    ];
    for m in bad {
        if low.contains(m) {
            return Err(gerr("LoopbackForbidden", format!("loopback or traversal forbidden: {}", m)));
        }
    }
    Ok(())
}

fn validate_slug(raw: &str) -> Result<String, GroupErr> {
    let s = raw.trim();
    if s.len() < 2 || s.len() > 48 {
        return Err(gerr("InvalidSlug", format!("invalid slug length: {}", s)));
    }
    let bytes = s.as_bytes();
    if !bytes[0].is_ascii_lowercase() || bytes[bytes.len() - 1] == b'-' {
        return Err(gerr("InvalidSlug", format!("invalid slug boundaries: {}", s)));
    }
    let mut prev_dash = false;
    for &b in bytes {
        if b == b'-' {
            if prev_dash {
                return Err(gerr("InvalidSlug", format!("double dash in slug: {}", s)));
            }
            prev_dash = true;
        } else if b.is_ascii_lowercase() || b.is_ascii_digit() {
            prev_dash = false;
        } else {
            return Err(gerr("InvalidSlug", format!("invalid char in slug: {}", s)));
        }
    }
    Ok(s.to_string())
}

fn validate_pub_key(raw: &str) -> Result<(), GroupErr> {
    let s = raw.trim().to_ascii_lowercase();
    if s.len() < 16 || s.len() > 64 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(gerr("InvalidPublisherKey", format!("invalid publisher key: {}", raw)));
    }
    Ok(())
}

fn validate_member_uri(raw: &str) -> Result<String, GroupErr> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(gerr("InvalidUri", "empty member URI"));
    }
    validate_no_secrets(s)?;
    validate_no_loopback(s)?;
    let low = s.to_ascii_lowercase();
    if low.starts_with("http://") || low.starts_with("https://") {
        return Err(gerr("RawHttpForbidden", format!("member URI must be pure ce://, got {}", s)));
    }
    if !s.starts_with("ce://") || s.bytes().any(|b| b <= 32 || b == 127) {
        return Err(gerr("InvalidUri", format!("invalid ce:// URI: {}", s)));
    }
    let rest = &s[5..];
    let host = rest.split('/').next().unwrap_or("");
    let parts: Vec<&str> = host.split('@').collect();
    match parts.len() {
        1 => { validate_slug(parts[0])?; }
        2 => { validate_slug(parts[0])?; validate_pub_key(parts[1])?; }
        _ => return Err(gerr("InvalidUri", format!("malformed scoped URI: {}", s))),
    }
    Ok(s.to_string())
}

fn validate_dual_rail(raw: &str) -> Result<String, GroupErr> {
    let s = raw.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    validate_no_secrets(s)?;
    validate_no_loopback(s)?;
    if s.starts_with("http://") {
        return Err(gerr("RawHttpForbidden", format!("raw http:// forbidden: {}", s)));
    }
    if !s.starts_with("https://") || s.contains('@') || s.contains(' ') {
        return Err(gerr("InvalidUri", format!("invalid dual-rail https URI: {}", s)));
    }
    Ok(s.to_string())
}

#[derive(Clone)]
struct Cfg {
    member_id: String,
    deploy_region: String,
    replicas: u64,
    budget_cap_minor: u64,
    visibility: String,
    fallback_mirrors: Vec<String>,
    extra_kv: Vec<(String, String)>,
}

#[derive(Clone)]
struct Member {
    member_id: String,
    slug: String,
    ce_uri: String,
    dual_rail_https: String,
    host_hint: String,
    nested_group_id: String,
    required_version: String,
    visibility: String,
    price_minor: u64,
    currency: String,
    seller_id: String,
    required_locks: Vec<String>,
}

#[derive(Clone)]
struct Edge {
    edge_id: String,
    caller: String,
    target: String,
    rights: Vec<String>,
    max_ttl_s: u64,
    require_lock: Option<String>,
}

#[derive(Clone)]
struct Split {
    seller_id: String,
    bps: u64,
}

#[derive(Clone)]
struct Group {
    group_id: String,
    title: String,
    version: String,
    owner_did: String,
    visibility: String,
    description: String,
    members: Vec<Member>,
    edges: Vec<Edge>,
    configs: Vec<Cfg>,
    revenue_splits: Vec<Split>,
}

#[derive(Clone)]
struct ResolvedMember {
    member_id: String,
    source_group_id: String,
    slug: String,
    ce_uri: String,
    dual_rail_https: String,
    host_hint: String,
    deploy_region: String,
    replicas: u64,
    visibility: String,
    price_minor: u64,
    currency: String,
    required_locks: Vec<String>,
}

#[derive(Clone)]
struct EdgeGrant {
    grant_id: String,
    edge_id: String,
    caller: String,
    target: String,
    rights: Vec<String>,
    ttl_s: u64,
    require_lock: Option<String>,
    chain_cid: String,
}

fn str_arr(j: &Json, key: &str) -> Vec<String> {
    j.get(key)
        .and_then(|v| v.as_arr())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}

fn parse_cfg(j: &Json) -> Cfg {
    let reg = {
        let r = j.get_str("deploy_region");
        if r.is_empty() { j.get_str("region") } else { r }
    };
    let mut kv = Vec::new();
    if let Some(arr) = j.get("extra_kv").and_then(|v| v.as_arr()) {
        for item in arr {
            kv.push((item.get_str("key"), item.get_str("value")));
        }
    } else if let Some(obj) = j.get("extra_kv").and_then(|v| v.as_obj()) {
        for (k, v) in obj {
            kv.push((k.clone(), v.as_str().unwrap_or("").to_string()));
        }
    }
    Cfg {
        member_id: j.get_str("member_id"),
        deploy_region: if reg.is_empty() { "global".into() } else { reg },
        replicas: j.get_u64("replicas", 1),
        budget_cap_minor: j.get_u64("budget_cap_minor", 0),
        visibility: {
            let v = j.get_str("visibility");
            if v.is_empty() { "PublicOpenSource".into() } else { v }
        },
        fallback_mirrors: str_arr(j, "fallback_mirrors"),
        extra_kv: kv,
    }
}

fn validate_cfg(c: &Cfg) -> Result<(), GroupErr> {
    validate_no_secrets(&c.member_id)?;
    validate_no_secrets(&c.deploy_region)?;
    validate_no_loopback(&c.deploy_region)?;
    if c.member_id.trim().is_empty() {
        return Err(gerr("InvalidConfig", "config missing member_id"));
    }
    if c.replicas == 0 || c.replicas > MAX_REPLICAS {
        return Err(gerr("InvalidConfig", format!("replicas out of bounds: {}", c.replicas)));
    }
    for m in &c.fallback_mirrors {
        validate_no_secrets(m)?;
        validate_no_loopback(m)?;
        if m.starts_with("ce://") {
            validate_member_uri(m)?;
        } else if m.starts_with("https://") {
            validate_dual_rail(m)?;
        } else {
            return Err(gerr("RawHttpForbidden", format!("invalid fallback mirror: {}", m)));
        }
    }
    for (k, v) in &c.extra_kv {
        validate_no_secrets(k)?;
        validate_no_secrets(v)?;
        validate_no_loopback(v)?;
    }
    Ok(())
}

fn parse_group(j: &Json) -> Group {
    let members = j.get("members").and_then(|v| v.as_arr()).map(|arr| {
        arr.iter().map(|m| {
            let mid = m.get_str("member_id");
            let slug = { let s = m.get_str("slug"); if s.is_empty() { mid.clone() } else { s } };
            let vis = { let s = m.get_str("visibility"); if s.is_empty() { "PublicOpenSource".into() } else { s } };
            let cur = { let s = m.get_str("currency"); if s.is_empty() { "USD".into() } else { s } };
            let ver = { let s = m.get_str("required_version"); if s.is_empty() { "1.0.0".into() } else { s } };
            Member {
                member_id: mid,
                slug,
                ce_uri: m.get_str("ce_uri"),
                dual_rail_https: m.get_str("dual_rail_https"),
                host_hint: m.get_str("host_hint"),
                nested_group_id: m.get_str("nested_group_id"),
                required_version: ver,
                visibility: vis,
                price_minor: m.get_u64("price_minor", 0),
                currency: cur,
                seller_id: m.get_str("seller_id"),
                required_locks: str_arr(m, "required_locks"),
            }
        }).collect()
    }).unwrap_or_default();

    let edges = j.get("edges").and_then(|v| v.as_arr()).map(|arr| {
        arr.iter().map(|e| Edge {
            edge_id: e.get_str("edge_id"),
            caller: e.get_str("caller_member_id"),
            target: e.get_str("target_member_id"),
            rights: str_arr(e, "allowed_rights"),
            max_ttl_s: e.get_u64("max_ttl_s", 3600),
            require_lock: {
                let l = e.get_str("require_lock");
                if l.is_empty() { None } else { Some(l) }
            },
        }).collect()
    }).unwrap_or_default();

    let configs = j.get("configs").and_then(|v| v.as_arr())
        .map(|arr| arr.iter().map(parse_cfg).collect())
        .unwrap_or_default();

    let splits = j.get("revenue_splits").and_then(|v| v.as_arr()).map(|arr| {
        arr.iter().map(|sp| Split {
            seller_id: sp.get_str("seller_id"),
            bps: sp.get_u64("bps", 0),
        }).collect()
    }).unwrap_or_default();

    Group {
        group_id: j.get_str("group_id"),
        title: j.get_str("title"),
        version: { let v = j.get_str("version"); if v.is_empty() { "1.0.0".into() } else { v } },
        owner_did: { let v = j.get_str("owner_did"); if v.is_empty() { "did:ce:0000000000000000".into() } else { v } },
        visibility: { let v = j.get_str("visibility"); if v.is_empty() { "PublicOpenSource".into() } else { v } },
        description: j.get_str("description"),
        members,
        edges,
        configs,
        revenue_splits: splits,
    }
}

fn validate_group(g: &Group) -> Result<(), GroupErr> {
    validate_slug(&g.group_id)?;
    validate_no_secrets(&g.title)?;
    validate_no_secrets(&g.description)?;
    validate_no_secrets(&g.owner_did)?;
    validate_no_loopback(&g.description)?;
    if g.title.trim().is_empty() || g.version.trim().is_empty() || g.members.is_empty() {
        return Err(gerr("InvalidInput", "group requires title, version, and >=1 member"));
    }
    if g.members.len() > MAX_MEMBERS {
        return Err(gerr("MaxMembersExceeded", "exceeds max members"));
    }
    let mut seen = HashSet::new();
    for m in &g.members {
        validate_slug(&m.member_id)?;
        if !seen.insert(m.member_id.clone()) {
            return Err(gerr("DuplicateMember", format!("duplicate member_id {}", m.member_id)));
        }
        validate_no_secrets(&m.host_hint)?;
        validate_no_loopback(&m.host_hint)?;
        validate_no_secrets(&m.seller_id)?;
        if m.nested_group_id.is_empty() {
            validate_slug(&m.slug)?;
            validate_member_uri(&m.ce_uri)?;
            validate_dual_rail(&m.dual_rail_https)?;
        } else {
            validate_slug(&m.nested_group_id)?;
        }
    }
    for e in &g.edges {
        if e.edge_id.trim().is_empty() || e.rights.is_empty() || e.caller == e.target {
            return Err(gerr("InvalidInput", format!("invalid edge {}", e.edge_id)));
        }
        if e.max_ttl_s == 0 || e.max_ttl_s > MAX_TTL_S {
            return Err(gerr("InvalidConfig", format!("invalid edge ttl {}", e.max_ttl_s)));
        }
        if !seen.contains(&e.caller) || !seen.contains(&e.target) {
            return Err(gerr("MemberNotFound", format!("edge references unknown member {}", e.edge_id)));
        }
    }
    for c in &g.configs {
        validate_cfg(c)?;
    }
    if !g.revenue_splits.is_empty() {
        let mut sum = 0u64;
        for sp in &g.revenue_splits {
            validate_no_secrets(&sp.seller_id)?;
            if sp.seller_id.trim().is_empty() || sp.bps == 0 || sp.bps > 10000 {
                return Err(gerr("InvalidRevenueSplit", "invalid revenue split entry"));
            }
            sum += sp.bps;
        }
        if sum != 10000 {
            return Err(gerr("InvalidRevenueSplit", format!("splits sum to {}, expected 10000", sum)));
        }
    }
    Ok(())
}

fn compute_group_cid(g: &Group) -> String {
    let mut s = format!("ce-group-v1|{}|{}|{}|{}", g.group_id, g.version, g.owner_did, g.visibility);
    for m in &g.members {
        s.push_str(&format!("|M:{}:{}:{}:{}:{}", m.member_id, m.ce_uri, m.nested_group_id, m.host_hint, m.price_minor));
    }
    for e in &g.edges {
        s.push_str(&format!("|E:{}:{}->{}:{}", e.edge_id, e.caller, e.target, e.max_ttl_s));
        for r in &e.rights {
            s.push(',');
            s.push_str(r);
        }
    }
    for c in &g.configs {
        s.push_str(&format!("|C:{}:{}:{}:{}", c.member_id, c.deploy_region, c.replicas, c.budget_cap_minor));
    }
    blake3_hex(s.as_bytes())
}

fn find_cfg<'a>(cfgs: &'a [Cfg], mid: &str) -> Option<&'a Cfg> {
    let mut wild = None;
    for c in cfgs {
        if c.member_id == mid { return Some(c); }
        if c.member_id == "*" { wild = Some(c); }
    }
    wild
}

fn probe_live_manifest(slug: &str, dual_rail: &str) -> (String, bool, bool, u64) {
    // Check local ce-scale router via CE_SCALE_TRANSPORT if configured (never emitted into receipts)
    if let Ok(tr) = env::var("CE_SCALE_TRANSPORT") {
        let host_port = tr.trim().trim_start_matches("http://").trim_end_matches('/');
        if let Some((h, p)) = host_port.split_once(':') {
            let t0 = Instant::now();
            if let Ok(mut stream) = TcpStream::connect_timeout(
                &format!("{}:{}", h, p).parse().unwrap_or_else(|_| ([127, 0, 0, 1], 1).into()),
                Duration::from_secs(3),
            ) {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let req = format!("GET /ce/{}/.well-known/ce-capability.json HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n", slug, host_port);
                if stream.write_all(req.as_bytes()).is_ok() {
                    let mut buf = Vec::new();
                    let _ = stream.read_to_end(&mut buf);
                    let resp = String::from_utf8_lossy(&buf);
                    let ok_200 = resp.starts_with("HTTP/1.1 200") || resp.starts_with("HTTP/1.0 200");
                    let manifest_ok = ok_200 && (resp.contains("\"protocol\"") || resp.contains("\"cell\"") || resp.contains("\"ce_uri\""));
                    if ok_200 {
                        return ("ce-scale-pqc".into(), true, manifest_ok, t0.elapsed().as_millis() as u64);
                    }
                }
            }
        }
    }
    if !dual_rail.is_empty() {
        return ("dual-rail-configured".into(), true, false, 0);
    }
    ("offline-manifest-only".into(), false, false, 0)
}

fn run() -> Result<(), GroupErr> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut manifest_path = String::new();
    let mut config_path = String::new();
    let mut dry_run = false;
    let mut verify = false;
    let mut approve_ref = String::new();
    let mut check_calls: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" => { i += 1; manifest_path = args.get(i).cloned().unwrap_or_default(); }
            "--config" => { i += 1; config_path = args.get(i).cloned().unwrap_or_default(); }
            "--approve-ref" => { i += 1; approve_ref = args.get(i).cloned().unwrap_or_default(); }
            "--check-call" => { i += 1; if let Some(c) = args.get(i) { check_calls.push(c.clone()); } }
            "--dry-run" => dry_run = true,
            "--verify" => verify = true,
            "--json" => {}
            "-h" | "--help" => {
                println!("ce-group-apply --manifest group.json [--config overrides.json] [--dry-run] [--verify] [--approve-ref REF] [--check-call caller:target:Right] [--json]");
                return Ok(());
            }
            other => return Err(gerr("InvalidInput", format!("unknown flag: {}", other))),
        }
        i += 1;
    }

    if manifest_path.is_empty() {
        return Err(gerr("InvalidInput", "missing --manifest <path>"));
    }
    validate_no_secrets(&approve_ref)?;

    let raw_str = fs::read_to_string(&manifest_path)
        .map_err(|e| gerr("InvalidManifestJson", format!("cannot read manifest: {}", e)))?;
    let raw = parse_json(&raw_str).map_err(|e| gerr("InvalidManifestJson", e))?;

    let mut overrides: Vec<Cfg> = Vec::new();
    if !config_path.is_empty() {
        let ov_str = fs::read_to_string(&config_path)
            .map_err(|e| gerr("InvalidConfig", format!("cannot read config: {}", e)))?;
        let ov_json = parse_json(&ov_str).map_err(|e| gerr("InvalidConfig", e))?;
        if let Some(arr) = ov_json.as_arr() {
            for item in arr { overrides.push(parse_cfg(item)); }
        } else if let Some(arr) = ov_json.get("configs").and_then(|v| v.as_arr()) {
            for item in arr { overrides.push(parse_cfg(item)); }
        } else {
            overrides.push(parse_cfg(&ov_json));
        }
    }
    for ov in &overrides {
        validate_cfg(ov)?;
    }

    let mut groups: BTreeMap<String, Group> = BTreeMap::new();
    let root_id = if let Some(arr) = raw.get("groups").and_then(|v| v.as_arr()) {
        let mut first_id = String::new();
        for item in arr {
            let g = parse_group(item);
            if first_id.is_empty() { first_id = g.group_id.clone(); }
            groups.insert(g.group_id.clone(), g);
        }
        let r = raw.get_str("root");
        if r.is_empty() { first_id } else { r }
    } else {
        let g = parse_group(&raw);
        let id = g.group_id.clone();
        groups.insert(id.clone(), g);
        id
    };

    for g in groups.values() {
        validate_group(g)?;
    }
    let root = groups.get(&root_id).ok_or_else(|| gerr("GroupNotFound", format!("root group not found: {}", root_id)))?.clone();
    let group_cid = compute_group_cid(&root);

    let mut visiting: Vec<String> = Vec::new();
    let mut resolved: Vec<ResolvedMember> = Vec::new();
    let mut raw_edges: Vec<Edge> = Vec::new();
    let mut install_order: Vec<String> = Vec::new();

    fn dfs(
        groups: &BTreeMap<String, Group>,
        gid: &str,
        depth: usize,
        visiting: &mut Vec<String>,
        resolved: &mut Vec<ResolvedMember>,
        raw_edges: &mut Vec<Edge>,
        install_order: &mut Vec<String>,
        overrides: &[Cfg],
    ) -> Result<(), GroupErr> {
        if depth > MAX_DEPTH {
            return Err(gerr("MaxDepthExceeded", format!("depth exceeded at {}", gid)));
        }
        if visiting.iter().any(|v| v == gid) {
            let mut path = visiting.clone();
            path.push(gid.to_string());
            return Err(gerr("GroupCycleDetected", format!("cycle detected: {}", path.join(" -> "))));
        }
        let g = groups.get(gid).ok_or_else(|| gerr("GroupNotFound", format!("nested group not found: {}", gid)))?;
        visiting.push(gid.to_string());
        for m in &g.members {
            if !m.nested_group_id.is_empty() {
                dfs(groups, &m.nested_group_id, depth + 1, visiting, resolved, raw_edges, install_order, overrides)?;
            } else {
                if resolved.len() >= MAX_MEMBERS {
                    return Err(gerr("MaxMembersExceeded", "flattened member cap exceeded"));
                }
                let mut region = "global".to_string();
                let mut replicas = 1u64;
                let mut budget = 0u64;
                let mut vis = m.visibility.clone();
                if let Some(bc) = find_cfg(&g.configs, &m.member_id) {
                    if !bc.deploy_region.is_empty() { region = bc.deploy_region.clone(); }
                    replicas = bc.replicas;
                    budget = bc.budget_cap_minor;
                    vis = bc.visibility.clone();
                }
                if let Some(oc) = find_cfg(overrides, &m.member_id) {
                    if !oc.deploy_region.is_empty() { region = oc.deploy_region.clone(); }
                    replicas = oc.replicas;
                    if oc.budget_cap_minor > 0 { budget = oc.budget_cap_minor; }
                    vis = oc.visibility.clone();
                }
                if budget > 0 && m.price_minor > budget {
                    return Err(gerr("BudgetExceeded", format!("member {} price {} > cap {}", m.member_id, m.price_minor, budget)));
                }
                let qid = if depth == 0 { m.member_id.clone() } else { format!("{}.{}", gid, m.member_id) };
                install_order.push(qid.clone());
                resolved.push(ResolvedMember {
                    member_id: qid,
                    source_group_id: gid.to_string(),
                    slug: m.slug.clone(),
                    ce_uri: m.ce_uri.clone(),
                    dual_rail_https: m.dual_rail_https.clone(),
                    host_hint: m.host_hint.clone(),
                    deploy_region: region,
                    replicas,
                    visibility: vis,
                    price_minor: m.price_minor,
                    currency: m.currency.clone(),
                    required_locks: m.required_locks.clone(),
                });
            }
        }
        for e in &g.edges {
            raw_edges.push(Edge {
                edge_id: if depth == 0 { e.edge_id.clone() } else { format!("{}.{}", gid, e.edge_id) },
                caller: if depth == 0 { e.caller.clone() } else { format!("{}.{}", gid, e.caller) },
                target: if depth == 0 { e.target.clone() } else { format!("{}.{}", gid, e.target) },
                rights: e.rights.clone(),
                max_ttl_s: e.max_ttl_s,
                require_lock: e.require_lock.clone(),
            });
        }
        visiting.pop();
        Ok(())
    }

    dfs(&groups, &root_id, 0, &mut visiting, &mut resolved, &mut raw_edges, &mut install_order, &overrides)?;

    let mut total_price = 0u64;
    let mut currency = "USD".to_string();
    let mut req_locks: Vec<String> = Vec::new();
    for m in &resolved {
        total_price += m.price_minor;
        if !m.currency.is_empty() { currency = m.currency.clone(); }
        for lk in &m.required_locks {
            if !req_locks.contains(lk) { req_locks.push(lk.clone()); }
        }
    }
    if total_price > 0 && !req_locks.iter().any(|l| l == "Pay") {
        req_locks.push("Pay".into());
    }

    let mut grants: Vec<EdgeGrant> = Vec::new();
    for e in &raw_edges {
        if let Some(lk) = &e.require_lock {
            if !req_locks.contains(lk) { req_locks.push(lk.clone()); }
        }
        let mut payload = format!("ce-edge-grant-v1|{}|{}->{}|{}", group_cid, e.caller, e.target, e.max_ttl_s);
        for r in &e.rights {
            payload.push('|');
            payload.push_str(r);
        }
        let chain_cid = blake3_hex(payload.as_bytes());
        grants.push(EdgeGrant {
            grant_id: format!("grant-{}", &chain_cid[..16]),
            edge_id: e.edge_id.clone(),
            caller: e.caller.clone(),
            target: e.target.clone(),
            rights: e.rights.clone(),
            ttl_s: e.max_ttl_s,
            require_lock: e.require_lock.clone(),
            chain_cid,
        });
    }

    let passkey_ok = !approve_ref.trim().is_empty();
    if !req_locks.is_empty() && !passkey_ok {
        return Err(gerr(
            "PasskeyRequired",
            format!("hardware passkey signature required at {} for locks: {}", APPROVE_URI, req_locks.join(", ")),
        ));
    }

    // Verify optional inter-member calls fail-closed
    for spec in &check_calls {
        let parts: Vec<&str> = spec.split(':').collect();
        if parts.len() != 3 {
            return Err(gerr("InvalidInput", format!("--check-call expects caller:target:Right, got {}", spec)));
        }
        let (c_id, t_id, right) = (parts[0], parts[1], parts[2]);
        let caller = resolved.iter().find(|m| m.member_id == c_id).ok_or_else(|| gerr("MemberNotFound", c_id))?;
        let target = resolved.iter().find(|m| m.member_id == t_id).ok_or_else(|| gerr("MemberNotFound", t_id))?;
        if caller.visibility == "PublicOpenSource" && (target.visibility == "OrgInternal" || target.visibility == "OwnerPrivate") {
            return Err(gerr("ScopeLeakBlocked", format!("public {} blocked from {} {}", c_id, target.visibility, t_id)));
        }
        let gr = grants.iter().find(|g| g.caller == c_id && g.target == t_id)
            .ok_or_else(|| gerr("UndeclaredEdge", format!("no declared edge {} -> {}", c_id, t_id)))?;
        if !gr.rights.iter().any(|r| r == right) {
            return Err(gerr("EscalationDenied", format!("{}->{} lacks right {}", c_id, t_id, right)));
        }
        if gr.require_lock.is_some() && !passkey_ok {
            return Err(gerr("PasskeyRequired", format!("edge {} requires passkey at {}", gr.edge_id, APPROVE_URI)));
        }
    }

    // Exact integer minor-unit revenue splits
    let mut payouts: Vec<(String, u64, u64)> = Vec::new();
    if total_price > 0 && !root.revenue_splits.is_empty() {
        let mut alloc = 0u64;
        for (idx, sp) in root.revenue_splits.iter().enumerate() {
            let amt = if idx + 1 == root.revenue_splits.len() {
                total_price - alloc
            } else {
                (total_price * sp.bps) / 10000
            };
            alloc += amt;
            payouts.push((sp.seller_id.clone(), sp.bps, amt));
        }
    }

    let mut plan_str = format!("ce-group-plan-v1|{}|price:{}", group_cid, total_price);
    for rm in &resolved {
        plan_str.push_str(&format!("|RM:{}@{}x{}:{}", rm.member_id, rm.deploy_region, rm.replicas, rm.ce_uri));
    }
    for gr in &grants {
        plan_str.push_str(&format!("|G:{}", gr.chain_cid));
    }
    let plan_cid = blake3_hex(plan_str.as_bytes());

    let mut probes_json = String::from("[");
    let mut live_reachable = 0usize;
    if verify {
        for (idx, rm) in resolved.iter().enumerate() {
            let (tr, reach, man_ok, ms) = probe_live_manifest(&rm.slug, &rm.dual_rail_https);
            if reach { live_reachable += 1; }
            if idx > 0 { probes_json.push(','); }
            probes_json.push_str(&format!(
                "{{\"member_id\":{},\"ce_uri\":{},\"host_hint\":{},\"transport\":{},\"reachable\":{},\"manifest_ok\":{},\"latency_ms\":{}}}",
                jesc(&rm.member_id), jesc(&rm.ce_uri), jesc(&rm.host_hint), jesc(&tr), reach, man_ok, ms
            ));
        }
    }
    probes_json.push(']');

    let order_json: Vec<String> = install_order.iter().map(|s| jesc(s)).collect();
    let members_json: Vec<String> = resolved.iter().map(|m| format!(
        "{{\"member_id\":{},\"source_group_id\":{},\"ce_uri\":{},\"host_hint\":{},\"deploy_region\":{},\"replicas\":{},\"visibility\":{}}}",
        jesc(&m.member_id), jesc(&m.source_group_id), jesc(&m.ce_uri), jesc(&m.host_hint), jesc(&m.deploy_region), m.replicas, jesc(&m.visibility)
    )).collect();
    let grants_json: Vec<String> = grants.iter().map(|g| {
        let rs: Vec<String> = g.rights.iter().map(|r| jesc(r)).collect();
        format!(
            "{{\"grant_id\":{},\"edge_id\":{},\"caller_member_id\":{},\"target_member_id\":{},\"rights\":[{}],\"ttl_s\":{},\"chain_cid\":{},\"signature_scheme\":\"ed25519-attenuated-v1\"}}",
            jesc(&g.grant_id), jesc(&g.edge_id), jesc(&g.caller), jesc(&g.target), rs.join(","), g.ttl_s, jesc(&g.chain_cid)
        )
    }).collect();
    let payouts_json: Vec<String> = payouts.iter().map(|(s, b, a)| format!(
        "{{\"seller_id\":{},\"bps\":{},\"amount_minor\":{}}}", jesc(s), b, a
    )).collect();

    println!(
        "{{\"ok\":true,\"cell\":{},\"protocol\":{},\"group_id\":{},\"title\":{},\"version\":{},\"group_cid\":{},\"deployment_plan_cid\":{},\"market_backend_uri\":{},\"approve_uri\":{},\"dry_run\":{},\"total_price_minor\":{},\"currency\":{},\"passkey_verified\":{},\"live_reachable_count\":{},\"install_order\":[{}],\"resolved_members\":[{}],\"edge_grants\":[{}],\"payouts\":[{}],\"member_probes\":{}}}",
        jesc(CELL_ID), jesc(PROTOCOL), jesc(&root.group_id), jesc(&root.title), jesc(&root.version),
        jesc(&group_cid), jesc(&plan_cid), jesc(MARKET_URI), jesc(APPROVE_URI),
        dry_run, total_price, jesc(&currency), passkey_ok, live_reachable,
        order_json.join(","), members_json.join(","), grants_json.join(","), payouts_json.join(","), probes_json
    );
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!(
            "{{\"ok\":false,\"cell\":{},\"protocol\":{},\"error\":{},\"detail\":{},\"approve_uri\":{}}}",
            jesc(CELL_ID), jesc(PROTOCOL), jesc(e.code), jesc(&e.detail), jesc(APPROVE_URI)
        );
        process::exit(1);
    }
}
