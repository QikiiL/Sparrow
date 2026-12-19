#![allow(dead_code)]

use sha2::{Digest, Sha256};

pub fn compute_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn compute_hash_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// 文本 + 可选富格式(HTML/RTF)的组合去重 hash。
/// 必须与采集端 `clipboard_monitor::compute_text_combo_hash` 逐字节一致,
/// 编辑命令重算 hash 才能与后续「内容去重」语义对齐。
/// 无 html/rtf 时退化为 `compute_hash(text)`,与旧纯文本 hash 完全兼容。
pub fn compute_text_combo_hash(text: &str, html: Option<&[u8]>, rtf: Option<&[u8]>) -> String {
    match (html, rtf) {
        (None, None) => compute_hash(text),
        _ => {
            let mut hasher = Sha256::new();
            hasher.update(text.as_bytes());
            hasher.update(b"\x00--fmt--\x00");
            if let Some(h) = html {
                hasher.update(h);
            }
            hasher.update(b"\x00--fmt--\x00");
            if let Some(r) = rtf {
                hasher.update(r);
            }
            format!("{:x}", hasher.finalize())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_hash_deterministic() {
        let hash1 = compute_hash("hello world");
        let hash2 = compute_hash("hello world");
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_compute_hash_different_content() {
        let hash1 = compute_hash("hello");
        let hash2 = compute_hash("world");
        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_compute_hash_bytes() {
        let data = b"test data";
        let hash = compute_hash_bytes(data);
        assert!(!hash.is_empty());
        assert_eq!(hash.len(), 64);
    }

    #[test]
    fn test_combo_hash_no_formats_equals_text_hash() {
        assert_eq!(
            compute_text_combo_hash("hello", None, None),
            compute_hash("hello")
        );
        assert_eq!(
            compute_text_combo_hash("你好世界", None, None),
            compute_hash("你好世界")
        );
    }

    #[test]
    fn test_combo_hash_differs_on_html_or_rtf() {
        let plain = compute_text_combo_hash("hello", None, None);
        let with_html = compute_text_combo_hash("hello", Some(b"<b>hello</b>"), None);
        let with_other_html = compute_text_combo_hash("hello", Some(b"<i>hello</i>"), None);
        let with_rtf = compute_text_combo_hash("hello", None, Some(b"{\\rtf1 a}"));
        let with_other_rtf = compute_text_combo_hash("hello", None, Some(b"{\\rtf1 b}"));

        assert_ne!(plain, with_html);
        assert_ne!(with_html, with_other_html);
        assert_ne!(plain, with_rtf);
        assert_ne!(with_rtf, with_other_rtf);
        assert_ne!(
            compute_text_combo_hash("hello", Some(b"<b>hello</b>"), Some(b"{\\rtf1}")),
            with_html,
            "附带 rtf 后 hash 必须变化"
        );
    }

    /// 固定向量:期望值由 Node crypto 独立算出,与实现表达式无关。
    /// 注意第三个向量:字面量 rtf `b"{\\rtf1}"`(运行时字节 `{ \ r t f 1 }`)
    /// 按采集端规则的正确期望值是 6ca5ac8b…(已用 Node 按显式字节数组复核)。
    /// 任务书曾给出的 6e3eaa… 经复核实际对应「`\r` 被当作回车转义」的字节序列
    /// `{ 0x0D t f 1 }`(即 b"{\rtf1}"),一并断言以覆盖该字节序列。
    #[test]
    fn test_combo_hash_fixed_vectors() {
        assert_eq!(
            compute_text_combo_hash("hello", None, None),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
        assert_eq!(
            compute_text_combo_hash("hello", Some(b"<b>hello</b>"), None),
            "76baf816af27636c197b1fadd772dda4b50d46b091d6db793cc0a258c53cd9ac"
        );
        assert_eq!(
            compute_text_combo_hash("hello", Some(b"<b>hello</b>"), Some(b"{\\rtf1}")),
            "6ca5ac8b229410fa2dc40a8b8d7866438c5fd486effb4c15d105cadee0201b95"
        );
        // rtf 字节为 `{` 0x0D `t` `f` `1` `}`(源码写法 b"{\rtf1}", \r 为回车)
        let cr_rtf = [123u8, 0x0D, 116, 102, 49, 125];
        assert_eq!(
            compute_text_combo_hash("hello", Some(b"<b>hello</b>"), Some(&cr_rtf)),
            "6e3eaa5ecab1d1b7671d7e2d71407672ee5f6f12602d36553f75f1b900b96f6e"
        );
    }
}
