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
        post_images: PostImages,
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
        let saved_images = SavedImages::new(saved_images, Some(cover_image_id))?;

        Ok(Self::Complete {
            attribution,
            saved_images,
        })
    }
    pub fn create_awaiting_images_bookmark(attribution: Attribution, images: PostImages) -> Self {
        Self::AwaitingImages { attribution, post_images: images }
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

    /// メタデータを反映するメソッド。statusがAwaitingInfoからAwaitingImageになる。
    pub fn reflect_metadata(&mut self, attribution: Attribution, images: PostImages) -> Result<(), BookmarkError> {
        match self.status {
            BookmarkStatus::AwaitingInfo => {
                self.status = BookmarkStatus::AwaitingImages { attribution, post_images: images };
                Ok(())
            }
            _ => Err(BookmarkError::InvalidStatusTransition),
        }
    }

    pub fn change_saved_images(&mut self, images: Vec<SavedImage>, cover_image_id: Option<ImageId>) -> Result<(), BookmarkError> {
        match &mut self.status {
            BookmarkStatus::Complete { saved_images, .. } => {
                let cover_image_id = cover_image_id.unwrap_or(saved_images.cover_image_id);
                *saved_images = SavedImages::new(images, Some(cover_image_id))?;
                Ok(())
            }
            _ => Err(BookmarkError::InvalidStatusTransition),
        }
    }

    /// 画像を保存してstatusをcompleteにするメソッド。すでに一度取得済みのブックマークに画像を保存する場合は、change_saved_imagesを使用する。
    pub fn save_images(&mut self, images: Vec<SavedImage>) -> Result<(), BookmarkError> {
        let BookmarkStatus::AwaitingImages { attribution, post_images } = &self.status else {
            return Err(BookmarkError::InvalidStatusTransition)
        };
        if images.is_empty() {
            return Err(BookmarkError::SavedImagesError(SavedImagesError::NoSavedImages));
        }

        let cover_image_id = images
        .iter()
        .find(|i| i.position == post_images.cover_position)
        .map(|i| i.id)
        .ok_or(BookmarkError::CoverImageNotSaved)?;
        
        let saved_images = SavedImages::new(images, Some(cover_image_id))?;
        self.status = BookmarkStatus::Complete {
            attribution: attribution.clone(),
            saved_images,
        };
        Ok(())
    }

    pub fn select_images(&mut self, positions: &[u8], cover: Option<u8>) -> Result<(), BookmarkError> {
        let BookmarkStatus::AwaitingImages { post_images, .. } = &mut self.status else {
            return Err(BookmarkError::InvalidStatusTransition)
        };
        post_images.select(positions, cover)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BookmarkError {
    #[error("ブックマークのステータス遷移が不正です")]
    InvalidStatusTransition,
    #[error("表紙画像が保存されていません")]
    CoverImageNotSaved,
    #[error(transparent)]
    SavedImagesError(#[from] SavedImagesError),
    #[error(transparent)]
    PostImagesError(#[from] PostImagesError),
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
    pub fn new(images: Vec<SavedImage>, cover_image_id: Option<ImageId>) -> Result<Self, SavedImagesError> {
        let first = images.iter().min_by_key(|i| i.position.0).ok_or(SavedImagesError::NoSavedImages)?;
        let cover_image_id = cover_image_id.unwrap_or(first.id);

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostImage {
    position: ImagePosition,
    is_selected: bool
    // TODO: 取得元の画像の参照（SourceImageRef）。Xとpixivの調査後に追加
}

impl PostImage {
    pub fn new(position: u8) -> Self {
        Self {
            position: ImagePosition::new(position),
            is_selected: false
        }
    }
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostImages{
    images: Vec<PostImage>,
    cover_position: ImagePosition,
}

impl PostImages {
    /// 既定では1枚目だけを選び、カバーにする
    pub fn new(mut images: Vec<PostImage>) -> Result<Self, PostImagesError> {
        let distinct_positions: HashSet<ImagePosition> = images.iter().map(|i| i.position).collect();
        if distinct_positions.len() != images.len() {
            return Err(PostImagesError::DuplicatePosition);
        }

        let first = images.iter_mut().min_by_key(|i| i.position.0).ok_or(PostImagesError::NoPostImages)?;
        first.is_selected = true;
        let cover_position = first.position;

        Ok(Self { images, cover_position } )
    }

    /// PostImages内で画像を指定する。存在しないPositionを指定するとエラーにする。
    /// coverがNoneの場合、前のカバーは引き継がず、選んだ中でpositionが最小の画像をカバーにする。
    pub fn select(&mut self, positions: &[u8], cover: Option<u8>) -> Result<(), PostImagesError> {
        // selfに存在しないpositionが含まれる場合はエラー
        let exists = |p: u8| self.images.iter().any(|image| image.position.0 == p);
        if positions.iter().any(|&p| !exists(p)) {
            return Err(PostImagesError::PositionNotFound)
        }

        let first = positions.iter().copied().min().ok_or(PostImagesError::NoSelectedImages)?;
        let cover = cover.unwrap_or(first);
        if !positions.contains(&cover) {
            return Err(PostImagesError::InvalidCoverPosition);
        }

        for image in &mut self.images {
            image.is_selected = positions.contains(&image.position.0);
        }
        self.cover_position = ImagePosition::new(cover);
        Ok(())
    } 
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum PostImagesError {
    #[error("重複した並び順が含まれています")]
    DuplicatePosition,
    #[error("画像の指定が空です")]
    NoPostImages,
    #[error("存在しない並び順が指定されています")]
    PositionNotFound,
    #[error("画像が指定されていません")]
    NoSelectedImages,
    #[error("不正なカバー画像が指定されています")]
    InvalidCoverPosition,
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
    fn generate_saved_images() -> Vec<SavedImage> {
        let ids: Vec<Uuid> = vec![
            uuid!("00000000-0000-0000-0000-ffff00000000"),
            uuid!("00000000-0000-0000-0000-ffff00000001"),
        ];

        ids.iter().enumerate().map(|(i, id)| SavedImage::new(*id, i as u8)).collect()
    }

    /// 固定された5枚の画像を含む想定のPostImagesを生成する共通ヘルパー
    fn generate_post_images() -> PostImages {
        let images = (0..5).map(|i| PostImage::new(i)).collect();
        PostImages::new(images).unwrap()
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
    fn 揃ったブックマークは画像を空にできない() {
        let result = SavedImages::new(vec![], Some(ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000000"))));
        assert_eq!(result, Err(SavedImagesError::NoSavedImages))
    }

    #[test]
    fn カバー画像は同一ブックマーク内に保存されていない画像を指定できない() {
        let images = generate_saved_images();

        let result = SavedImages::new(
            images,
            Some(ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000002"))),
        );
        assert_eq!(result, Err(SavedImagesError::InvalidCoverImage))
    }

    #[test]
    fn ブックマーク内に保存された画像からカバー画像を指定できる() {
        let images = generate_saved_images();

        assert!(
            SavedImages::new(
                images,
                Some(ImageId::new(uuid!("00000000-0000-0000-0000-ffff00000001"))),
            )
            .is_ok(),
        );
    }

    #[test]
    fn カバーは指定がなければpositionの最小の画像になる() {
        let first = SavedImage::new(Uuid::from_u128(1), 0);
        let second = SavedImage::new(Uuid::from_u128(2), 1);
        let first_id = *first.id();

        let result = SavedImages::new(vec![second, first], None); // Vecの先頭とpositionの最小をずらす

        assert_eq!(result.unwrap().cover_image_id, first_id)
    }

    #[test]
    fn 保存画像は同じ画像IDを重複して持てない() {
        let images = vec![
            SavedImage::new(Uuid::from_u128(1), 0),
            SavedImage::new(Uuid::from_u128(1), 1),
        ];

        let result = SavedImages::new(images, None);

        assert_eq!(result, Err(SavedImagesError::DuplicateImage));
    }

    #[test]
    fn 保存画像は同じ並び順を重複して持てない() {
        let images = vec![
            SavedImage::new(Uuid::from_u128(1), 0),
            SavedImage::new(Uuid::from_u128(2), 0),
        ];

        let result = SavedImages::new(images, None);

        assert_eq!(result, Err(SavedImagesError::DuplicatePosition));
    }

    fn generate_attribution() -> Attribution {
        let account = Account::new("test_user".to_string(), SnsKind::X).unwrap();
        Attribution::new(account, CreatorId::new())
    }

    fn generate_bookmark(status: BookmarkStatus) -> Bookmark {
        Bookmark::reconstruct(
            BookmarkId::new(),
            PostRef::new("1".to_string(), SnsKind::X).unwrap(),
            vec![],
            DateTime::UNIX_EPOCH,
            status,
        )
    }

    /// 渡した画像を保存済みのブックマークを生成する。カバーはpositionが最小の画像になる
    fn generate_complete_bookmark(images: Vec<SavedImage>) -> Bookmark {
        generate_bookmark(BookmarkStatus::Complete {
            attribution: generate_attribution(),
            saved_images: SavedImages::new(images, None).unwrap(),
        })
    }

    #[test]
    fn 画像待ちのブックマークに画像を保存すると揃ったブックマークになる() {
        let attribution = generate_attribution();
        let mut post_images = generate_post_images();
        post_images.select(&[0, 1], Some(1)).unwrap(); // 既定のカバー（0）と区別する
        
        let mut bookmark = generate_bookmark(BookmarkStatus::AwaitingImages {
            attribution: attribution.clone(),
            post_images: post_images,
        });

        let saved_images = generate_saved_images();
        let cover_id = *saved_images[1].id();
        let result = bookmark.save_images(saved_images.clone());

        assert_eq!(result, Ok(()));
        assert_eq!(
            bookmark.status,
            BookmarkStatus::Complete {
                attribution,
                saved_images: SavedImages {
                    images: saved_images,
                    cover_image_id: cover_id,
                },
            }
        );
    }

    #[test]
    fn 画像待ち以外のブックマークには画像を保存できない() {
        let statuses = [
            BookmarkStatus::AwaitingInfo,
            BookmarkStatus::Complete {
                attribution: generate_attribution(),
                saved_images: SavedImages::new(generate_saved_images(), None).unwrap(),
            },
            BookmarkStatus::Unavailable { attribution: None },
        ];

        for status in statuses {
            let mut bookmark = generate_bookmark(status.clone());

            let result = bookmark.save_images(generate_saved_images());

            assert_eq!(
                result,
                Err(BookmarkError::InvalidStatusTransition),
                "保存できないはずが通った: {status:?}"
            );
            assert_eq!(bookmark.status, status);
        }
    }

    #[test]
    fn 画像の保存に失敗したブックマークは画像待ちのまま残る() {
        let status = BookmarkStatus::AwaitingImages {
            attribution: generate_attribution(),
            post_images: generate_post_images(),
        };
        let mut bookmark = generate_bookmark(status.clone());

        let result = bookmark.save_images(vec![]);

        assert_eq!(
            result,
            Err(BookmarkError::SavedImagesError(
                SavedImagesError::NoSavedImages
            ))
        );
        assert_eq!(bookmark.status, status);
    }

    #[test]
    fn 保存画像を変えるときカバーの指定がなければ今のカバーのままになる() {
        let cover = SavedImage::new(Uuid::from_u128(1), 1);
        let cover_id = *cover.id();
        let mut bookmark = generate_complete_bookmark(vec![cover.clone()]);

        // 今のカバーよりpositionが小さい画像を足し、既定のカバーと区別する
        let added = SavedImage::new(Uuid::from_u128(2), 0);
        let images = vec![added, cover];
        let result = bookmark.change_saved_images(images.clone(), None);

        assert_eq!(result, Ok(()));
        let BookmarkStatus::Complete { saved_images, .. } = &bookmark.status else {
            panic!("揃ったブックマークのままのはず: {:?}", bookmark.status);
        };
        assert_eq!(saved_images.images, images);
        assert_eq!(saved_images.cover_image_id, cover_id);
    }

    #[test]
    fn 保存画像を変えるとき新しいカバーを指定すれば今のカバーを外せる() {
        let old_cover = SavedImage::new(Uuid::from_u128(1), 0);
        let mut bookmark = generate_complete_bookmark(vec![old_cover]);

        let second = SavedImage::new(Uuid::from_u128(2), 1);
        let new_cover = SavedImage::new(Uuid::from_u128(3), 2);
        let new_cover_id = *new_cover.id();
        let images = vec![second, new_cover];
        let result = bookmark.change_saved_images(images.clone(), Some(new_cover_id));

        assert_eq!(result, Ok(()));
        let BookmarkStatus::Complete { saved_images, .. } = &bookmark.status else {
            panic!("揃ったブックマークのままのはず: {:?}", bookmark.status);
        };
        assert_eq!(saved_images.images, images);
        assert_eq!(saved_images.cover_image_id, new_cover_id);
    }

    #[test]
    fn 新しいカバーを指定せずに今のカバーを外すと失敗し元の保存画像が残る() {
        let cover = SavedImage::new(Uuid::from_u128(1), 0);
        let other = SavedImage::new(Uuid::from_u128(2), 1);
        let mut bookmark = generate_complete_bookmark(vec![cover, other.clone()]);
        let before = bookmark.status.clone();

        let result = bookmark.change_saved_images(vec![other], None);

        assert_eq!(
            result,
            Err(BookmarkError::SavedImagesError(
                SavedImagesError::InvalidCoverImage
            ))
        );
        assert_eq!(bookmark.status, before);
    }

    #[test]
    fn 揃ったブックマーク以外の保存画像は変えられない() {
        let statuses = [
            BookmarkStatus::AwaitingInfo,
            BookmarkStatus::AwaitingImages {
                attribution: generate_attribution(),
                post_images: generate_post_images(),
            },
            BookmarkStatus::Unavailable { attribution: None },
        ];

        for status in statuses {
            let mut bookmark = generate_bookmark(status.clone());

            let result = bookmark.change_saved_images(generate_saved_images(), None);

            assert_eq!(
                result,
                Err(BookmarkError::InvalidStatusTransition),
                "変えられないはずが通った: {status:?}"
            );
            assert_eq!(bookmark.status, status);
        }
    }

    #[test]
    fn 投稿の画像は重複した並び順を持てない() {
        let positions: Vec<u8> = vec![0, 1, 1, 2];
        let images: Vec<PostImage> = positions.iter().map(|i| PostImage::new(*i)).collect();
        assert_eq!(PostImages::new(images), Err(PostImagesError::DuplicatePosition))
    }

    #[test]
    fn 選んだ画像だけが選択されて前の選択は外れる() {
        let mut images = generate_post_images();
        images.select(&[0, 1], None).unwrap();
        images.select(&[1, 2], None).unwrap();

        assert_eq!(selected_positions(&images), vec![1, 2])
    }

    #[test]
    fn 選び直すときカバーの指定がなければ選んだ中でpositionが最小の画像がカバーになる() {
        let mut images = generate_post_images();
        images.select(&[0, 1], Some(0)).unwrap();

        images.select(&[2, 1], None).unwrap(); // 先頭とpositionの最小をずらす

        assert_eq!(images.cover_position, ImagePosition::new(1));
    }

    #[test]
    fn 選んでいない画像をカバーに指定すると失敗し元の選択が残る() {
        let mut images = generate_post_images();
        images.select(&[0, 1], Some(0)).unwrap();
        let before = images.clone();

        let result = images.select(&[1, 2], Some(0));

        assert_eq!(result, Err(PostImagesError::InvalidCoverPosition));
        assert_eq!(images, before);
    }

    #[test]
    fn カバーに選んだ画像が保存する画像になければ失敗し画像待ちのまま残る() {
        let mut post_images = generate_post_images();
        post_images.select(&[0, 1], Some(1)).unwrap();
        let status = BookmarkStatus::AwaitingImages {
            attribution: generate_attribution(),
            post_images,
        };
        let mut bookmark = generate_bookmark(status.clone());

        let only_first = vec![SavedImage::new(Uuid::from_u128(1), 0)];
        let result = bookmark.save_images(only_first);

        assert_eq!(result, Err(BookmarkError::CoverImageNotSaved));
        assert_eq!(bookmark.status, status);
    }

    /// 選択されている画像のpositionを、Vecの並びのまま返す
    fn selected_positions(images: &PostImages) -> Vec<u8> {
        images
            .images
            .iter()
            .filter(|i| i.is_selected)
            .map(|i| i.position.0)
            .collect()
    }

    #[test]
    fn 投稿の画像の一覧は空だと作成できない() {
        assert_eq!(PostImages::new(vec![]), Err(PostImagesError::NoPostImages));
    }

    #[test]
    fn 投稿の画像の一覧は既定でpositionが最小の画像だけを選びカバーにする() {
        // Vecの先頭とpositionの最小をずらす
        let images = vec![PostImage::new(2), PostImage::new(0), PostImage::new(1)];

        let post_images = PostImages::new(images).unwrap();

        assert_eq!(selected_positions(&post_images), vec![0]);
        assert_eq!(post_images.cover_position, ImagePosition::new(0));
    }

    #[test]
    fn 選択の指定が規則に反すると失敗し元の選択が残る() {
        let cases: [(&[u8], Option<u8>, PostImagesError); 3] = [
            (&[], None, PostImagesError::NoSelectedImages),
            (&[], Some(0), PostImagesError::NoSelectedImages),
            (&[1, 5], None, PostImagesError::PositionNotFound), // 0..5なので5は存在しない
        ];

        for (positions, cover, expected) in cases {
            let mut images = generate_post_images();
            images.select(&[0, 1], Some(1)).unwrap();
            let before = images.clone();

            let result = images.select(positions, cover);

            assert_eq!(result, Err(expected), "失敗するはずが通った: {positions:?}, {cover:?}");
            assert_eq!(images, before, "元の選択が残っていない: {positions:?}, {cover:?}");
        }
    }

    #[test]
    fn 画像待ちのブックマークでは画像を選べる() {
        let mut bookmark = generate_bookmark(BookmarkStatus::AwaitingImages {
            attribution: generate_attribution(),
            post_images: generate_post_images(),
        });

        let result = bookmark.select_images(&[1, 3], Some(3));

        assert_eq!(result, Ok(()));
        let BookmarkStatus::AwaitingImages { post_images, .. } = &bookmark.status else {
            panic!("画像待ちのブックマークのままのはず: {:?}", bookmark.status);
        };
        assert_eq!(selected_positions(post_images), vec![1, 3]);
        assert_eq!(post_images.cover_position, ImagePosition::new(3));
    }

    #[test]
    fn 画像待ちのブックマークで選択に失敗するとエラーを返し元の選択が残る() {
        let status = BookmarkStatus::AwaitingImages {
            attribution: generate_attribution(),
            post_images: generate_post_images(),
        };
        let mut bookmark = generate_bookmark(status.clone());

        let result = bookmark.select_images(&[], None);

        assert_eq!(
            result,
            Err(BookmarkError::PostImagesError(
                PostImagesError::NoSelectedImages
            ))
        );
        assert_eq!(bookmark.status, status);
    }

    #[test]
    fn 画像待ち以外のブックマークでは画像を選べない() {
        let statuses = [
            BookmarkStatus::AwaitingInfo,
            BookmarkStatus::Complete {
                attribution: generate_attribution(),
                saved_images: SavedImages::new(generate_saved_images(), None).unwrap(),
            },
            BookmarkStatus::Unavailable { attribution: None },
        ];

        for status in statuses {
            let mut bookmark = generate_bookmark(status.clone());

            let result = bookmark.select_images(&[0], None);

            assert_eq!(
                result,
                Err(BookmarkError::InvalidStatusTransition),
                "選べないはずが通った: {status:?}"
            );
            assert_eq!(bookmark.status, status);
        }
    }
}
