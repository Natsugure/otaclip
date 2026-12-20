use crate::library::{Account, Creator, CreatorId, SnsKind, Tag};

use chrono::{DateTime, Utc};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookmarkStatus {
    AwaitingInfo,
    AwaitingImages {
        attribution: Attribution,
    },
    Complete {
        attribution: Attribution,
        saved_images: Vec<SavedImage>,
        cover_image: SavedImage,
    },
    Unavailable {
        attribution: Option<Attribution>,
    },
}

#[derive(Debug)]
pub struct Bookmark {
    id: Uuid,
    post_ref: PostRef,
    tags: Vec<Tag>,
    bookmarked_at: DateTime<Utc>,
    status: BookmarkStatus,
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

/// メタデータを反映した時点で決まる。あとから変わるのは作者だけ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribution {
    source_account: Account, // 変わらない事実
    creator: CreatorId,      // ユーザーが変更できる帰属
}

impl Attribution {
    pub fn new(source_account: Account, creator: CreatorId) -> Self {
        Self {
            source_account,
            creator,
        }
    }
    pub fn source_account(&self) -> &Account {
        &self.source_account
    }
    pub fn creator(&self) -> &CreatorId {
        &self.creator
    }
    pub fn change_creator(&mut self, creator: CreatorId) {
        self.creator = creator;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedImage {
    id: ImageId,
    position: ImagePosition,
}

impl SavedImage {
    pub fn new(id: Uuid, position: u8) -> Self {
        Self {
            id: ImageId::new(id),
            position: ImagePosition::new(position),
        }
    }

    pub fn id(&self) -> &ImageId {
        &self.id
    }
    pub fn position(&self) -> &ImagePosition {
        &self.position
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageId(Uuid);

impl ImageId {
    fn new(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePosition(u8);

impl ImagePosition {
    fn new(num: u8) -> Self {
        Self(num)
    }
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

    #[test]
    fn ブックマーク内でpost_refとsource_accountのSnsKindが一致している() {}
}
