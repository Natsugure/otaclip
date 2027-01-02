use crate::library::{CreatorId, Tag};
use url::{Url};

use chrono::{DateTime, Utc};
use std::collections::HashSet;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug)]
pub struct Bookmark {
    id: BookmarkId,
    source_url: SourceUrl,
    creator: Option<CreatorId>,
    tags: Vec<Tag>,
    bookmarked_at: DateTime<Utc>,
    saved_images: SavedImages,
}

impl Bookmark {
    /// カバーの指定がなければ、並び順がいちばん前の画像をカバーにする。
    pub fn create(
        source_url: SourceUrl,
        saved_images: Vec<SavedImage>,
        cover_image_id: Option<ImageId>,
        creator: Option<CreatorId>,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
    ) -> Result<Self, BookmarkError> {
        Ok(Self {
            id: BookmarkId::new(),
            source_url,
            creator,
            tags,
            bookmarked_at,
            saved_images: SavedImages::new(saved_images, cover_image_id)?,
        })
    }

    pub fn reconstruct(
        id: BookmarkId,
        source_url: SourceUrl,
        creator: Option<CreatorId>,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
        saved_images: SavedImages,
    ) -> Self {
        Self {
            id,
            source_url,
            creator,
            tags,
            bookmarked_at,
            saved_images,
        }
    }

    /// 作者を変える。Noneなら作者なしに戻す。
    pub fn change_creator(&mut self, creator: Option<CreatorId>) {
        self.creator = creator;
    }

    /// 保存画像を変える。カバーの指定がなければ、今のカバーのままにする。
    pub fn change_saved_images(&mut self, images: Vec<SavedImage>, cover_image_id: Option<ImageId>) -> Result<(), BookmarkError> {
        let cover_image_id = cover_image_id.unwrap_or(self.saved_images.cover_image_id);
        self.saved_images = SavedImages::new(images, Some(cover_image_id))?;
        Ok(())
    }

    // TODO: タグを変更するメソッド
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BookmarkError {
    #[error(transparent)]
    SavedImagesError(#[from] SavedImagesError),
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

/// 画像を見つけた投稿やページのURL。元の投稿に戻るのに使う。
/// 同じURLかどうかは、受け取った文字列のまま比べる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceUrl(String);

impl SourceUrl {
    pub fn new(url_string: String) -> Result<Self, SourceUrlError> {
        let Ok(url) = Url::parse(&url_string) else {
            return Err(SourceUrlError::InvalidUrlString(url_string));
        };

        if !(url.scheme() == "http" || url.scheme() == "https") {
            return Err(SourceUrlError::InvalidUrlString(url_string));
        }

        // Url::parseは前後の空白を除去してURLを解釈するが、
        // 文字列としてURLを保存する際に空白や改行があるのは望ましくないため、別途検査してエラーで返す
        if url_string.chars().any(char::is_whitespace) {
            return Err(SourceUrlError::InvalidUrlString(url_string));
        }

        Ok(Self(url_string))
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum SourceUrlError {
    #[error("httpかhttpsの正しいURLではありません")]
    InvalidUrlString(String)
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

#[derive(Debug, PartialEq, Eq, Error)]
pub enum SavedImagesError {
    #[error("カバー画像の指定IDが不正です")]
    InvalidCoverImage,
    #[error("ブックマークは画像を1枚以上持つ必要があります")]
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

    #[test]
    fn httpまたはhttpsから始まるURLをSourceUrlにできる() {
        let cases = [
           "http://example.com",
           "https://example.com",
           "https://example.com/post/123456",
           "HTTPS://example.com", // URLのスキームは大文字小文字を区別しない
           "https://example.com/作品" // URLに日本語を含んでも、Url::parseがURLエンコードするので通る
        ];
        for url in cases {
            let result = SourceUrl::new(url.to_string());
            assert_eq!(result, Ok(SourceUrl(url.to_string())), "有効なはずなのに通らなかった: {url:?}")
        }
    }

    #[test]
    fn httpまたはhttpsから始まるURL以外はSourceUrlにできない() {
        let cases = [
            "https://",
            "ftp://example.com",
            "javascript:alert(1)",
            "shortcuts://xxxxxxxxxxxx",
            "https://exa mple.com", // ホストの途中に空白を含む
            "https://example.com/ab cd", //パスの途中に空白を含む
            " https://example.com", // 先頭に空白を含む
            
        ];

        for url in cases {
            let result = SourceUrl::new(url.to_string());
            assert_eq!(result, Err(SourceUrlError::InvalidUrlString(url.to_string())), "無効なはずなのに通った: {url:?}")
        }
    }

    /// 固定のUUIDからSavedImageを生成する共通ヘルパー
    fn generate_saved_images() -> Vec<SavedImage> {
        let ids: Vec<Uuid> = vec![
            uuid!("00000000-0000-0000-0000-ffff00000000"),
            uuid!("00000000-0000-0000-0000-ffff00000001"),
        ];

        ids.iter().enumerate().map(|(i, id)| SavedImage::new(*id, i as u8)).collect()
    }

    #[test]
    fn 保存画像は空にできない() {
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

    fn source_url() -> SourceUrl {
        SourceUrl("https://example.com/posts/1".to_string())
    }

    /// 渡した画像を保存済みのブックマークを生成する。カバーはpositionが最小の画像になる
    fn generate_bookmark(images: Vec<SavedImage>) -> Bookmark {
        Bookmark::reconstruct(
            BookmarkId::new(),
            source_url(),
            None,
            vec![],
            DateTime::UNIX_EPOCH,
            SavedImages::new(images, None).unwrap(),
        )
    }

    #[test]
    fn 渡したURLと画像とカバーと作者がブックマークに引き継がれる() {
        let images = generate_saved_images();
        let cover_id = *images[1].id(); // 既定のカバー（先頭）と区別する
        let creator = CreatorId::new();

        let bookmark = Bookmark::create(
            source_url(),
            images.clone(),
            Some(cover_id),
            Some(creator.clone()),
            vec![],
            DateTime::UNIX_EPOCH,
        )
        .unwrap();

        assert_eq!(bookmark.source_url, source_url());
        assert_eq!(bookmark.saved_images.images, images);
        assert_eq!(bookmark.saved_images.cover_image_id, cover_id);
        assert_eq!(bookmark.creator, Some(creator));
    }

    #[test]
    fn 作者がなくてもブックマークできる() {
        let bookmark = Bookmark::create(
            source_url(),
            generate_saved_images(),
            None,
            None,
            vec![],
            DateTime::UNIX_EPOCH,
        )
        .unwrap();

        assert_eq!(bookmark.creator, None);
    }

    #[test]
    fn 画像が1枚もないとブックマークできない() {
        let result = Bookmark::create(source_url(), vec![], None, None, vec![], DateTime::UNIX_EPOCH);

        assert_eq!(
            result.err(),
            Some(BookmarkError::SavedImagesError(SavedImagesError::NoSavedImages))
        );
    }

    #[test]
    fn 作者をあとから付けたり外したりできる() {
        let mut bookmark = generate_bookmark(generate_saved_images());
        let creator = CreatorId::new();

        bookmark.change_creator(Some(creator.clone()));
        assert_eq!(bookmark.creator, Some(creator));

        bookmark.change_creator(None);
        assert_eq!(bookmark.creator, None);
    }

    #[test]
    fn 保存画像を変えるときカバーの指定がなければ今のカバーのままになる() {
        let cover = SavedImage::new(Uuid::from_u128(1), 1);
        let cover_id = *cover.id();
        let mut bookmark = generate_bookmark(vec![cover.clone()]);

        // 今のカバーよりpositionが小さい画像を足し、既定のカバーと区別する
        let added = SavedImage::new(Uuid::from_u128(2), 0);
        let images = vec![added, cover];
        let result = bookmark.change_saved_images(images.clone(), None);

        assert_eq!(result, Ok(()));
        assert_eq!(bookmark.saved_images.images, images);
        assert_eq!(bookmark.saved_images.cover_image_id, cover_id);
    }

    #[test]
    fn 保存画像を変えるとき新しいカバーを指定すれば今のカバーを外せる() {
        let old_cover = SavedImage::new(Uuid::from_u128(1), 0);
        let mut bookmark = generate_bookmark(vec![old_cover]);

        let second = SavedImage::new(Uuid::from_u128(2), 1);
        let new_cover = SavedImage::new(Uuid::from_u128(3), 2);
        let new_cover_id = *new_cover.id();
        let images = vec![second, new_cover];
        let result = bookmark.change_saved_images(images.clone(), Some(new_cover_id));

        assert_eq!(result, Ok(()));
        assert_eq!(bookmark.saved_images.images, images);
        assert_eq!(bookmark.saved_images.cover_image_id, new_cover_id);
    }

    #[test]
    fn 新しいカバーを指定せずに今のカバーを外すと失敗し元の保存画像が残る() {
        let cover = SavedImage::new(Uuid::from_u128(1), 0);
        let other = SavedImage::new(Uuid::from_u128(2), 1);
        let mut bookmark = generate_bookmark(vec![cover, other.clone()]);
        let before = bookmark.saved_images.clone();

        let result = bookmark.change_saved_images(vec![other], None);

        assert_eq!(
            result,
            Err(BookmarkError::SavedImagesError(
                SavedImagesError::InvalidCoverImage
            ))
        );
        assert_eq!(bookmark.saved_images, before);
    }
}
