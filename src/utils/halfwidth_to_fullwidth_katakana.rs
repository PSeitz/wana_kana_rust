use std::borrow::Cow;

use crate::halfwidth_to_hiragana_node_tree::HALFWIDTH_KATAKANA_TO_HIRAGANA_NODE_TREE;
use crate::is_katakana::is_mixed_halfwidth_katakana;
use crate::utils::hiragana_to_katakana::hiragana_to_katakana;
use crate::utils::is_char_halfwidth_katakana::is_char_halfwidth_katakana;

/// Convert [Half-width Katakana](https://en.wikipedia.org/wiki/Half-width_kana) to full-width [Katakana](https://en.wikipedia.org/wiki/Katakana)
///
/// Passes through all other chars, also a lone 'ﾞ' or 'ﾟ'.
/// Does not allocate if there is no half-width katakana.
pub(crate) fn halfwidth_to_fullwidth_katakana(input: &str) -> Cow<'_, str> {
    if !is_mixed_halfwidth_katakana(input) {
        return Cow::Borrowed(input);
    }

    let chars = input.chars().collect::<Vec<_>>();
    let mut output = String::with_capacity(input.len());
    let mut curr_pos = 0;

    while curr_pos < chars.len() {
        if is_char_halfwidth_katakana(chars[curr_pos]) {
            let (hiragana, consumed) =
                HALFWIDTH_KATAKANA_TO_HIRAGANA_NODE_TREE.get(&chars[curr_pos..]);
            if consumed != 0 {
                output.push_str(&hiragana_to_katakana(hiragana));
                curr_pos += consumed;
                continue;
            }
        }
        output.push(chars[curr_pos]);
        curr_pos += 1;
    }

    Cow::Owned(output)
}

#[test]
fn test_halfwidth_to_fullwidth_katakana() {
    assert_eq!(halfwidth_to_fullwidth_katakana("ｶﾀｶﾅ"), "カタカナ");
    assert_eq!(halfwidth_to_fullwidth_katakana("ｹﾞｰﾑ ﾊﾟﾝ"), "ゲーム パン");
    assert_eq!(
        halfwidth_to_fullwidth_katakana("ひらがな　カナ ｱﾞ kana"),
        "ひらがな　カナ アﾞ kana"
    );
}
