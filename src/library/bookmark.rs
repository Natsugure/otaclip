use crate::library::SnsKind;

use thiserror::Error;
use uuid::Uuid;

pub enum BookmarkStatus {
    AwaitingInfoBookmark,
    AwaitingImagesBookmark,
    CompleteBookmark,
    UnavailableBookmark,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostRef {
    id: PostId,
    kind: SnsKind,
}

impl PostRef {
    fn new(id: String, kind: SnsKind) -> Result<Self, PostIdError> {
        let id = PostId::new(id, &kind)?;
        Ok(Self { id, kind })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostId(String);

impl PostId {
    fn new(id: String, kind: &SnsKind) -> Result<Self, PostIdError> {
        match kind {
            SnsKind::X | SnsKind::Pixiv => {
                // X の投稿IDも pixiv の投稿IDもu64の範囲の数字だけ
                let valid = !id.starts_with('0')
                    && id.chars().all(|c| c.is_ascii_digit())
                    && id.parse::<u64>().is_ok();
                if !valid {
                    return Err(PostIdError::InvalidId);
                }
            }
        }
        Ok(Self(id))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum PostIdError {
    #[error("不正な投稿IDです")]
    InvalidId,
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;

    #[test]
    fn Xの投稿IDは20桁以内の自然数なら作成できる() {
        let cases = [
            "30",                   // 古い投稿
            "1234567890123456789",  // 現在採用されているSnowflake形式の19桁
            "12345678901234567890", // 最大桁数
        ];

        for id in cases {
            let result = PostRef::new(id.to_string(), SnsKind::X);
            assert!(result.is_ok(), "有効なはずが通らなかった: {id:?}");
        }
    }

    #[test]
    fn Xの投稿IDは規則に反するとエラーになる() {
        let exceed_limit_u64 = (u128::from(u64::MAX) + 1).to_string();
        let cases = [
            "",
            exceed_limit_u64.as_str(),
            "0",
            "007",
            "-1",
            "+1",
            "ab-",
            "あいう",
            "abé",
        ];

        for id in cases {
            let result = PostRef::new(id.to_string(), SnsKind::X);
            assert_eq!(
                result,
                Err(PostIdError::InvalidId),
                "無効なはずが通った: {id:?}"
            );
        }
    }

    #[test]
    fn pixivの投稿IDはu64の範囲の自然数なら作成できる() {
        let max_u64 = u64::MAX.to_string();
        let cases = [
            "1",              // 最初期の作品
            "123456789",      // 現在の9桁
            max_u64.as_str(), // 上限
        ];

        for id in cases {
            let result = PostRef::new(id.to_string(), SnsKind::Pixiv);
            assert!(result.is_ok(), "有効なはずが通らなかった: {id:?}");
        }
    }

    #[test]
    fn pixivの投稿IDは規則に反するとエラーになる() {
        let exceed_limit_u64 = (u128::from(u64::MAX) + 1).to_string();
        let cases = [
            "",
            exceed_limit_u64.as_str(),
            "0",
            "007",
            "-1",
            "+1",
            "ab-",
            "あいう",
            "abé",
        ];

        for id in cases {
            let result = PostRef::new(id.to_string(), SnsKind::Pixiv);
            assert_eq!(
                result,
                Err(PostIdError::InvalidId),
                "無効なはずが通った: {id:?}"
            );
        }
    }
}
