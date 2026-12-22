use crate::library::{Account, CreatorId, SnsKind, Tag};

use chrono::{DateTime, Utc};
use std::collections::HashSet;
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
        saved_images: SavedImages,
    },
    Unavailable {
        attribution: Option<Attribution>,
    },
}

impl BookmarkStatus {
    pub fn create_complete_bookmark(
        attribution: Attribution,
        saved_images: Vec<SavedImage>,
        cover_image_id: ImageId,
    ) -> Result<Self, BookmarkStatusError> {
        let saved_images = SavedImages::new(saved_images, cover_image_id)?;

        Ok(Self::Complete {
            attribution,
            saved_images,
        })
    }
    pub fn create_awaiting_images_bookmark(attribution: Attribution) -> Self {
        Self::AwaitingImages { attribution }
    }
    pub fn create_unavailable_bookmark(attribution: Option<Attribution>) -> Self {
        Self::Unavailable { attribution }
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BookmarkStatusError {
    #[error(transparent)]
    SavedImagesError(#[from] SavedImagesError),
}

#[derive(Debug)]
pub struct Bookmark {
    id: BookmarkId,
    post_ref: PostRef,
    tags: Vec<Tag>,
    bookmarked_at: DateTime<Utc>,
    status: BookmarkStatus,
}

impl Bookmark {
    pub fn create(
        post_id: String,
        kind: SnsKind,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
    ) -> Result<Self, PostIdError> {
        let post_ref = PostRef::new(post_id, kind)?;
        Ok(Self {
            id: BookmarkId::new(),
            post_ref,
            tags,
            bookmarked_at,
            status: BookmarkStatus::AwaitingInfo,
        })
    }

    pub fn reconstruct(
        id: BookmarkId,
        post_ref: PostRef,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
        status: BookmarkStatus,
    ) -> Self {
        Self {
            id,
            post_ref,
            tags,
            bookmarked_at,
            status,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookmarkId(Uuid);

impl BookmarkId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }
    pub fn reconstruct(id: Uuid) -> Self {
        Self(id)
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageId(Uuid);

impl ImageId {
    fn new(id: Uuid) -> Self {
        Self(id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImagePosition(u8);

impl ImagePosition {
    fn new(num: u8) -> Self {
        Self(num)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedImages {
    images: Vec<SavedImage>,
    cover_image_id: ImageId,
}

impl SavedImages {
    pub fn new(images: Vec<SavedImage>, cover_image_id: ImageId) -> Result<Self, SavedImagesError> {
        if images.is_empty() {
            return Err(SavedImagesError::NoSavedImages);
        }

        if !images.iter().any(|i| i.id == cover_image_id) {
            return Err(SavedImagesError::InvalidCoverImage);
        }

        let distinct_images: HashSet<ImageId> = images.iter().map(|i| i.id).collect();
        if distinct_images.len() != images.len() {
            return Err(SavedImagesError::DuplicateImage);
        }

        let distinct_positions: HashSet<ImagePosition> = images.iter().map(|i| i.position).collect();
        if distinct_positions.len() != images.len() {
            return Err(SavedImagesError::DuplicatePosition);
        }

        Ok(Self {
            images,
            cover_image_id,
        })
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum SavedImagesError {
    #[error("カバー画像の指定IDが不正です")]
    InvalidCoverImage,
    #[error("Completeブックマークは画像を1枚以上持つ必要があります")]
    NoSavedImages,
    #[error("重複した画像IDが含まれています")]
    DuplicateImage,
    #[error("重複した並び順が含まれています")]
    DuplicatePosition
    
}

#[cfg(test)]
#[allow(non_snake_case)]
mod test {
    use super::*;
    use uuid::uuid;

    /// 固定のUUIDからSavedImageを生成する共通ヘルパー
    fn generate_images() -> Vec<SavedImage> {
        let ids: Vec<Uuid> = vec![
            uuid!("00000000-0000-0000-0000-ffff00000000"),
            uuid!("00000000-0000-0000-0000-ffff00000001"),
        ];

        ids.iter().enumerate().map(|(i, id)| SavedImage::new(*id, i as u8)).collect()
    }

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
    #[ignore]
    fn ブックマーク内でpost_refとsource_accountのSnsKindが一致している() {
        todo!()
    }

    #[test]
    #[ignore]
    fn ブックマークはカバー画像を1枚持てる() {
        todo!()
    }

    #[test]
    #[ignore]
    fn ブックマークはカバー画像を2枚以上持てない() {
        todo!()
    }

    #[test]
    fn 揃ったブックマークは画像を空にできない() {
        let result = SavedImages::new(vec![], ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000000")));
        assert_eq!(result, Err(SavedImagesError::NoSavedImages))
    }

    #[test]
    fn カバー画像は同一ブックマーク内に保存されていない画像を指定できない() {
        let images = generate_images();

        let result = SavedImages::new(
            images,
            ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000002")),
        );
        assert_eq!(result, Err(SavedImagesError::InvalidCoverImage))
    }

    #[test]
    fn ブックマーク内に保存された画像からカバー画像を指定できる() {
        let images = generate_images();

        assert!(
            SavedImages::new(
                images,
                ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000001")),
            )
            .is_ok(),
        );
    }
}
