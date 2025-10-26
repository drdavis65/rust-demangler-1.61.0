use std::io::{self, Read, Write};

fn demangle_preserving_whitespace(input: &str) -> String {
    use rustc_demangle::try_demangle;

    // Treat these as valid inside a mangled symbol.
    #[inline]
    fn is_sym_char(c: u8) -> bool {
        matches!(c,
            b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'.' | b'$' | b'-'
        )
    }

    let bytes = input.as_bytes();
    let n = bytes.len();
    let mut out = String::with_capacity(n);
    let mut i = 0;

    while i < n {
        if bytes[i] != b'_' {
            out.push(bytes[i] as char);
            i += 1;
            continue;
        }

        // Candidate: starts with `_R` (Rust v0) or `_ZN` (legacy)
        let v0 = i + 2 <= n && &input[i..i + 2] == "_R";
        let zn = i + 3 <= n && &input[i..i + 3] == "_ZN";
        if !(v0 || zn) {
            out.push('_');
            i += 1;
            continue;
        }

        // Greedily extend the candidate over allowed chars,
        // testing demangling at each step; keep the longest that works.
        let mut best_end = 0usize;
        let mut best = String::new();

        let mut k = if v0 { i + 2 } else { i + 3 };
        while k <= n {
            // Try current slice
            if let Ok(dm) = try_demangle(&input[i..k]) {
                best_end = k;
                best = dm.to_string();
            }
            // If next byte is a valid symbol char, keep extending.
            if k < n && is_sym_char(bytes[k]) {
                k += 1;
                continue;
            }
            break;
        }

        if best_end > 0 {
            out.push_str(&best);
            i = best_end;
        } else {
            // Not actually a mangled symbol; emit '_' and continue.
            out.push('_');
            i += 1;
        }
    }

    out
}

fn main() -> io::Result<()> {
    let mut buf = String::new();
    io::stdin().read_to_string(&mut buf)?;
    let demangled = demangle_preserving_whitespace(&buf);
    let mut w = io::BufWriter::new(io::stdout());
    w.write_all(demangled.as_bytes())
}

