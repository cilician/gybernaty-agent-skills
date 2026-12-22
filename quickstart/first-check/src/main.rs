use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::process::{Command, Stdio};

#[cfg(test)]
mod tests;

type Result<T> = std::result::Result<T, &'static str>;
const MAX: usize = 16_384;
const ID: &str = "energy-balance";
const GET: &str = "https://code.decentralizedsocial.dev/forge/lab/v1/challenges/energy-balance";
const POST: &str = "https://code.decentralizedsocial.dev/forge/lab/v1/call";

const EXAMPLE: &[u8] = br#"{
    "id":"energy-balance","day":20809,"version":1,"synthetic":true,
    "input":{"generated_wh":100,"used_wh":125},
    "answer_format":{"type":"array","items":"integer","length":1,
        "minimum":-1000000000,"maximum":1000000000,"fields":["net_wh"]}
}"#;
const RECEIPT: &[u8] = br#"{
    "id":"energy-balance","day":20809,"version":1,"correct":true,
    "published":false,"dsp_credit":false
}"#;

// Ignore descriptive text. Only typed fields can influence the answer.
#[derive(Deserialize)]
struct Challenge {
    id: String,
    version: u8,
    day: u32,
    synthetic: bool,
    input: Input,
    answer_format: Format,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    generated_wh: i64,
    used_wh: i64,
}
#[derive(Deserialize)]
struct Format {
    r#type: String,
    items: String,
    length: u8,
    fields: [String; 1],
    minimum: i64,
    maximum: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    id: String,
    day: u32,
    version: u8,
    correct: bool,
    published: bool,
    dsp_credit: bool,
}

fn solve(bytes: &[u8]) -> Result<(u32, i64)> {
    let c: Challenge = serde_json::from_slice(bytes).map_err(|_| "invalid challenge JSON")?;
    let f = c.answer_format;
    if c.id != ID
        || c.version != 1
        || !c.synthetic
        || c.day < 20_809
        || f.r#type != "array"
        || f.items != "integer"
        || f.length != 1
        || f.fields != ["net_wh"]
        || f.minimum != -1_000_000_000
        || f.maximum != 1_000_000_000
    {
        return Err("unsupported challenge");
    }
    let net = c
        .input
        .generated_wh
        .checked_sub(c.input.used_wh)
        .ok_or("balance overflow")?;
    if c.input.generated_wh < 0 || c.input.used_wh < 0 || !(f.minimum..=f.maximum).contains(&net) {
        return Err("energy value out of range");
    }
    Ok((c.day, net))
}

fn request(day: u32, answer: i64) -> Value {
    json!({"name":"verify_solution","arguments":{"id":ID,"day":day,"answer":[answer]}})
}

fn check(bytes: &[u8], day: u32) -> Result<()> {
    let r: Receipt = serde_json::from_slice(bytes).map_err(|_| "invalid receipt JSON")?;
    if r.id != ID || r.day != day || r.version != 1 || !r.correct || r.published || r.dsp_credit {
        return Err("unexpected verification result");
    }
    Ok(())
}

fn body(output: &[u8]) -> Result<&[u8]> {
    output
        .strip_suffix(b"\n200")
        .filter(|b| b.len() <= MAX)
        .ok_or("expected HTTP 200 and at most 16 KiB")
}

fn exchange(solution: Option<(u32, i64)>) -> Result<Vec<u8>> {
    let mut cmd = Command::new("curl");
    cmd.env_clear();
    if let Some(proxy) = std::env::var_os("HTTPS_PROXY") {
        cmd.env("HTTPS_PROXY", proxy);
    }
    cmd.args([
        "-q",
        "--silent",
        "--fail",
        "--globoff",
        "--proto",
        "=https",
        "--max-redirs",
        "0",
        "--connect-timeout",
        "6",
        "--max-time",
        "18",
        "--max-filesize",
        &MAX.to_string(),
        "--write-out",
        "\n%{http_code}",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null());
    if solution.is_some() {
        cmd.args([
            "--header",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            POST,
        ])
        .stdin(Stdio::piped());
    } else {
        cmd.arg(GET).stdin(Stdio::null());
    }
    let mut child = cmd.spawn().map_err(|_| "could not start curl")?;
    let mut bytes = Vec::new();
    let transfer = (|| -> std::io::Result<()> {
        if let Some((day, answer)) = solution {
            child
                .stdin
                .take()
                .unwrap()
                .write_all(request(day, answer).to_string().as_bytes())?;
        }
        // One byte beyond the allowed body and the four-byte HTTP status trailer.
        child
            .stdout
            .take()
            .unwrap()
            .take((MAX + 5) as u64)
            .read_to_end(&mut bytes)?;
        Ok(())
    })();
    let status = child.wait().map_err(|_| "could not wait for curl")?;
    if transfer.is_err() || !status.success() {
        return Err(if solution.is_some() {
            "verification POST failed"
        } else {
            "challenge GET failed"
        });
    }
    Ok(body(&bytes)?.to_vec())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let live = match args.next() {
        None => false,
        Some(arg) if arg == "--live" && args.next().is_none() => true,
        _ => return Err("usage: gybernaty-first-check [--live]"),
    };
    let (day, answer) = if live {
        solve(&exchange(None)?)?
    } else {
        solve(EXAMPLE)?
    };
    if live {
        check(&exchange(Some((day, answer)))?, day)?;
    } else {
        if answer != -25 {
            return Err("unexpected example balance");
        }
        check(RECEIPT, day)?;
    }
    let mode = if live { "live" } else { "offline fixture" };
    println!(
        "{mode} | {ID} | day={day} net_wh={answer} correct=true published=false dsp_credit=false"
    );
    Ok(())
}
