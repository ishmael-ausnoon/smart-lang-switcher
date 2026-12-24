use std::cmp::Ordering;
use std::collections::HashSet;

const BLOCK_SIZE: usize = 16;

static TH_BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dict_th.bin"));
static EN_BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/dict_en.bin"));

/// Zero-allocation read-only front-coded block dictionary stored in `.rdata`.
#[derive(Clone, Copy)]
pub struct CompactDict {
    blob: &'static [u8],
    word_count: usize,
    block_count: usize,
}

impl CompactDict {
    pub const fn new(blob: &'static [u8]) -> Self {
        if blob.len() < 8 {
            return Self {
                blob,
                word_count: 0,
                block_count: 0,
            };
        }
        let word_count = u32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]) as usize;
        let block_count = u32::from_le_bytes([blob[4], blob[5], blob[6], blob[7]]) as usize;
        Self {
            blob,
            word_count,
            block_count,
        }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.word_count
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.word_count == 0
    }

    #[inline]
    fn data_start(&self) -> usize {
        8 + self.block_count * 4
    }

    #[inline]
    fn block_offset(&self, block_idx: usize) -> usize {
        let pos = 8 + block_idx * 4;
        let rel = u32::from_le_bytes([
            self.blob[pos],
            self.blob[pos + 1],
            self.blob[pos + 2],
            self.blob[pos + 3],
        ]) as usize;
        self.data_start() + rel
    }

    #[inline]
    fn block_end(&self, block_idx: usize) -> usize {
        if block_idx + 1 < self.block_count {
            self.block_offset(block_idx + 1)
        } else {
            self.blob.len()
        }
    }

    #[inline]
    fn block_first_word(&self, block_idx: usize) -> &[u8] {
        let off = self.block_offset(block_idx);
        let suf_len = self.blob[off + 1] as usize;
        &self.blob[off + 2..off + 2 + suf_len]
    }

    pub fn contains_bytes(&self, target: &[u8]) -> bool {
        if self.block_count == 0 {
            return false;
        }
        // Binary search the last block whose first word <= target
        let mut lo = 0usize;
        let mut hi = self.block_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            match self.block_first_word(mid).cmp(target) {
                Ordering::Equal => return true,
                Ordering::Less => lo = mid + 1,
                Ordering::Greater => hi = mid,
            }
        }
        if lo == 0 {
            return false;
        }
        let b = lo - 1;
        let mut pos = self.block_offset(b);
        let end = self.block_end(b);
        let mut buf = [0u8; 160];
        let mut cur_len = 0usize;
        for _ in 0..BLOCK_SIZE {
            if pos + 2 > end {
                break;
            }
            let p_len = self.blob[pos] as usize;
            let s_len = self.blob[pos + 1] as usize;
            pos += 2;
            if pos + s_len > end || p_len > cur_len || p_len + s_len > buf.len() {
                break;
            }
            buf[p_len..p_len + s_len].copy_from_slice(&self.blob[pos..pos + s_len]);
            cur_len = p_len + s_len;
            pos += s_len;
            match buf[..cur_len].cmp(target) {
                Ordering::Equal => return true,
                Ordering::Greater => return false,
                Ordering::Less => {}
            }
        }
        false
    }

    pub fn has_prefix_bytes(&self, prefix: &[u8]) -> bool {
        if self.block_count == 0 || prefix.is_empty() {
            return false;
        }
        // First block whose first_word >= prefix
        let mut lo = 0usize;
        let mut hi = self.block_count;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.block_first_word(mid) < prefix {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        // Check candidate block `lo - 1` (could contain words starting with prefix)
        // and block `lo` (its first word itself might start with prefix).
        let start_block = lo.saturating_sub(1);
        for b in start_block..=lo.min(self.block_count - 1) {
            let mut pos = self.block_offset(b);
            let end = self.block_end(b);
            let mut buf = [0u8; 160];
            let mut cur_len = 0usize;
            for _ in 0..BLOCK_SIZE {
                if pos + 2 > end {
                    break;
                }
                let p_len = self.blob[pos] as usize;
                let s_len = self.blob[pos + 1] as usize;
                pos += 2;
                if pos + s_len > end || p_len > cur_len || p_len + s_len > buf.len() {
                    break;
                }
                buf[p_len..p_len + s_len].copy_from_slice(&self.blob[pos..pos + s_len]);
                cur_len = p_len + s_len;
                pos += s_len;
                let entry = &buf[..cur_len];
                if entry.len() > prefix.len() && entry.starts_with(prefix) {
                    return true;
                }
                if entry > prefix && !entry.starts_with(prefix) {
                    return false;
                }
            }
        }
        false
    }

    pub fn for_each_word<F: FnMut(&str)>(&self, mut f: F) {
        let mut buf = [0u8; 160];
        for b in 0..self.block_count {
            let mut pos = self.block_offset(b);
            let end = self.block_end(b);
            let mut cur_len = 0usize;
            for _ in 0..BLOCK_SIZE {
                if pos + 2 > end {
                    break;
                }
                let p_len = self.blob[pos] as usize;
                let s_len = self.blob[pos + 1] as usize;
                pos += 2;
                if pos + s_len > end || p_len > cur_len || p_len + s_len > buf.len() {
                    break;
                }
                buf[p_len..p_len + s_len].copy_from_slice(&self.blob[pos..pos + s_len]);
                cur_len = p_len + s_len;
                pos += s_len;
                if let Ok(s) = std::str::from_utf8(&buf[..cur_len]) {
                    f(s);
                }
            }
        }
    }
}

pub struct Dictionary {
    base_th: CompactDict,
    base_en: CompactDict,
    user_th: HashSet<String>,
    user_en: HashSet<String>,
    pub max_th_chars: usize,
}

impl Default for Dictionary {
    fn default() -> Self {
        Self::new()
    }
}

impl Dictionary {
    pub fn new() -> Self {
        Self {
            base_th: CompactDict::new(TH_BLOB),
            base_en: CompactDict::new(EN_BLOB),
            user_th: HashSet::new(),
            user_en: HashSet::new(),
            max_th_chars: 20,
        }
    }

    pub fn set_user_words(
        &mut self,
        th: impl IntoIterator<Item = String>,
        en: impl IntoIterator<Item = String>,
    ) {
        self.user_th = th.into_iter().collect();
        self.user_en = en.into_iter().map(|s| s.to_ascii_lowercase()).collect();
    }

    pub fn base_th(&self) -> CompactDict {
        self.base_th
    }

    pub fn base_en(&self) -> CompactDict {
        self.base_en
    }

    pub fn stats(&self) -> (usize, usize, usize, usize) {
        (
            self.base_th.len(),
            self.user_th.len(),
            self.base_en.len(),
            self.user_en.len(),
        )
    }

    #[inline]
    pub fn contains_th(&self, word: &str) -> bool {
        self.base_th.contains_bytes(word.as_bytes()) || self.user_th.contains(word)
    }

    #[inline]
    pub fn contains_en(&self, word_lower: &str) -> bool {
        self.base_en.contains_bytes(word_lower.as_bytes()) || self.user_en.contains(word_lower)
    }

    #[inline]
    pub fn has_th_prefix(&self, prefix: &str) -> bool {
        if self.base_th.has_prefix_bytes(prefix.as_bytes()) {
            return true;
        }
        self.user_th
            .iter()
            .any(|w| w.len() > prefix.len() && w.starts_with(prefix))
    }

    #[inline]
    pub fn has_en_prefix(&self, prefix_lower: &str) -> bool {
        if self.base_en.has_prefix_bytes(prefix_lower.as_bytes()) {
            return true;
        }
        self.user_en
            .iter()
            .any(|w| w.len() > prefix_lower.len() && w.starts_with(prefix_lower))
    }

    pub fn th_subword_coverage(&self, text: &str) -> f32 {
        let chars: Vec<char> = text.chars().collect();
        let n = chars.len();
        if n == 0 {
            return 0.0;
        }
        let mut matched = 0usize;
        let mut i = 0usize;
        let mut tmp = String::with_capacity(64);
        while i < n {
            let mut found = 0usize;
            let limit = self.max_th_chars.min(n - i);
            for len in (2..=limit).rev() {
                tmp.clear();
                for &c in &chars[i..i + len] {
                    tmp.push(c);
                }
                if self.contains_th(&tmp) {
                    found = len;
                    break;
                }
            }
            if found > 0 {
                matched += found;
                i += found;
            } else {
                i += 1;
            }
        }
        matched as f32 / n as f32
    }

    pub fn en_subword_coverage(&self, text_lower: &str) -> f32 {
        let b = text_lower.as_bytes();
        let n = b.len();
        if n == 0 || !b.iter().all(|c| c.is_ascii_alphabetic()) {
            return 0.0;
        }
        let mut matched = 0usize;
        let mut i = 0usize;
        while i < n {
            let mut found = 0usize;
            let limit = 16usize.min(n - i);
            for len in (2..=limit).rev() {
                if let Ok(sub) = std::str::from_utf8(&b[i..i + len]) {
                    if self.contains_en(sub) {
                        found = len;
                        break;
                    }
                }
            }
            if found > 0 {
                matched += found;
                i += found;
            } else {
                i += 1;
            }
        }
        matched as f32 / n as f32
    }
}
