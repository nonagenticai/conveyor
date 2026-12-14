//! The stream-copy join: the segments share encoder settings, so the final film is their
//! concatenation without a second encode (§6.1). The master pass is the only re-encode.

use std::path::Path;

use crate::common::{CapabilityError, process};

fn failed(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Failed(message.into())
}

/// The concat demuxer's argument list, also used by the test that pins it.
pub fn args(list: &Path, output: &Path) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-hide_banner".to_string(),
        "-loglevel".to_string(),
        "error".to_string(),
        "-f".to_string(),
        "concat".to_string(),
        "-safe".to_string(),
        "0".to_string(),
        "-i".to_string(),
        list.display().to_string(),
        "-c".to_string(),
        "copy".to_string(),
        "-movflags".to_string(),
        "+faststart".to_string(),
        "-f".to_string(),
        "mp4".to_string(),
        output.display().to_string(),
    ]
}

/// Join `parts` in order into `output`, by stream copy.
pub async fn join(
    parts: &[std::path::PathBuf],
    list: &Path,
    output: &Path,
) -> Result<(), CapabilityError> {
    if parts.is_empty() {
        return Err(failed("the concat join has no segments to join"));
    }
    let mut listing = String::new();
    for part in parts {
        // The concat demuxer's own quoting rule: a single quote is escaped as `'\''`.
        listing.push_str("file '");
        listing.push_str(&part.to_string_lossy().replace('\'', "'\\''"));
        listing.push_str("'\n");
    }
    std::fs::write(list, listing)
        .map_err(|error| failed(format!("cannot write the concat list {list:?}: {error}")))?;
    let finished = process::run("ffmpeg", &args(list, output)).await?;
    if !finished.ok() {
        return Err(failed(format!(
            "ffmpeg could not join the segments: {}",
            finished.tail()
        )));
    }
    let bytes = std::fs::metadata(output)
        .map_err(|error| failed(format!("the join wrote no file at {output:?}: {error}")))?;
    if bytes.len() == 0 {
        return Err(failed("the join wrote an empty film"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_join_copies_streams() {
        let args = args(Path::new("list.txt"), Path::new("film.mp4"));
        let joined = args.join(" ");
        assert!(
            joined.contains("-f concat -safe 0 -i list.txt -c copy"),
            "{joined}"
        );
    }
}
