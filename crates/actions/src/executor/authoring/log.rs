//! The part of a CI log that says why a check failed, as the next round may read it.
//!
//! GitHub answers a run's logs as a ZIP archive. Everything in it comes from outside: the reader
//! takes a bounded number of bytes, keeps the lines that look like errors, and removes what has
//! the shape of a key before anything reaches a model or a row.

use std::io::Read as _;
use std::sync::LazyLock;

use regex::Regex;

use super::brief::states_an_error;

/// The most bytes one log may unpack to, and the most log files looked at.
const MAX_LOG_BYTES: usize = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 2_000;
/// How much of the log is passed on.
const MAX_CHARS: usize = 4_000;
const MAX_LINE_CHARS: usize = 300;
/// The lines kept before and after one that looks like an error.
const BEFORE: usize = 3;
const AFTER: usize = 5;
/// The end of a log in which nothing looks like an error.
const TAIL: usize = 30;
const LEFT_OUT: &str = "[a part of this log is left out here]";

fn pattern(text: &str) -> Option<Regex> {
    Regex::new(text).ok()
}

/// A colour code of a terminal.
static COLOUR: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"\x1b\[[0-9;?]*[A-Za-z]"));
/// The time GitHub writes before each line.
static TIME: LazyLock<Option<Regex>> =
    LazyLock::new(|| pattern(r"^\x{feff}?\d{4}-\d\d-\d\dT[0-9:.]+Z ?"));
static ERROR: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r"(?i)##\[error\]|\berror(?:\[|:| )|\bpanicked\b|\bassert|\bfailed\b|\bfailure\b|\bexception\b|\btraceback\b|\bfatal\b|✗|✕",
    )
});
/// What has the shape of a key: the known prefixes, a JSON web token, a value given to a name
/// that speaks of a secret, a URL's password, and any long word that mixes cases and digits.
static KEY: LazyLock<Option<Regex>> = LazyLock::new(|| {
    pattern(
        r#"(?i)\b(?:gh[a-z]_|github_pat_|glpat-|xox[a-z]-|sk-|pk_|rk_|sk_|npm_|pypi-|hf_|dop_v1_|akia|asia)[a-z0-9_\-]{8,}|\beyj[a-z0-9_\-]+\.[a-z0-9_\-]+(?:\.[a-z0-9_\-]*)?|://[^/\s:@]+:[^/\s@]+@|\b(?:bearer|basic)\s+[a-z0-9+/=._\-]{8,}|[\w\-]*(?:token|secret|passw(?:or)?d|passphrase|api[_\-]?key|credential|authorization)[\w\-]*["']?\s*[=:]\s*["']?(?:(?:bearer|basic)\s+)?[^\s"',;]+|-----BEGIN[^-]*-----"#,
    )
});
static WORD: LazyLock<Option<Regex>> = LazyLock::new(|| pattern(r"[A-Za-z0-9+/=_\-]{32,}"));

/// Whether a long word is more likely a key than a name: it has digits and both cases, and it is
/// not a path.
fn looks_random(word: &str) -> bool {
    let has = |test: fn(&char) -> bool| word.chars().any(|c| test(&c));
    has(char::is_ascii_digit)
        && has(char::is_ascii_uppercase)
        && has(char::is_ascii_lowercase)
        && word.matches('/').count() < 2
}

/// `line` without colour, time, control characters and anything shaped like a key.
fn tidy(line: &str) -> Option<String> {
    let (colour, time, key, word) = (
        COLOUR.as_ref()?,
        TIME.as_ref()?,
        KEY.as_ref()?,
        WORD.as_ref()?,
    );
    let line = colour.replace_all(line, "");
    let line = time.replace(&line, "");
    let line = key.replace_all(&line, "[removed]");
    let line = word.replace_all(&line, |found: &regex::Captures<'_>| {
        if looks_random(&found[0]) {
            "[removed]".to_owned()
        } else {
            found[0].to_owned()
        }
    });
    let line: String = line
        .chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .take(MAX_LINE_CHARS)
        .collect();
    Some(line.trim_end().to_owned())
}

/// The lines around everything that looks like an error, or the end of the log.
fn telling(text: &str) -> Option<String> {
    let error = ERROR.as_ref()?;
    let lines: Vec<&str> = text.lines().collect();
    let mut keep = vec![false; lines.len()];
    for (index, line) in lines.iter().enumerate() {
        if error.is_match(line) {
            let end = lines.len().min(index + AFTER + 1);
            keep[index.saturating_sub(BEFORE)..end].fill(true);
        }
    }
    if !keep.contains(&true) {
        let start = lines.len().saturating_sub(TAIL);
        keep[start..].fill(true);
    }
    let kept: Vec<&str> = lines
        .iter()
        .zip(&keep)
        .filter(|(_, keep)| **keep)
        .map(|(line, _)| *line)
        .collect();
    let (all, read) = fitting(kept.iter(), MAX_CHARS)?;
    if read == kept.len() {
        return (!all.is_empty()).then(|| all.join("\n"));
    }
    // The first error is the cause, and the last ones ended the job: half of the room for each.
    let from = kept
        .iter()
        .position(|line| states_an_error(line))
        .map_or(0, |at| at.saturating_sub(BEFORE));
    let room = (MAX_CHARS - LEFT_OUT.len() - 1) / 2;
    let (mut first, read) = fitting(kept[from..].iter(), room)?;
    let (mut last, end) = fitting(kept[from + read..].iter().rev(), room)?;
    last.reverse();
    if from + read + end < kept.len() {
        first.push(LEFT_OUT.to_owned());
    }
    first.append(&mut last);
    (!first.is_empty()).then(|| first.join("\n"))
}

/// The tidied `lines` that fit in `room`, and how many lines were read for them.
fn fitting<'a>(
    lines: impl Iterator<Item = &'a &'a str>,
    mut room: usize,
) -> Option<(Vec<String>, usize)> {
    let mut fit = Vec::new();
    let mut read = 0;
    for line in lines {
        let line = tidy(line)?;
        let Some(left) = room.checked_sub(line.chars().count() + 1) else {
            break;
        };
        read += 1;
        if !line.is_empty() {
            room = left;
            fit.push(line);
        }
    }
    Some((fit, read))
}

fn number(bytes: &[u8], at: usize, size: usize) -> Option<usize> {
    let part = bytes.get(at..at.checked_add(size)?)?;
    Some(
        part.iter()
            .rev()
            .fold(0, |sum, byte| (sum << 8) | usize::from(*byte)),
    )
}

/// The files at the top of the archive: one whole log per job. Each step's own log is in a folder
/// and says the same again.
fn job_logs(archive: &[u8]) -> Option<Vec<(String, String)>> {
    const END: &[u8] = b"PK\x05\x06";
    const ENTRY: &[u8] = b"PK\x01\x02";
    let end = archive.windows(END.len()).rposition(|part| part == END)?;
    let count = number(archive, end + 10, 2)?;
    let mut at = number(archive, end + 16, 4)?;
    let mut left = MAX_LOG_BYTES;
    let mut logs = Vec::new();
    for _ in 0..count.min(MAX_ENTRIES) {
        if archive.get(at..at + 4)? != ENTRY {
            return None;
        }
        let method = number(archive, at + 10, 2)?;
        let packed = number(archive, at + 20, 4)?;
        let name_length = number(archive, at + 28, 2)?;
        let extra = number(archive, at + 30, 2)?;
        let comment = number(archive, at + 32, 2)?;
        let local = number(archive, at + 42, 4)?;
        let name = String::from_utf8_lossy(archive.get(at + 46..at + 46 + name_length)?);
        at += 46 + name_length + extra + comment;
        if name.contains('/') || !name.ends_with(".txt") {
            continue;
        }
        let start = local + 30 + number(archive, local + 26, 2)? + number(archive, local + 28, 2)?;
        let data = archive.get(start..start.checked_add(packed)?)?;
        let mut text = Vec::new();
        match method {
            0 => text.extend(data.iter().take(left)),
            8 => {
                flate2::read::DeflateDecoder::new(data)
                    .take(left as u64)
                    .read_to_end(&mut text)
                    .ok()?;
            }
            _ => continue,
        }
        left -= text.len();
        logs.push((
            name.into_owned(),
            String::from_utf8_lossy(&text).into_owned(),
        ));
        if left == 0 {
            break;
        }
    }
    Some(logs)
}

/// A name with only its letters and digits, as GitHub changes the signs of a job's name in the
/// name of its log.
fn letters(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// What the log says about the failure of `check`, or `None` when it cannot be read.
pub(super) fn failure(archive: &[u8], check: &str) -> Option<String> {
    let logs = job_logs(archive)?;
    let wanted = letters(check);
    // `3_check name.txt`
    let own = logs.iter().find(|(name, _)| {
        let name = name.trim_end_matches(".txt");
        let name = name.split_once('_').map_or(name, |(_, name)| name);
        letters(name) == wanted
    });
    match own {
        Some((_, text)) => telling(text),
        None => {
            let all: Vec<&str> = logs.iter().map(|(_, text)| text.as_str()).collect();
            telling(&all.join("\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archive(entries: &[(&str, &str)]) -> Vec<u8> {
        let entries: Vec<(&str, &[u8])> = entries
            .iter()
            .map(|(name, text)| (*name, text.as_bytes()))
            .collect();
        conveyor_zipstore::archive(&entries).expect("an archive")
    }

    #[test]
    fn the_failing_jobs_own_error_is_read() {
        let zip = archive(&[
            ("0_lint.txt", "error: from another job\n"),
            (
                "1_unit tests.txt",
                "2026-12-31T10:00:00.0000000Z fine\n2026-12-31T10:00:01.1Z \x1b[31merror: 10 is not 12\x1b[0m\n",
            ),
            ("unit tests/1_step.txt", "error: the same again\n"),
        ]);
        assert_eq!(
            failure(&zip, "unit / tests").as_deref(),
            Some("fine\nerror: 10 is not 12")
        );
        let all = failure(&zip, "unknown").expect("all jobs");
        assert!(all.contains("another job") && all.contains("10 is not 12"));
        assert!(!all.contains("the same again"));
    }

    #[test]
    fn keys_do_not_leave_the_log() {
        let secret = "a1B2".repeat(9);
        for line in [
            format!("ghp_{secret}"),
            format!("github_pat_{secret}"),
            format!("Authorization: Bearer {secret}"),
            format!("https://user:{secret}@git.example/x"),
            format!("API_KEY={secret}"),
            format!("\"client_secret\": \"{secret}\""),
            format!("eyJhbGciOi.{secret}.{secret}"),
            secret.clone(),
        ] {
            let zip = archive(&[("0_t.txt", &format!("error: sent {line} there\n"))]);
            let said = failure(&zip, "t").expect("a line");
            assert!(!said.contains(&secret), "{said}");
            assert!(said.starts_with("error: sent"), "{said}");
        }
        // Commits and paths stay readable.
        let plain = "error: crates/store/src/some/long/path/File1.rs at 1f0c3a9be1f0c3a9be1f0c3a9be1f0c3a9be1f0c";
        let zip = archive(&[("0_t.txt", plain)]);
        assert_eq!(failure(&zip, "t").as_deref(), Some(plain));
    }

    #[test]
    fn a_broken_archive_is_no_log() {
        let zip = archive(&[("0_t.txt", "error: x\n")]);
        for bytes in [&b""[..], b"PK\x05\x06", b"not a zip", &zip[..zip.len() / 2]] {
            assert_eq!(failure(bytes, "t"), None);
        }
    }

    #[test]
    fn a_compressed_log_is_unpacked() {
        // The archive writer stores; turn its one entry into a deflated one.
        let text = "error: packed\n".repeat(20);
        let mut packed = Vec::new();
        flate2::read::DeflateEncoder::new(text.as_bytes(), flate2::Compression::default())
            .read_to_end(&mut packed)
            .expect("deflate");
        let stored = archive(&[("0_t.txt", &text)]);
        let data = 30 + "0_t.txt".len();
        let directory = data + text.len();
        let mut zip = stored[..data].to_vec();
        zip.extend(&packed);
        let start = zip.len();
        zip.extend(&stored[directory..]);
        zip[start + 10] = 8;
        let size = u32::try_from(packed.len()).expect("small").to_le_bytes();
        zip[start + 20..start + 24].copy_from_slice(&size);
        let end = zip.len() - 22;
        let start = u32::try_from(start).expect("small").to_le_bytes();
        zip[end + 16..end + 20].copy_from_slice(&start);
        assert!(failure(&zip, "t").is_some_and(|said| said.starts_with("error: packed")));
    }

    #[test]
    fn a_long_log_is_shortened_from_the_front() {
        let text: String = (0..5_000).map(|n| format!("error: line {n}\n")).collect();
        let said = failure(&archive(&[("0_t.txt", &text)]), "t").expect("lines");
        assert!(said.chars().count() <= MAX_CHARS);
        assert!(said.ends_with("error: line 4999"));
    }

    #[test]
    fn a_long_log_keeps_its_first_error() {
        let text: String = (0..5_000).map(|n| format!("error: line {n}\n")).collect();
        let said = failure(&archive(&[("0_t.txt", &text)]), "t").expect("lines");
        assert!(said.starts_with("error: line 0\n"), "{said}");
        assert!(said.contains(LEFT_OUT), "{said}");
    }
}
