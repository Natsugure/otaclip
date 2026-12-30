use crate::library::{Account, CreatorId, SnsKind, Tag};

use chrono::{DateTime, Utc};
use std::collections::HashSet;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug)]
pub struct Bookmark {
    id: BookmarkId,
    post_ref: PostRef,
    tags: Vec<Tag>,
    bookmarked_at: DateTime<Utc>,
    attribution: Attribution,
    saved_images: SavedImages,
}

impl Bookmark {
    /// 保存前の投稿からブックマークを作る。
    /// 失敗してもユーザーが選び直しや取得し直しを続けられるよう、保存前の投稿は参照で受け取る。
    pub fn create(
        post: &UnsavedPost,
        saved_images: Vec<SavedImage>,
        creator: CreatorId,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
    ) -> Result<Self, BookmarkError> {
        let saved_positions: HashSet<ImagePosition> = saved_images.iter().map(|i| i.position).collect();
        if saved_positions != post.images.selected_positions() {
            return Err(BookmarkError::ImageSelectionMismatch);
        }

        // カバーは必ず選んだ画像に含まれるので、選択と一致していれば見つかる
        let cover_image_id = saved_images
            .iter()
            .find(|i| i.position == post.images.cover_position)
            .map(|i| i.id)
            .ok_or(BookmarkError::ImageSelectionMismatch)?;

        Ok(Self {
            id: BookmarkId::new(),
            post_ref: post.post_ref.clone(),
            tags,
            bookmarked_at,
            attribution: Attribution::new(post.source_account.clone(), creator),
            saved_images: SavedImages::new(saved_images, Some(cover_image_id))?,
        })
    }

    pub fn reconstruct(
        id: BookmarkId,
        post_ref: PostRef,
        tags: Vec<Tag>,
        bookmarked_at: DateTime<Utc>,
        attribution: Attribution,
        saved_images: SavedImages,
    ) -> Self {
        Self {
            id,
            post_ref,
            tags,
            bookmarked_at,
            attribution,
            saved_images,
        }
    }

    pub fn change_creator(&mut self, creator: CreatorId) {
        self.attribution.change_creator(creator);
    }

    /// 保存画像を変える。カバーの指定がなければ、今のカバーのままにする。
    pub fn change_saved_images(&mut self, images: Vec<SavedImage>, cover_image_id: Option<ImageId>) -> Result<(), BookmarkError> {
        let cover_image_id = cover_image_id.unwrap_or(self.saved_images.cover_image_id);
        self.saved_images = SavedImages::new(images, Some(cover_image_id))?;
        Ok(())
    }

    // TODO: タグを変更するメソッド
    // TODO: 作者の統合・分割を行うためのメソッド
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum BookmarkError {
    #[error("保存画像が、投稿から選んだ画像と一致しません")]
    ImageSelectionMismatch,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostRef {
    id: PostId,
    kind: SnsKind,
}

impl PostRef {
    pub fn new(id: String, kind: SnsKind) -> Result<Self, PostIdError> {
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

/// ブックマークするときに決まる。あとから変わるのは作者だけ。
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
pub struct UnsavedPost {
    post_ref: PostRef,
    source_account: Account,
    images: PostImages,
}

impl UnsavedPost {
    pub fn new(post_ref: PostRef, source_account: Account, images: PostImages) -> Result<Self, UnsavedPostError> {
        if source_account.sns_kind() != &post_ref.kind {
            return Err(UnsavedPostError::AccountKindMismatch)
        }
        Ok(Self { post_ref, source_account, images})
    }

    pub fn select_images(&mut self, positions: &[u8], cover: Option<u8>) -> Result<(), UnsavedPostError> {
        self.images.select(positions, cover)?;
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub enum UnsavedPostError {
    #[error("投稿と投稿元アカウントのSNSの種類が一致しません")]
    AccountKindMismatch,
    #[error(transparent)]
    PostImagesError(#[from]PostImagesError)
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

    fn selected_positions(&self) -> HashSet<ImagePosition> {
        self.images.iter().filter(|i| i.is_selected).map(|i| i.position).collect()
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
    fn 保存前の投稿はpost_refとsource_accountのSnsKindが一致していないと作成できない() {
        let post_ref = PostRef::new("1".to_string(), SnsKind::X).unwrap();
        let account = Account::new("test_user".to_string(), SnsKind::Pixiv).unwrap();

        let result = UnsavedPost::new(post_ref, account, generate_post_images());

        assert_eq!(result, Err(UnsavedPostError::AccountKindMismatch))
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

    fn generate_attribution() -> Attribution {
        let account = Account::new("test_user".to_string(), SnsKind::X).unwrap();
        Attribution::new(account, CreatorId::new())
    }

    fn generate_unsaved_post() -> UnsavedPost {
        UnsavedPost::new(
            PostRef::new("1".to_string(), SnsKind::X).unwrap(),
            Account::new("test_user".to_string(), SnsKind::X).unwrap(),
            generate_post_images(),
        )
        .unwrap()
    }

    /// 渡した画像を保存済みのブックマークを生成する。カバーはpositionが最小の画像になる
    fn generate_bookmark(images: Vec<SavedImage>) -> Bookmark {
        Bookmark::reconstruct(
            BookmarkId::new(),
            PostRef::new("1".to_string(), SnsKind::X).unwrap(),
            vec![],
            DateTime::UNIX_EPOCH,
            generate_attribution(),
            SavedImages::new(images, None).unwrap(),
        )
    }

    #[test]
    fn 選んだ画像とカバーがブックマークに引き継がれる() {
        let mut post = generate_unsaved_post();
        post.select_images(&[1, 3], Some(3)).unwrap(); // 既定の選択（0）とも、選んだ中の最初（1）とも区別する
        let creator = CreatorId::new();
        let images = vec![
            SavedImage::new(Uuid::from_u128(1), 1),
            SavedImage::new(Uuid::from_u128(2), 3),
        ];
        let cover_id = *images[1].id();

        let bookmark = Bookmark::create(&post, images.clone(), creator.clone(), vec![], DateTime::UNIX_EPOCH).unwrap();

        assert_eq!(bookmark.post_ref, post.post_ref);
        assert_eq!(bookmark.attribution, Attribution::new(post.source_account.clone(), creator));
        assert_eq!(bookmark.saved_images.images, images);
        assert_eq!(bookmark.saved_images.cover_image_id, cover_id);
    }

    #[test]
    fn 保存画像が選んだ画像と一致しないとブックマークできない() {
        let cases: [(&str, &[u8]); 5] = [
            ("1枚もない", &[]),
            ("カバーが足りない", &[0]),
            ("カバー以外が足りない", &[1]),
            ("選んでいない画像がある", &[0, 1, 2]),
            ("投稿にない画像がある", &[0, 1, 99]),
        ];

        for (name, positions) in cases {
            let mut post = generate_unsaved_post();
            post.select_images(&[0, 1], Some(1)).unwrap();
            let images = positions.iter().map(|&p| SavedImage::new(Uuid::from_u128(p.into()), p)).collect();

            let result = Bookmark::create(&post, images, CreatorId::new(), vec![], DateTime::UNIX_EPOCH);

            assert_eq!(result.err(), Some(BookmarkError::ImageSelectionMismatch), "作れないはずが通った: {name}");
        }
    }

    #[test]
    fn 同じ並び順の保存画像が重複しているとブックマークできない() {
        let post = generate_unsaved_post(); // 既定では0だけを選んでいる
        let images = vec![
            SavedImage::new(Uuid::from_u128(1), 0),
            SavedImage::new(Uuid::from_u128(2), 0),
        ];

        let result = Bookmark::create(&post, images, CreatorId::new(), vec![], DateTime::UNIX_EPOCH);

        assert_eq!(
            result.err(),
            Some(BookmarkError::SavedImagesError(SavedImagesError::DuplicatePosition))
        );
    }

    #[test]
    fn 作者を変えても投稿元アカウントは変わらない() {
        let mut bookmark = generate_bookmark(generate_saved_images());
        let source_account = bookmark.attribution.source_account().clone();
        let creator = CreatorId::new();

        bookmark.change_creator(creator.clone());

        assert_eq!(bookmark.attribution, Attribution::new(source_account, creator));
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
}
